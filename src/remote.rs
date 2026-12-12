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
    ChatReceived(String),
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

pub struct RemoteSessionHandle {
    pub stop_flag: Arc<AtomicBool>,
    pub chat_tx: mpsc::Sender<String>,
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
    shared_report: Arc<Mutex<Option<ScanReport>>>,
) -> RemoteSessionHandle {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_clone = stop_flag.clone();
    let (tx, rx) = mpsc::channel();
    let (chat_tx, chat_rx) = mpsc::channel::<String>();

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
                    while !stop_clone.load(Ordering::SeqCst) {
                        // Outgoing chat
                        let mut write_failed = false;
                        while let Ok(msg) = chat_rx.try_recv() {
                            if write_packet(&mut stream, MSG_CHAT, msg.as_bytes()).is_err() {
                                write_failed = true;
                                break;
                            }
                        }
                        if write_failed {
                            let _ = tx.send(RemoteEvent::PeerDisconnected);
                            break;
                        }

                        // Incoming chat/control (drain all available packets)
                        let mut disconnected = false;
                        loop {
                            match reader.read_packet(&mut stream) {
                                Ok(Some((MSG_CHAT, payload))) => {
                                    let msg = String::from_utf8_lossy(&payload).to_string();
                                    let _ = tx.send(RemoteEvent::ChatReceived(msg));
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

                        // Outgoing screen frame (if enabled)
                        if share_screen.load(Ordering::SeqCst) {
                            if let Ok(jpeg) = capture_screen_jpeg() {
                                if write_packet(&mut stream, MSG_FRAME, &jpeg).is_err() {
                                    let _ = tx.send(RemoteEvent::PeerDisconnected);
                                    break;
                                }
                            }
                        }
                        std::thread::sleep(Duration::from_millis(220));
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
        chat_tx,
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
    let (chat_tx, chat_rx) = mpsc::channel::<String>();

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
        match reader.read_packet_blocking(&mut stream, Duration::from_secs(10)) {
            Ok((MSG_AUTH_OK, _)) => {
                let _ = tx.send(RemoteEvent::PeerConnected(target.clone()));
            }
            Ok((MSG_AUTH_ERR, payload)) => {
                let msg = String::from_utf8_lossy(&payload).to_string();
                let _ = tx.send(RemoteEvent::Error(msg));
                return;
            }
            _ => {
                let _ = tx.send(RemoteEvent::Error("Phản hồi xác thực không hợp lệ.".to_string()));
                return;
            }
        }

        let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
        while !stop_clone.load(Ordering::SeqCst) {
            while let Ok(msg) = chat_rx.try_recv() {
                if write_packet(&mut stream, MSG_CHAT, msg.as_bytes()).is_err() {
                    let _ = tx.send(RemoteEvent::PeerDisconnected);
                    return;
                }
            }

            match reader.read_packet(&mut stream) {
                Ok(Some((MSG_REPORT, payload))) => {
                    if let Ok(rep) = serde_json::from_slice::<ScanReport>(&payload) {
                        let _ = tx.send(RemoteEvent::ReportReceived(Box::new(rep)));
                    }
                }
                Ok(Some((MSG_FRAME, payload))) => {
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
                Ok(Some((MSG_CHAT, payload))) => {
                    let msg = String::from_utf8_lossy(&payload).to_string();
                    let _ = tx.send(RemoteEvent::ChatReceived(msg));
                }
                Ok(Some(_)) => {}
                Ok(None) => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(_) => {
                    let _ = tx.send(RemoteEvent::PeerDisconnected);
                    break;
                }
            }
        }
        let _ = tx.send(RemoteEvent::Status("Đã ngắt kết nối.".to_string()));
    });

    RemoteSessionHandle {
        stop_flag,
        chat_tx,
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
    fn test_wifi_host_viewer_invite_handshake() {
        let port = 45912;
        let code = "TEST8899".to_string();
        let share = Arc::new(AtomicBool::new(false));
        let rep = Arc::new(Mutex::new(None));

        let host = start_host_session(port, code.clone(), share, rep);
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
