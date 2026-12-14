# Contributing

Cảm ơn bạn muốn đóng góp cho Laptop Health Check! / Thanks for helping improve
Laptop Health Check.

## Trước khi bắt đầu

- Đọc [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
- Kiểm tra [issues](https://github.com/kyhaotool/laptop-health-check/issues)
  xem vấn đề đã được báo chưa.
- Với thay đổi lớn, mở issue thảo luận trước để tránh làm lại.

## Môi trường phát triển

```bash
git clone https://github.com/kyhaotool/laptop-health-check.git
cd laptop-health-check
cargo build
cargo test
cargo run
```

Yêu cầu và thư viện hệ thống xem mục **Build từ mã nguồn** trong
[README.md](README.md).

## Quy ước code

- Chạy `cargo fmt --all` trước khi commit.
- Chạy `cargo test` và `cargo clippy --all-targets`.
- Giữ thay đổi tập trung; tránh format lại toàn bộ file không liên quan.
- UI song ngữ: khi thêm chuỗi tiếng Việt, cập nhật cả chuỗi tiếng Anh trong
  `src/i18n.rs` hoặc trong tab tương ứng.
- Không đưa mật khẩu, token, IP thật, tên máy hoặc dữ liệu quét cá nhân vào
  commit, ảnh chụp hay issue.
- Với thay đổi remote support, ghi rõ đã thử trên nền tảng nào (X11, Wayland,
  Windows) và có liên quan đến Sunshine/Moonlight/Tailscale không.

## Commit và pull request

- Commit message ngắn, thì hiện tại hoặc mệnh lệnh, ví dụ:
  `Storage: show folder usage totals`.
- Một PR nên giải quyết một vấn đề hoặc một tính năng.
- Điền mẫu PR, mô tả cách kiểm thử và ảnh chụp nếu là thay đổi giao diện.
- Link issue liên quan (`Fixes #123`).

## Giấy phép đóng góp

Bằng việc gửi pull request, bạn đồng ý cấp phép đóng góp của mình theo
**MIT License** của dự án và xác nhận bạn có quyền làm điều đó.
