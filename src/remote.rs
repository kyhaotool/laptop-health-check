use crate::models::ScanReport;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::DynamicImage;
use rand::Rng;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

pub const DEFAULT_REMOTE_PORT: u16 = 45890;

const MSG_AUTH: u8 = 0x01;
const MSG_AUTH_ERR: u8 = 0x02;
const MSG_AUTH_OK: u8 = 0x03;
const MSG_REPORT: u8 = 0x04;
const MSG_FRAME: u8 = 0x05;
const MSG_CHAT: u8 = 0x06;
const MSG_CONTROL: u8 = 0x07;
const MSG_FILE_OFFER: u8 = 0x08;
const MSG_FILE_ACCEPT: u8 = 0x09;
const MSG_FILE_REJECT: u8 = 0x0A;
const MSG_FILE_CHUNK: u8 = 0x0B;
const MSG_FILE_DONE: u8 = 0x0C;
// Keepalive + host state (backward compatible: older builds ignore unknown types).
const MSG_PING: u8 = 0x0D;
const MSG_PONG: u8 = 0x0E;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FileOffer {
    pub id: String,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HostState {
    pub sharing: bool,
    pub control: bool,
}

#[derive(Debug, Clone)]
pub enum RemoteEvent {
    Status(String),
    PeerConnected(String),
    PeerDisconnected,
    FrameReceived {
        width: usize,
        height: usize,
        rgba: Vec<u8>,
    },
    ReportReceived(Box<ScanReport>),
    HostState(HostState),
    ChatReceived(String),
    FileOfferReceived(FileOffer),
    FileAccepted(String),
    FileRejected(String),
    FileReceived { offer: FileOffer, path: String },
    Error(String),
}

pub fn generate_invite_code() -> String {
    const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..8)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

pub fn detect_local_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

fn write_packet(stream: &mut TcpStream, msg_type: u8, payload: &[u8]) -> std::io::Result<()> {
    let total_len = (1 + payload.len()) as u32;
    stream.write_all(&total_len.to_be_bytes())?;
    stream.write_all(&[msg_type])?;
    stream.write_all(payload)?;
    stream.flush()
}

#[derive(Default)]
struct PacketReader {
    buf: Vec<u8>,
}

impl PacketReader {
    fn new() -> Self {
        Self { buf: Vec::with_capacity(256 * 1024) }
    }

    fn read_packet_blocking(
        &mut self,
        stream: &mut TcpStream,
        timeout: Duration,
    ) -> std::io::Result<(u8, Vec<u8>)> {
        let start = std::time::Instant::now();
        loop {
            if let Some(pkt) = self.read_packet(stream)? {
                return Ok(pkt);
            }
            if start.elapsed() > timeout {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "Timeout waiting packet",
                ));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Read as much as available into buffer; return one complete packet if present.
    /// Never drops partial bytes on timeout/would-block.
    fn read_packet(&mut self, stream: &mut TcpStream) -> std::io::Result<Option<(u8, Vec<u8>)>> {
        // 1) Pull available bytes
        let mut tmp = [0u8; 64 * 1024];
        loop {
            match stream.read(&mut tmp) {
                Ok(0) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "Peer disconnected",
                    ));
                }
                Ok(n) => {
                    self.buf.extend_from_slice(&tmp[..n]);
                    if self.buf.len() > 24 * 1024 * 1024 {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Packet buffer too large",
                        ));
                    }
                    if n < tmp.len() {
                        break;
                    }
                }
                Err(ref e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    break;
                }
                Err(e) => return Err(e),
            }
        }

        // 2) Parse one complete packet if available
        if self.buf.len() < 4 {
            return Ok(None);
        }
        let total_len = u32::from_be_bytes([self.buf[0], self.buf[1], self.buf[2], self.buf[3]]) as usize;
        if total_len == 0 || total_len > 20 * 1024 * 1024 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Invalid packet size",
            ));
        }
        let frame_len = 4 + total_len;
        if self.buf.len() < frame_len {
            return Ok(None);
        }
        let msg_type = self.buf[4];
        let payload = self.buf[5..frame_len].to_vec();
        self.buf.drain(0..frame_len);
        Ok(Some((msg_type, payload)))
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "kind")]
pub enum ControlEvent {
    MouseMove { x: f32, y: f32 },
    MouseClick { x: f32, y: f32, button: String },
    MouseDoubleClick { x: f32, y: f32, button: String },
    KeyText { text: String },
    KeyPress { key: String },
}

fn apply_control_event(ev: &ControlEvent) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        apply_control_event_windows(ev)
    }
    #[cfg(not(target_os = "windows"))]
    {
        apply_control_event_linux(ev)
    }
}

#[cfg(target_os = "windows")]
fn apply_control_event_windows(ev: &ControlEvent) -> Result<(), String> {
    // Best-effort via PowerShell/.NET. Keeps implementation dependency-free.
    let ps = match ev {
        ControlEvent::MouseMove { x, y } => format!(
            "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point({},{})",
            *x as i32, *y as i32
        ),
        ControlEvent::MouseClick { x, y, button } => {
            let b = if button == "right" { "Right" } else { "Left" };
            format!(
                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point({},{}); \
                 $sig='[DllImport(\"user32.dll\")] public static extern void mouse_event(int f,int x,int y,int d,int e);'; \
                 $t=Add-Type -MemberDefinition $sig -Name U -Namespace W -PassThru; \
                 $down={}; $up={}; $t::mouse_event($down,0,0,0,0); $t::mouse_event($up,0,0,0,0)",
                *x as i32, *y as i32,
                if b=="Right" { 0x0008 } else { 0x0002 },
                if b=="Right" { 0x0010 } else { 0x0004 }
            )
        }
        ControlEvent::MouseDoubleClick { x, y, button } => {
            let b = if button == "right" { "Right" } else { "Left" };
            format!(
                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point({},{}); \
                 $sig='[DllImport(\"user32.dll\")] public static extern void mouse_event(int f,int x,int y,int d,int e);'; \
                 $t=Add-Type -MemberDefinition $sig -Name U -Namespace W -PassThru; \
                 $down={}; $up={}; $t::mouse_event($down,0,0,0,0); $t::mouse_event($up,0,0,0,0); $t::mouse_event($down,0,0,0,0); $t::mouse_event($up,0,0,0,0)",
                *x as i32, *y as i32,
                if b=="Right" { 0x0008 } else { 0x0002 },
                if b=="Right" { 0x0010 } else { 0x0004 }
            )
        }
        ControlEvent::KeyText { text } => {
            let escaped = text.replace('\'', "''");
            format!("Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{}')", escaped)
        }
        ControlEvent::KeyPress { key } => {
            let k = match key.as_str() {
                "Enter" => "{ENTER}",
                "Tab" => "{TAB}",
                "Esc" => "{ESC}",
                "Backspace" => "{BACKSPACE}",
                _ => "",
            };
            if k.is_empty() { return Ok(()); }
            format!("Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{}')", k)
        }
    };
    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps])
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err(format!("PowerShell control failed: {}", status)) }
}

#[cfg(not(target_os = "windows"))]
fn apply_control_event_linux(ev: &ControlEvent) -> Result<(), String> {
    // Best-effort: X11 via xdotool. Wayland sessions may not support this.
    let (cmd, args): (&str, Vec<String>) = match ev {
        ControlEvent::MouseMove { x, y } => ("xdotool", vec!["mousemove".into(), format!("{}", *x as i32), format!("{}", *y as i32)]),
        ControlEvent::MouseClick { x, y, button } => {
            let b = if button == "right" { "3" } else { "1" };
            ("xdotool", vec!["mousemove".into(), format!("{}", *x as i32), format!("{}", *y as i32), "click".into(), b.into()])
        }
        ControlEvent::MouseDoubleClick { x, y, button } => {
            let b = if button == "right" { "3" } else { "1" };
            ("xdotool", vec!["mousemove".into(), format!("{}", *x as i32), format!("{}", *y as i32), "click".into(), "--repeat".into(), "2".into(), b.into()])
        }
        ControlEvent::KeyText { text } => ("xdotool", vec!["type".into(), "--clearmodifiers".into(), "--".into(), text.clone()]),
        ControlEvent::KeyPress { key } => {
            let k = match key.as_str() { "Enter"=>"Return", "Tab"=>"Tab", "Esc"=>"Escape", "Backspace"=>"BackSpace", _=>"" };
            if k.is_empty() { return Ok(()); }
            ("xdotool", vec!["key".into(), k.into()])
        }
    };
    let status = std::process::Command::new(cmd).args(&args).status()
        .map_err(|e| format!("Không chạy được xdotool: {}. Cần xdotool (X11).", e))?;
    if status.success() { Ok(()) } else { Err(format!("xdotool failed: {}", status)) }
}

#[derive(Default)]
struct IncomingFile {
    offer: Option<FileOffer>,
    accepted: bool,
    file: Option<std::fs::File>,
    path: Option<String>,
}

fn downloads_dir() -> std::path::PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        let p = std::path::PathBuf::from(home).join("Downloads");
        if p.exists() { return p; }
    }
    if let Some(up) = std::env::var_os("USERPROFILE") {
        let p = std::path::PathBuf::from(up).join("Downloads");
        if p.exists() { return p; }
    }
    std::env::temp_dir()
}

fn capture_screen_jpeg() -> Result<Vec<u8>, String> {
    let monitors = xcap::Monitor::all().map_err(|e| format!("Lỗi đọc màn hình: {}", e))?;
    let monitor = monitors
        .into_iter()
        .find(|m| m.is_primary().unwrap_or(false))
        .or_else(|| xcap::Monitor::all().ok().and_then(|v| v.into_iter().next()))
        .ok_or_else(|| "Không tìm thấy màn hình nào.".to_string())?;

    let rgba_img = monitor
        .capture_image()
        .map_err(|e| format!("Không thể chụp màn hình: {}", e))?;

    let mut dyn_img = DynamicImage::ImageRgba8(rgba_img);
    if dyn_img.width() > 1280 {
        let new_h = (dyn_img.height() as f32 * (1280.0 / dyn_img.width() as f32)).round() as u32;
        dyn_img = dyn_img.resize(1280, new_h.max(1), FilterType::Triangle);
    }

    let rgb = dyn_img.to_rgb8();
    let mut jpeg_buf = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut jpeg_buf, 65);
    encoder
        .encode(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| format!("Lỗi nén JPEG: {}", e))?;
    Ok(jpeg_buf)
}

#[derive(Debug, Clone)]
pub enum OutgoingMsg {
    Chat(String),
    Control(ControlEvent),
    FileOffer(FileOffer),
    FileAccept(String),
    FileReject(String),
    FileChunk { id: String, data: Vec<u8> },
    FileDone(String),
}

pub struct RemoteSessionHandle {
    pub stop_flag: Arc<AtomicBool>,
    pub tx: mpsc::Sender<OutgoingMsg>,
    pub rx: mpsc::Receiver<RemoteEvent>,
}

impl RemoteSessionHandle {
    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
    }
}

pub fn start_host_session(
    port: u16,
    invite_code: String,
    share_screen: Arc<AtomicBool>,
    allow_control: Arc<AtomicBool>,
    shared_report: Arc<Mutex<Option<ScanReport>>>,
) -> RemoteSessionHandle {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_clone = stop_flag.clone();
    let (tx, rx) = mpsc::channel();
    let (out_tx, out_rx) = mpsc::channel::<OutgoingMsg>();

    std::thread::spawn(move || {
        let bind_addr = format!("0.0.0.0:{}", port);
        let listener = match TcpListener::bind(&bind_addr) {
            Ok(l) => l,
            Err(e) => {
                let _ = tx.send(RemoteEvent::Error(format!(
                    "Không thể mở cổng {}: {}",
                    port, e
                )));
                return;
            }
        };
        let _ = listener.set_nonblocking(true);
        let _ = tx.send(RemoteEvent::Status(format!(
            "Đang chờ kết nối qua Wi-Fi tại cổng {} (Mã mời: {})...",
            port, invite_code
        )));

        while !stop_clone.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, addr)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                    let mut reader = PacketReader::new();

                    // Authenticate invite code
                    match reader.read_packet_blocking(&mut stream, Duration::from_secs(10)) {
                        Ok((MSG_AUTH, payload)) => {
                            let code = String::from_utf8_lossy(&payload).trim().to_string();
                            if code != invite_code {
                                let _ = write_packet(
                                    &mut stream,
                                    MSG_AUTH_ERR,
                                    "Mã mời không đúng.".as_bytes(),
                                );
                                let _ = tx.send(RemoteEvent::Status(format!(
                                    "Từ chối kết nối từ {} (sai mã mời).",
                                    addr
                                )));
                                continue;
                            }
                            let _ = stream.set_write_timeout(Some(Duration::from_secs(6)));
                            let _ = write_packet(&mut stream, MSG_AUTH_OK, b"OK");
                            let _ = tx.send(RemoteEvent::PeerConnected(addr.to_string()));
                        }
                        _ => continue,
                    }

                    // Send current health report if available
                    if let Ok(guard) = shared_report.lock() {
                        if let Some(rep) = &*guard {
                            if let Ok(json) = serde_json::to_vec(rep) {
                                let _ = write_packet(&mut stream, MSG_REPORT, &json);
                            }
                        }
                    }

                    let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
                    let mut last_frame = std::time::Instant::now() - Duration::from_secs(10);
                    let mut last_ping = std::time::Instant::now() - Duration::from_secs(10);
                    let mut incoming = IncomingFile::default();
                    while !stop_clone.load(Ordering::SeqCst) {
                        // Outgoing chat/control/file
                        let mut write_failed = false;
                        while let Ok(msg) = out_rx.try_recv() {
                            let res = match &msg {
                                OutgoingMsg::Chat(s) => write_packet(&mut stream, MSG_CHAT, s.as_bytes()),
                                OutgoingMsg::Control(ev) => serde_json::to_vec(ev)
                                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                                    .and_then(|b| write_packet(&mut stream, MSG_CONTROL, &b)),
                                OutgoingMsg::FileOffer(offer) => serde_json::to_vec(offer)
                                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                                    .and_then(|b| write_packet(&mut stream, MSG_FILE_OFFER, &b)),
                                OutgoingMsg::FileAccept(id) => write_packet(&mut stream, MSG_FILE_ACCEPT, id.as_bytes()),
                                OutgoingMsg::FileReject(id) => write_packet(&mut stream, MSG_FILE_REJECT, id.as_bytes()),
                                OutgoingMsg::FileChunk { id: _, data } => write_packet(&mut stream, MSG_FILE_CHUNK, data),
                                OutgoingMsg::FileDone(id) => write_packet(&mut stream, MSG_FILE_DONE, id.as_bytes()),
                            };
                            if res.is_ok() {
                                if let OutgoingMsg::FileAccept(_) = msg { incoming.accepted = true; }
                                if let OutgoingMsg::FileReject(_) = msg { incoming.accepted = false; incoming.offer = None; incoming.file = None; }
                            } else {
                                write_failed = true;
                                break;
                            }
                        }
                        if write_failed {
                            let _ = tx.send(RemoteEvent::PeerDisconnected);
                            break;
                        }

                        // Incoming chat/control/file (drain all available packets)
                        let mut disconnected = false;
                        loop {
                            match reader.read_packet(&mut stream) {
                                Ok(Some((MSG_CHAT, payload))) => {
                                    let msg = String::from_utf8_lossy(&payload).to_string();
                                    let _ = tx.send(RemoteEvent::ChatReceived(msg));
                                }
                                Ok(Some((MSG_CONTROL, payload))) => {
                                    if allow_control.load(Ordering::SeqCst) {
                                        if let Ok(ev) = serde_json::from_slice::<ControlEvent>(&payload) {
                                            if let Err(e) = apply_control_event(&ev) {
                                                let _ = tx.send(RemoteEvent::Status(format!("Lỗi điều khiển: {}", e)));
                                            }
                                        }
                                    } else {
                                        let _ = tx.send(RemoteEvent::Status("Bị từ chối điều khiển (chưa bật cho phép).".to_string()));
                                    }
                                }
                                Ok(Some((MSG_FILE_OFFER, payload))) => {
                                    if let Ok(offer) = serde_json::from_slice::<FileOffer>(&payload) {
                                        incoming.offer = Some(offer.clone());
                                        incoming.accepted = false;
                                        incoming.file = None;
                                        incoming.path = None;
                                        let _ = tx.send(RemoteEvent::FileOfferReceived(offer));
                                    }
                                }
                                Ok(Some((MSG_FILE_ACCEPT, payload))) => {
                                    let id = String::from_utf8_lossy(&payload).to_string();
                                    let _ = tx.send(RemoteEvent::FileAccepted(id));
                                }
                                Ok(Some((MSG_FILE_REJECT, payload))) => {
                                    let id = String::from_utf8_lossy(&payload).to_string();
                                    let _ = tx.send(RemoteEvent::FileRejected(id));
                                }
                                Ok(Some((MSG_FILE_CHUNK, payload))) => {
                                    if incoming.accepted {
                                        if incoming.file.is_none() {
                                            if let Some(offer) = &incoming.offer {
                                                let safe = offer.name.replace(['/', '\\', ':'], "_");
                                                let path = downloads_dir().join(format!("{}_{}", &offer.id[..8.min(offer.id.len())], safe));
                                                if let Ok(f) = std::fs::File::create(&path) {
                                                    incoming.path = Some(path.to_string_lossy().to_string());
                                                    incoming.file = Some(f);
                                                }
                                            }
                                        }
                                        if let Some(f) = &mut incoming.file {
                                            use std::io::Write as _;
                                            let _ = f.write_all(&payload);
                                        }
                                    }
                                }
                                Ok(Some((MSG_FILE_DONE, _payload))) => {
                                    if let (Some(offer), Some(path)) = (incoming.offer.clone(), incoming.path.clone()) {
                                        incoming.file = None;
                                        incoming.accepted = false;
                                        let _ = tx.send(RemoteEvent::FileReceived { offer, path });
                                    }
                                    incoming.offer = None;
                                    incoming.path = None;
                                }
                                Ok(Some(_)) => {}
                                Ok(None) => break,
                                Err(_) => {
                                    let _ = tx.send(RemoteEvent::PeerDisconnected);
                                    disconnected = true;
                                    break;
                                }
                            }
                        }
                        if disconnected { break; }

                        // Outgoing screen frame (streaming, low-latency)
                        if share_screen.load(Ordering::SeqCst) && last_frame.elapsed() >= Duration::from_millis(80) {
                            match capture_screen_jpeg() {
                                Ok(jpeg) => {
                                    if write_packet(&mut stream, MSG_FRAME, &jpeg).is_err() {
                                        let _ = tx.send(RemoteEvent::PeerDisconnected);
                                        break;
                                    }
                                    last_frame = std::time::Instant::now();
                                }
                                Err(_) => {
                                    // ignore capture errors (Wayland permission etc.)
                                    last_frame = std::time::Instant::now();
                                }
                            }
                        }

                        // Keepalive + tell the viewer whether sharing/control is enabled.
                        // This also lets a dead viewer be detected when frames are paused.
                        if last_ping.elapsed() >= Duration::from_secs(1) {
                            let state = HostState {
                                sharing: share_screen.load(Ordering::SeqCst),
                                control: allow_control.load(Ordering::SeqCst),
                            };
                            let res = serde_json::to_vec(&state)
                                .map_err(|e| {
                                    std::io::Error::new(std::io::ErrorKind::InvalidData, e)
                                })
                                .and_then(|b| write_packet(&mut stream, MSG_PING, &b));
                            if res.is_err() {
                                let _ = tx.send(RemoteEvent::PeerDisconnected);
                                break;
                            }
                            last_ping = std::time::Instant::now();
                        }
                        std::thread::sleep(Duration::from_millis(15));
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(150));
                }
                Err(e) => {
                    let _ = tx.send(RemoteEvent::Error(format!("Lỗi lắng nghe Wi-Fi: {}", e)));
                    break;
                }
            }
        }
        let _ = tx.send(RemoteEvent::Status("Đã đóng phiên hỗ trợ Wi-Fi.".to_string()));
    });

    RemoteSessionHandle {
        stop_flag,
        tx: out_tx,
        rx,
    }
}

pub fn start_viewer_session(
    host_ip: String,
    port: u16,
    invite_code: String,
) -> RemoteSessionHandle {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_clone = stop_flag.clone();
    let (tx, rx) = mpsc::channel();
    let (out_tx, out_rx) = mpsc::channel::<OutgoingMsg>();

    std::thread::spawn(move || {
        let target = format!("{}:{}", host_ip.trim(), port);
        let _ = tx.send(RemoteEvent::Status(format!(
            "Đang kết nối tới {}...",
            target
        )));

        let mut stream = match TcpStream::connect_timeout(
            &target
                .parse()
                .unwrap_or_else(|_| "127.0.0.1:45890".parse().unwrap()),
            Duration::from_secs(6),
        ) {
            Ok(s) => s,
            Err(e) => {
                let _ = tx.send(RemoteEvent::Error(format!(
                    "Không thể kết nối tới {}: {}",
                    target, e
                )));
                return;
            }
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));

        if write_packet(&mut stream, MSG_AUTH, invite_code.trim().as_bytes()).is_err() {
            let _ = tx.send(RemoteEvent::Error("Lỗi gửi mã mời.".to_string()));
            return;
        }

        let mut reader = PacketReader::new();
        let _ = tx.send(RemoteEvent::Status(format!(
            "Đã kết nối cổng, đang xác thực mã mời với {}...",
            target
        )));
        match reader.read_packet_blocking(&mut stream, Duration::from_secs(8)) {
            Ok((MSG_AUTH_OK, _)) => {
                let _ = tx.send(RemoteEvent::PeerConnected(target.clone()));
            }
            Ok((MSG_AUTH_ERR, payload)) => {
                let msg = String::from_utf8_lossy(&payload).to_string();
                let _ = tx.send(RemoteEvent::Error(msg));
                return;
            }
            _ => {
                let _ = tx.send(RemoteEvent::Error(
                    "Không nhận được phản hồi xác thực. Máy kia có thể đang bận phiên cũ, sai cổng hoặc chưa mở phiên hỗ trợ."
                        .to_string(),
                ));
                return;
            }
        }

        let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(6)));
        let mut incoming = IncomingFile::default();
        let mut last_rx = std::time::Instant::now();
        let mut ever_frame = false;
        let mut host_sharing: Option<bool> = None;
        while !stop_clone.load(Ordering::SeqCst) {
            while let Ok(msg) = out_rx.try_recv() {
                let res = match &msg {
                    OutgoingMsg::Chat(s) => write_packet(&mut stream, MSG_CHAT, s.as_bytes()),
                    OutgoingMsg::Control(ev) => serde_json::to_vec(ev)
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                        .and_then(|b| write_packet(&mut stream, MSG_CONTROL, &b)),
                    OutgoingMsg::FileOffer(offer) => serde_json::to_vec(offer)
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                        .and_then(|b| write_packet(&mut stream, MSG_FILE_OFFER, &b)),
                    OutgoingMsg::FileAccept(id) => write_packet(&mut stream, MSG_FILE_ACCEPT, id.as_bytes()),
                    OutgoingMsg::FileReject(id) => write_packet(&mut stream, MSG_FILE_REJECT, id.as_bytes()),
                    OutgoingMsg::FileChunk { id: _, data } => write_packet(&mut stream, MSG_FILE_CHUNK, data),
                    OutgoingMsg::FileDone(id) => write_packet(&mut stream, MSG_FILE_DONE, id.as_bytes()),
                };
                if res.is_ok() {
                    if let OutgoingMsg::FileAccept(_) = msg { incoming.accepted = true; }
                    if let OutgoingMsg::FileReject(_) = msg { incoming.accepted = false; incoming.offer = None; incoming.file = None; }
                } else {
                    let _ = tx.send(RemoteEvent::PeerDisconnected);
                    return;
                }
            }

            loop {
                match reader.read_packet(&mut stream) {
                    Ok(Some((MSG_REPORT, payload))) => {
                        if let Ok(rep) = serde_json::from_slice::<ScanReport>(&payload) {
                            let _ = tx.send(RemoteEvent::ReportReceived(Box::new(rep)));
                        }
                    }
                    Ok(Some((MSG_FRAME, payload))) => {
                        last_rx = std::time::Instant::now();
                        ever_frame = true;
                        if let Ok(img) = image::load_from_memory(&payload) {
                            let rgba = img.to_rgba8();
                            let (w, h) = rgba.dimensions();
                            let _ = tx.send(RemoteEvent::FrameReceived {
                                width: w as usize,
                                height: h as usize,
                                rgba: rgba.into_raw(),
                            });
                        }
                    }
                    Ok(Some((MSG_PING, payload))) => {
                        last_rx = std::time::Instant::now();
                        if let Ok(state) = serde_json::from_slice::<HostState>(&payload) {
                            host_sharing = Some(state.sharing);
                            let _ = tx.send(RemoteEvent::HostState(state));
                        }
                        // Reply so the host knows this viewer is still alive.
                        if write_packet(&mut stream, MSG_PONG, b"OK").is_err() {
                            let _ = tx.send(RemoteEvent::PeerDisconnected);
                            return;
                        }
                    }
                    Ok(Some((MSG_PONG, _payload))) => {
                        last_rx = std::time::Instant::now();
                    }
                    Ok(Some((MSG_CHAT, payload))) => {
                        let msg = String::from_utf8_lossy(&payload).to_string();
                        let _ = tx.send(RemoteEvent::ChatReceived(msg));
                    }
                    Ok(Some((MSG_FILE_OFFER, payload))) => {
                        if let Ok(offer) = serde_json::from_slice::<FileOffer>(&payload) {
                            incoming.offer = Some(offer.clone());
                            incoming.accepted = false;
                            incoming.file = None;
                            incoming.path = None;
                            let _ = tx.send(RemoteEvent::FileOfferReceived(offer));
                        }
                    }
                    Ok(Some((MSG_FILE_ACCEPT, payload))) => {
                        let id = String::from_utf8_lossy(&payload).to_string();
                        let _ = tx.send(RemoteEvent::FileAccepted(id));
                    }
                    Ok(Some((MSG_FILE_REJECT, payload))) => {
                        let id = String::from_utf8_lossy(&payload).to_string();
                        let _ = tx.send(RemoteEvent::FileRejected(id));
                    }
                    Ok(Some((MSG_FILE_CHUNK, payload))) => {
                        if incoming.accepted {
                            if incoming.file.is_none() {
                                if let Some(offer) = &incoming.offer {
                                    let safe = offer.name.replace(['/', '\\', ':'], "_");
                                    let path = downloads_dir().join(format!("{}_{}", &offer.id[..8.min(offer.id.len())], safe));
                                    if let Ok(f) = std::fs::File::create(&path) {
                                        incoming.path = Some(path.to_string_lossy().to_string());
                                        incoming.file = Some(f);
                                    }
                                }
                            }
                            if let Some(f) = &mut incoming.file {
                                use std::io::Write as _;
                                let _ = f.write_all(&payload);
                            }
                        }
                    }
                    Ok(Some((MSG_FILE_DONE, _payload))) => {
                        if let (Some(offer), Some(path)) = (incoming.offer.clone(), incoming.path.clone()) {
                            incoming.file = None;
                            incoming.accepted = false;
                            let _ = tx.send(RemoteEvent::FileReceived { offer, path });
                        }
                        incoming.offer = None; incoming.path = None;
                    }
                    Ok(Some(_)) => {}
                    Ok(None) => break,
                    Err(_) => {
                        let _ = tx.send(RemoteEvent::PeerDisconnected);
                        return;
                    }
                }
            }

            // Detect a half-open / silently dead connection (no FIN received).
            if (ever_frame || host_sharing == Some(true))
                && last_rx.elapsed() > Duration::from_secs(15)
            {
                let _ = tx.send(RemoteEvent::Error(
                    "Mất tín hiệu từ máy kia (quá 15 giây không nhận dữ liệu). Bấm Kết nối lại."
                        .to_string(),
                ));
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = tx.send(RemoteEvent::Status("Đã ngắt kết nối.".to_string()));
    });

    RemoteSessionHandle {
        stop_flag,
        tx: out_tx,
        rx,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invite_code_format() {
        let code = generate_invite_code();
        assert_eq!(code.len(), 8);
        assert!(code.chars().all(|c| c.is_ascii_alphanumeric()));
    }

    #[test]
    fn test_host_state_keepalive() {
        let port = 45913;
        let code = "STATE123".to_string();
        let share = Arc::new(AtomicBool::new(false));
        let allow = Arc::new(AtomicBool::new(false));
        let rep = Arc::new(Mutex::new(None));

        let host = start_host_session(port, code.clone(), share, allow, rep);
        std::thread::sleep(Duration::from_millis(150));

        let viewer = start_viewer_session("127.0.0.1".to_string(), port, code);
        let mut got_state = false;
        for _ in 0..40 {
            if let Ok(ev) = viewer.rx.recv_timeout(Duration::from_millis(100)) {
                if let RemoteEvent::HostState(state) = ev {
                    assert!(!state.sharing);
                    assert!(!state.control);
                    got_state = true;
                    break;
                }
            }
        }
        viewer.stop();
        host.stop();
        assert!(got_state, "Expected HostState keepalive from host");
    }

    /// Manual diagnostic test against a real host.
    /// Run: PROBE_IP=x.x.x.x PROBE_CODE=XXXXXXXX cargo test --release probe_live_remote -- --ignored --nocapture
    #[test]
    #[ignore]
    fn probe_live_remote() {
        let ip = std::env::var("PROBE_IP").unwrap_or_else(|_| "127.0.0.1".into());
        let port: u16 = std::env::var("PROBE_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(DEFAULT_REMOTE_PORT);
        let code = std::env::var("PROBE_CODE").unwrap_or_default();
        let handle = start_viewer_session(ip, port, code);
        let start = std::time::Instant::now();
        let mut frames = 0usize;
        while start.elapsed() < Duration::from_secs(20) {
            match handle.rx.recv_timeout(Duration::from_millis(200)) {
                Ok(RemoteEvent::Status(s)) => println!("[probe] status: {}", s),
                Ok(RemoteEvent::PeerConnected(p)) => println!("[probe] connected: {}", p),
                Ok(RemoteEvent::PeerDisconnected) => println!("[probe] peer disconnected"),
                Ok(RemoteEvent::FrameReceived { width, height, .. }) => {
                    frames += 1;
                    println!("[probe] frame {}: {}x{}", frames, width, height);
                    if frames >= 3 {
                        break;
                    }
                }
                Ok(RemoteEvent::Error(e)) => println!("[probe] error: {}", e),
                Ok(_) => {}
                Err(_) => {}
            }
        }
        handle.stop();
        assert!(frames > 0, "No frame received from host");
    }

    #[test]
    fn test_wifi_host_viewer_invite_handshake() {
        let port = 45912;
        let code = "TEST8899".to_string();
        let share = Arc::new(AtomicBool::new(false));
        let allow = Arc::new(AtomicBool::new(false));
        let rep = Arc::new(Mutex::new(None));

        let host = start_host_session(port, code.clone(), share, allow, rep);
        std::thread::sleep(Duration::from_millis(120));

        // 1. Wrong code should error
        let bad_viewer = start_viewer_session("127.0.0.1".to_string(), port, "WRONGCOD".to_string());
        let mut got_err = false;
        for _ in 0..20 {
            if let Ok(ev) = bad_viewer.rx.recv_timeout(Duration::from_millis(100)) {
                if matches!(ev, RemoteEvent::Error(_)) {
                    got_err = true;
                    break;
                }
            }
        }
        bad_viewer.stop();
        assert!(got_err, "Expected auth error for wrong invite code");

        // 2. Correct code should connect
        let ok_viewer = start_viewer_session("127.0.0.1".to_string(), port, code);
        let mut got_ok = false;
        for _ in 0..20 {
            if let Ok(ev) = ok_viewer.rx.recv_timeout(Duration::from_millis(100)) {
                if matches!(ev, RemoteEvent::PeerConnected(_)) {
                    got_ok = true;
                    break;
                }
            }
        }
        ok_viewer.stop();
        host.stop();
        assert!(got_ok, "Expected PeerConnected for valid invite code");
    }
}
