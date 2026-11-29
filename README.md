# Nocturne Cinema — Ứng dụng Phim Giải Trí Full-Stack Rust

Ứng dụng web xem phim giải trí viết hoàn toàn bằng **Rust** (Workspace 3 crate: `shared`, `backend`, `frontend` dùng **Axum 0.8 + Tokio + Reqwest + Serde**), chạy tách 2 cổng:

- **Frontend SSR + Reverse Proxy `/api/*`**: `0.0.0.0:3030` (`cinema_frontend`)
- **Backend REST API + Lưu trữ JSON + WebVTT Subtitles**: `0.0.0.0:3031` (`cinema_backend`)

## Tính năng chính

- **Kho phim điện ảnh & phim bộ tuyển chọn**: Tìm kiếm tức thì, lọc theo `Phim lẻ` / `Phim bộ`, thể loại, sắp xếp theo điểm / năm / tên.
- **Phòng chiếu tương tác & Phụ đề song ngữ WebVTT (`/title/{id}`)**:
  - Trình phát HTML5 `<video>` hỗ trợ **Song ngữ VI + EN**, **Tiếng Việt**, **English**, hoặc **Tắt phụ đề** qua endpoint `/api/subtitles/{id}`.
  - Tự động lưu mốc thời gian xem (`POST /api/history`) mỗi 5 giây và hiển thị nút **Xem tiếp** khi quay lại.
  - Phím tắt trong phòng chiếu: `Space` (Phát/Tạm dừng), `←` / `→` (Tua ±10s), `C` (Đổi chế độ phụ đề), `F` (Toàn màn hình).
  - Chọn tập đối với phim bộ (`?ep=...`).
- **Danh sách xem sau & Lịch sử xem (`/watchlist`)**: Lưu/bỏ lưu phim, xem thanh tiến trình và xóa lịch sử xem.
- **Đánh giá & Bình luận khán giả**: Chấm điểm 1–5 sao và tự động cập nhật điểm trung bình của phim.
- **Quản lý rạp & Nhập phim TMDB (`/studio`)**:
  - Thêm phim mới thủ công hoặc xóa phim khỏi kho (`data/cinema_db.json`).
  - Tìm kiếm & nhập phim chỉ với 1 bấm: tự động nối trực tiếp **TMDB API** nếu đặt biến môi trường `TMDB_API_KEY`, hoặc dùng **Kho mở rộng tích hợp** khi chưa có key.

## Chạy ngay trên GitHub Codespaces (Public URL + Cloudflare Quick Tunnel)

Cấu hình [.devcontainer/devcontainer.json](.devcontainer/devcontainer.json) và [start.sh](start.sh) tự động làm hết các bước để đưa cổng `3030` ra Internet mà không cần mở VPS ngoài hay IPv4 tĩnh:

```bash
git pull origin main
./start.sh
```

Khi chạy `./start.sh`, hệ thống tự động:
1. Build workspace (`target/debug/cinema_backend` trên `:3031` và `target/debug/cinema_frontend` trên `:3030`).
2. Cố gắng bật chế độ **Public** cho cổng `3030` của Codespaces (`gh codespace ports visibility 3030:public`).
3. Tự mở **Cloudflare Quick Tunnel** (`https://xxxx.trycloudflare.com` trỏ vào `:3030`) và in ra terminal cùng lúc cả link `*.trycloudflare.com` lẫn link `https://<codespace>-3030.app.github.dev`.

### Tùy chọn nâng cao qua biến môi trường

- `DISABLE_TUNNEL=1 ./start.sh`: Chỉ chạy trên cổng Codespaces / localhost, không mở Quick Tunnel.
- `CF_TUNNEL_TOKEN=<token> ./start.sh`: Dùng tên miền riêng đã trỏ Nameserver về Cloudflare Tunnel thay cho link ngẫu nhiên `trycloudflare.com`.
- `TMDB_API_KEY=<key> ./start.sh`: Bật tìm kiếm và nhập phim trực tiếp từ TMDB API.

> **Lưu ý về DuckDNS (`*.duckdns.org`)**: DuckDNS chỉ hỗ trợ bản ghi `A`/`AAAA` (địa chỉ IP), không hỗ trợ `CNAME` sang `.trycloudflare.com` hay `.app.github.dev`, và GitHub Codespaces không cấp IPv4 mở cổng inbound 80/443 trực tiếp — vì vậy hãy mở bằng link `https://*.trycloudflare.com` hoặc `https://<codespace>-3030.app.github.dev` do `./start.sh` tạo ra (hoặc dùng 1 tên miền trỏ Cloudflare cùng `CF_TUNNEL_TOKEN`).

## Chạy thủ công / trên Windows

```bash
# Terminal 1 — Backend API (port 3031)
cargo run -p cinema_backend

# Terminal 2 — Frontend SSR (port 3030)
cargo run -p cinema_frontend
```

Trên Windows PowerShell:

```powershell
./start.ps1
```

## Kiểm thử tự động

```bash
cargo test --workspace
```
