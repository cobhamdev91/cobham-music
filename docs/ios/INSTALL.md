# Cài đặt Cobham Music trên iPhone (iOS)

Cobham Music iOS dùng lõi **Rust** (`crates/cobham-ios-ffi`, lấy stream trực tiếp bằng InnerTube không cần `yt-dlp`) kết hợp giao diện **SwiftUI** có phát nhạc nền (`AVAudioSession`), điều khiển màn hình khóa / Dynamic Island (`MPNowPlayingInfoCenter`), lời bài hát chạy đồng bộ và tải nhạc ngoại tuyến.

---

## Cách 1 — Cài nhanh qua AltStore / SideStore (khuyên dùng, không cần máy Mac)

1. Push repo lên GitHub và chạy workflow **Build iOS IPA** (`.github/workflows/build-ios.yml`) trên GitHub Actions (`macos-latest`) để tự tạo file `CobhamMusic-iOS.ipa` (hoặc tạo tag `v0.1.0` khi sẵn sàng phát hành).
2. Trên iPhone đã cài **SideStore** (tự gia hạn qua Wi-Fi không cần cắm máy tính) hoặc **AltStore**:
   - Mở mục **Sources → `+`** và dán URL file `altstore-source.json` của repo (hoặc mở trực tiếp file `CobhamMusic-iOS.ipa` tải từ GitHub Actions Artifacts / Releases).
   - Bấm **Install** — AltStore/SideStore sẽ tự ký app bằng Apple ID cá nhân của bạn.
3. Vào **Cài đặt iPhone → Cài đặt chung → Quản lý VPN & Thiết bị** → Tin cậy tài khoản nhà phát triển cá nhân.

## Cách 2 — Build & cài trực tiếp bằng Xcode (nếu có máy Mac)

```sh
rustup target add aarch64-apple-ios
cargo build --release --target aarch64-apple-ios -p cobham-ios-ffi
mkdir -p ios/Libs
cp target/aarch64-apple-ios/release/libcobham_ios_ffi.a ios/Libs/

cd ios
brew install xcodegen
xcodegen generate
open CobhamMusic.xcodeproj
```

Chọn Team ký của bạn trong **Signing & Capabilities**, cắm iPhone và bấm **Run (`⌘R`)**.

## Chính sách & Quyền riêng tư
- Chính sách quyền riêng tư song ngữ: [PRIVACY.md](../../PRIVACY.md)
- Điều khoản sử dụng cá nhân & giấy phép bên thứ ba: [TERMS.md](../../TERMS.md)
- Khai báo Apple iOS 17+ Privacy Manifest: `ios/CobhamMusic/PrivacyInfo.xcprivacy` (không theo dõi, không thu thập dữ liệu).
