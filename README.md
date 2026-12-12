# Laptop Health Check (Tải & Cài đặt)

Repo này chỉ phát hành **file cài/tải về**. Mã nguồn không công khai.

## Windows (EXE / Setup)
- Tải trực tiếp: https://github.com/kyhaotool/laptop-health-check/releases/latest/download/laptop-health-check-1.0.3-windows-x64.exe
- Setup installer: https://github.com/kyhaotool/laptop-health-check/releases/latest/download/LaptopHealthCheck-Setup-1.0.3-x64.exe
- Tất cả file + SHA256: https://github.com/kyhaotool/laptop-health-check/releases/latest

## Cài qua npm (Windows/Linux, cần Node.js 18+)
```bash
npm i -g github:kyhaotool/laptop-health-check
laptop-health-check
```

Nếu cài lỗi hoặc muốn cài lại sạch (xóa kỹ bản hỏng):
```powershell
npm uninstall -g laptop-health-check
npm cache clean --force
# Xóa thủ công phần còn sót (nếu còn)
Remove-Item -Recurse -Force "$env:APPDATA\npm\node_modules\laptop-health-check" -ErrorAction SilentlyContinue
Remove-Item -Force "$env:APPDATA\npm\laptop-health-check*" -ErrorAction SilentlyContinue
# Cài lại
npm i -g github:kyhaotool/laptop-health-check#main
laptop-health-check
```

## Linux (sudo, 1 lệnh)
```bash
curl -fsSL https://raw.githubusercontent.com/kyhaotool/laptop-health-check/main/scripts/install-linux.sh | sudo bash
```

## Gỡ cài đặt (Uninstall)

### Windows
- Nếu cài bằng **Setup**: mở *Settings > Apps* (hoặc Control Panel) và gỡ **Laptop Health Check**.
- Nếu cài bằng **npm**:
```powershell
npm uninstall -g laptop-health-check
```
- Nếu dùng file **.exe portable**: xóa file `.exe` là xong.

### Linux
```bash
sudo rm -f /usr/local/bin/laptop-health-check
sudo rm -f /usr/share/applications/laptop-health-check.desktop
sudo rm -f /usr/share/icons/hicolor/scalable/apps/laptop-health-check.svg
sudo rm -f /usr/share/icons/hicolor/256x256/apps/laptop-health-check.png
rm -rf ~/.local/share/laptop-health-check
```

### npm (mọi nền tảng)
```bash
npm uninstall -g laptop-health-check
```
