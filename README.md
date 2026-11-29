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

## Chạy trên GitHub Codespaces hoặc Linux VPS

Cấu hình `.devcontainer/devcontainer.json` đã khai báo sẵn ảnh Rust Bookworm cùng tự động mở cổng **3030** và **3031**. Trong terminal Codespaces, chỉ cần chạy:

```bash
chmod +x start.sh
./start.sh
```

Mở cổng **3030** được forward trên tab **Cổng (Ports)** để xem giao diện đầy đủ (Frontend trên `3030` tự proxy mọi API tới Backend `3031`, không lo vấn đề port `3031` bị Private).

## Chạy thủ công từng tiến trình

```bash
# Terminal 1 — Backend API (port 3031)
cargo run -p cinema_backend

# Terminal 2 — Frontend SSR (port 3030)
cargo run -p cinema_frontend
```

Hoặc trên Windows PowerShell:

```powershell
./start.ps1
```

## Kiểm thử tự động

```bash
cargo test --workspace
```
