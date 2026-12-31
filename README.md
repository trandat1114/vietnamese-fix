# VietnameseFix

Chạy kèm bộ gõ Vietnamese Telex của Windows, sửa lỗi mất và lặp chữ trong Discord, ChatGPT trên trình duyệt, terminal của VS Code và những ứng dụng bạn chọn. Bàn phím vẫn để VIE.

## Sửa được gì

Bộ gõ Telex của Windows giữ từ đang gõ ở trạng thái "chưa chốt" cho tới khi nhấn cách. Một số ứng dụng xử lý sai trạng thái này. VietnameseFix gửi thẳng chữ đã có dấu, nên ứng dụng không gặp nó nữa.

| Lỗi | Gặp ở | Chỉ có bộ gõ Windows | Có VietnameseFix |
|---|---|---|---|
| Lặp ký tự đầu, mất dấu cách | Ô chat Discord | `cconmefo trèo cây` | `con mèo trèo cây` |
| Lặp ký tự đầu, mất dấu cách | Ô chat ChatGPT, thử trên Edge | `llàmvieecj` | `làm việc` |
| Lặp và dính cả đoạn vừa gõ | Terminal trong VS Code, thử với Claude Code | `iếngvieetjcon gvieetjconmefo` | `con mèo trèo cây` |
| Chữ chưa vào ứng dụng cho tới khi nhấn cách | Ứng dụng chỉ đọc chữ đã chốt, thử với ô nhập WinForms | gõ `caif`, ứng dụng đọc được chuỗi rỗng | `cài` |

Đã thử ngày 31/12/2026 trên Windows 11 với bàn phím Vietnamese Telex:

| Ứng dụng | Chỉ có bộ gõ Windows | Có VietnameseFix |
|---|---|---|
| Discord | Lỗi | Đúng, có sẵn trong danh sách |
| ChatGPT trên Edge, đã đăng nhập | Lỗi | Đúng, có sẵn trong danh sách |
| Terminal của VS Code | Lỗi | Đúng, có sẵn trong danh sách |
| Ô soạn code của VS Code | Đúng | Đúng |
| Windows Terminal | Đúng | Đúng, không cần thêm |
| Excel | Đúng | Đúng, không cần thêm |
| Thanh địa chỉ Edge | Chưa thử | Đúng, có sẵn trong danh sách |

Chrome, Firefox, Brave, Opera, Vivaldi và Cốc Cốc có sẵn trong danh sách nhưng chưa được thử. Ứng dụng khác thêm vào danh sách được bằng phím tắt.

Không sửa được:

- Lỗi của Unikey, EVKey và các bộ gõ khác. VietnameseFix chỉ dành cho bộ gõ có sẵn của Windows, và chỉ kiểu Telex.
- Từ tiếng Anh bị bỏ dấu, ví dụ `test` thành `tét`. Đó là quy tắc Telex: gõ `tesst` để có `test`.

## Cài đặt

Tải file `setup.exe` ở [bản phát hành mới nhất](https://github.com/trandat1114/vietnamese-fix/releases/latest) rồi chạy. Cần Windows 10 hoặc 11 bản 64-bit. Không cần quyền admin. File chưa ký số nên Windows có thể cảnh báo.

Cài bản mới đè lên bản cũ được, kể cả khi chương trình đang chạy. Gỡ trong Settings > Apps; danh sách ứng dụng của bạn được giữ lại.

## Dùng

Mở VietnameseFix từ Start. Biểu tượng chữ V ngược hiện ở khay hệ thống: xanh là đang sửa cho ứng dụng phía trước, xám là không can thiệp.

- **Thêm hoặc bỏ ứng dụng:** mở ứng dụng đó rồi nhấn `Ctrl+Alt+Shift+V`. Nên nhấn trước khi gõ, đừng nhấn giữa một từ.
- **Menu:** nhấp vào biểu tượng để thêm hoặc bỏ ứng dụng, tạm dừng, bật khởi động cùng Windows, hoặc thoát.

Danh sách nằm ở `%APPDATA%\VietnameseFix\rules.json`, ban đầu có Discord, VS Code và các trình duyệt phổ biến. Sửa file bằng tay thì phải mở lại chương trình.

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

Cần Rust và Visual Studio Build Tools (C++).

    cargo test
    cargo build --release

Đóng gói bộ cài đặt cần Inno Setup 6 (`winget install JRSoftware.InnoSetup`):

    pwsh scripts/package.ps1

## Giấy phép

[MIT](LICENSE)
