# VietnameseFix

Chạy kèm bộ gõ Vietnamese Telex của Windows, sửa lỗi mất và lặp chữ trong Discord và những ứng dụng bạn chọn. Bàn phím vẫn để VIE.

## Cài đặt

Chạy `VietnameseFix-0.2.0-setup.exe`. Không cần quyền admin. File chưa ký số nên Windows có thể cảnh báo.

Cài bản mới đè lên bản cũ được, kể cả khi chương trình đang chạy. Gỡ trong Settings > Apps; danh sách ứng dụng của bạn được giữ lại.
## Dùng

Mở VietnameseFix từ Start. Biểu tượng chữ V hiện ở khay hệ thống: xanh là đang sửa cho ứng dụng phía trước, xám là không can thiệp.

- **Thêm hoặc bỏ ứng dụng:** mở ứng dụng đó rồi nhấn `Ctrl+Alt+Shift+V`. Nên nhấn trước khi gõ, đừng nhấn giữa một từ.
- **Menu:** nhấp vào biểu tượng để thêm hoặc bỏ ứng dụng, tạm dừng, bật khởi động cùng Windows, hoặc thoát.

Danh sách nằm ở `%APPDATA%\VietnameseFix\rules.json`, ban đầu chỉ có Discord. Sửa file bằng tay thì phải mở lại chương trình.

Phím chỉ được nhận khi ứng dụng trong danh sách ở phía trước. Không ghi phím ra file, không kết nối mạng.

## Giới hạn

- Ô mật khẩu cũng được ghép dấu, để gõ được mật khẩu có tiếng Việt. Mật khẩu không dấu thì chuyển sang ENG trước khi gõ.
- Ô tự điền gợi ý chỉ được xử lý riêng trong các trình duyệt phổ biến và Excel (danh sách `COMPLETING` trong `src/keyboard.rs`).
- Không can thiệp được vào cửa sổ chạy quyền admin.

## Cách hoạt động

1. `keyboard.rs`: khi ứng dụng trong danh sách ở phía trước và bàn phím là VIE, chữ cái được giữ lại trước khi bộ gõ Windows nhận.
2. `telex.rs`: ghép dấu, tính lại cả từ sau mỗi phím.
3. `keyboard.rs`: xóa phần khác và gửi chữ mới trong một lần. Ở ô có gợi ý, một ký tự tạm được gõ đè lên gợi ý trước.

`tests/windows-telex.tsv` là kết quả ghi lại từ bộ gõ Windows; phần ghép dấu phải khớp với toàn bộ file này.

## Build

    cargo test
    cargo build --release

Đóng gói bộ cài đặt cần Inno Setup 6 (`winget install JRSoftware.InnoSetup`):

    pwsh scripts/package.ps1
