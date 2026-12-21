# Liquid Glass (bản thử nghiệm trên fork)

Vào **Thiết lập → Chung → Liquid Glass** để bật. Tùy chọn mặc định tắt,
lưu qua lần mở lại, và đi theo tông Sáng/Tối/Hệ thống. OLED vẫn giữ nền
đen: hiệu ứng tự tạm ngưng ở chế độ này mà không xóa tùy chọn đã lưu.

Lấy cảm hứng từ [Apple HIG: Materials](https://developer.apple.com/design/human-interface-guidelines/materials):
tạo sự phân tầng cho điều hướng và thao tác, không phủ hiệu ứng lên bong
bóng tin nhắn hoặc danh sách hội thoại. Thanh điều hướng trái, đầu hội thoại
và khung soạn tin có màu chuyển nhẹ; nền khung soạn đặc khi có hình nền chat.
Đây là vật liệu GPUI đa nền tảng dựa trên gradient, không phải hiệu ứng
khúc xạ của hệ điều hành Apple. Không thay thanh tiêu đề native trên Windows
hay macOS và không thêm thư viện hoặc hoạt ảnh.

## Kiểm tra trước khi phát hành

- Bật/tắt trực tiếp trong app. Mở lại và kiểm tra lựa chọn còn được giữ.
- Thử Sáng, Tối, Hệ thống và OLED, với cửa sổ rộng/hẹp và mức zoom khác nhau.
- Dùng hội thoại thử với hình nền sáng và tối. Kiểm tra chữ nhập, con trỏ,
  viền focus, tệp đính kèm và thao tác ở cả hai phía dưới của khung chat.
- Xác nhận cuộn, nhập tiếng Việt, kéo thả tệp và điều hướng bàn phím vẫn
  hoạt động. Kiểm tra thao tác cửa sổ Windows và chế độ tương phản cao.
- Chạy cổng CI trên các nền tảng, xác nhận hình ảnh trên ứng dụng thật và
  dùng nhận diện riêng nếu phân phối công khai bản sửa đổi (xem TRADEMARK.md).
