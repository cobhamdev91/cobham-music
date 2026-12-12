**Cobham Music** là ứng dụng nghe nhạc YouTube Music viết thuần bằng **Rust** (`egui` + `symphonia` + `rodio`), không nhúng trình duyệt Chromium nên khởi động tức thì và tiêu thụ RAM/CPU rất thấp.

### Tính năng nổi bật
- **Trang chủ & Khám phá**: tự tải các danh sách gợi ý, tâm trạng, bảng xếp hạng ngay khi mở app; hỗ trợ đăng nhập 1 chạm từ trình duyệt (Linux, macOS, Windows) để đồng bộ playlist dài & bài đã thích.
- **Lời bài hát chạy đồng bộ, dịch & phiên âm**: lấy lời LRC từ LRCLIB (tự fallback sang YouTube Music), dịch lời & phiên âm đa ngôn ngữ lưu cache cục bộ, chỉnh độ trễ từng bài (`±0.2s`) và bấm vào câu để tua trực tiếp.
- **Trang Nghệ sĩ, Thông tin & Mini Player**: trang chi tiết nghệ sĩ đầy đủ (Top songs, Albums, tiểu sử, bài liên quan), chế độ Now Playing toàn cửa sổ (`F11`) và **Mini Player** nổi luôn trên cùng có thể thay đổi kích thước (`Ctrl+M`).
- **Bộ chỉnh âm 6 băng tần & Âm thanh**: bộ lọc biquad DSP thời gian thực với 8 preset, chuẩn hóa âm lượng tự động (`loudnessDb`), tốc độ phát (`0.75x–2.0x`) và hẹn giờ tắt nhạc.
- **Tải nghe ngoại tuyến có tiến trình & Khôi phục phiên**: hiển thị tiến trình tải real-time (%, MB, huỷ/thử lại), lưu bài hát để phát không cần mạng, tự khôi phục hàng đợi khi mở lại app và tích hợp **MPRIS2** trên Linux.
