**Cobham Music** là ứng dụng nghe nhạc YouTube Music viết thuần bằng **Rust** (`egui` + `symphonia` + `rodio`), không nhúng trình duyệt Chromium nên khởi động tức thì và tiêu thụ RAM/CPU rất thấp.

### Tính năng nổi bật
- **Trang chủ & Khám phá**: tự tải các danh sách gợi ý, tâm trạng, bảng xếp hạng ngay khi mở app; hỗ trợ đăng nhập 1 chạm từ trình duyệt để đồng bộ playlist & bài đã thích.
- **Lời bài hát chạy đồng bộ (Synced Lyrics)**: lấy lời LRC từ LRCLIB (tự fallback sang YouTube Music), tự cuộn theo câu đang hát và bấm vào từng câu để tua trực tiếp.
- **Toàn màn hình & Mini Player**: chế độ Now Playing toàn cửa sổ (`F11`) với nền chuyển màu theo ảnh bìa, và chế độ **Mini Player** nổi luôn trên cùng (`Ctrl+M`).
- **Bộ chỉnh âm 6 băng tần (Equalizer)**: bộ lọc biquad DSP thời gian thực với 8 preset, đồ thị đáp tuyến tần số và cập nhật trực tiếp không ngắt nhạc.
- **Tải nghe ngoại tuyến & Chọn chất lượng**: lưu bài hát trực tiếp vào thư mục dữ liệu của Cobham Hub để phát không cần mạng; tích hợp **MPRIS2** cho phím media hệ thống trên Linux.
