# Liquid Glass trên fork

Vào **Thiết lập → Chung → Liquid Glass** để bật. Tùy chọn mặc định tắt,
lưu qua lần mở lại, và đi theo tông Sáng/Tối/Hệ thống. OLED vẫn giữ nền
đen: hiệu ứng tự tạm ngưng mà không xóa tùy chọn đã lưu.

Một nền SVG xanh–tím chạy liền dưới ba khối: thanh tiêu đề dạng viên nang,
rail độc lập, và tấm kính chung của danh sách hội thoại, chat và panel thông tin.
Cửa sổ hẹp vẫn dùng drawer cho panel thông tin. Tin đi giữ màu nhấn; sticker,
bình chọn, ảnh độc lập và tin có kiểu chữ riêng giữ cách hiển thị cũ. Ảnh nền chat
tùy chỉnh vẫn được làm mờ một lần ngoài luồng UI; ảnh và bộ lọc đã lưu không đổi.

Windows chọn kiểu thanh tiêu đề lúc mở cửa sổ chính. Sau khi đổi Liquid Glass,
**thoát hẳn từ khay hệ thống rồi mở lại** để áp dụng hoặc trở về thanh tiêu đề hệ thống.
Thanh kính dùng vùng kéo và nút thu nhỏ/phóng to/đóng do GPUI chuyển thành hit-test
Windows; không thay handler đóng xuống khay. Nếu hệ thống bật tương phản cao lúc
mở app, Zalux giữ thanh tiêu đề hệ thống. Không áp dụng kiểu thanh tiêu đề mới
cho cửa sổ lightbox, gọi hoặc chụp ảnh màn hình.

Lấy cảm hứng từ [Apple HIG: Materials](https://developer.apple.com/design/human-interface-guidelines/materials).
Đây là hiệu ứng kính trong app, không chụp desktop, không blur từng tin khi cuộn.
Không thêm thư viện, shader hoặc hoạt ảnh.

## Kiểm tra bản thử Windows

- Trong một hội thoại với tin đến và tin đi, bật/tắt ở cùng một góc để so sánh
  nền, bong bóng và ô nhập. Mở panel thông tin ở cửa sổ rộng để kiểm tra nền
  chạy liền qua ba cột; ở cửa sổ hẹp đảm bảo drawer vẫn dễ đọc. Thử ở Sáng, Tối,
  Hệ thống và OLED.
- Thử không dùng ảnh nền và dùng ảnh sáng/tối. Đổi nhanh giữa các hội thoại
  có ảnh khác nhau: ảnh cũ không được lóe lên, và ảnh gốc phải trở lại khi tắt.
- Thử tin chữ, tin có ảnh kèm chú thích, tin đang gửi, tin lỗi, sticker và
  bình chọn; kiểm tra nhập tiếng Việt, focus, chọn chữ, cuộn và kéo thả.
- Trên Windows cách ly, bật Glass và thoát hẳn từ khay rồi mở lại ở theme Tối.
  Thử kéo cửa sổ, nhấp đúp vùng kéo, thu nhỏ / phục hồi, kéo đổi kích thước,
  Snap qua nút phóng to, và đóng về tray. Sau đó thử màn khóa, đăng xuất và
  mở lại với Windows High Contrast đang bật. Không dùng dữ liệu/phiên đang chạy.
- Trước khi phát hành công khai, xác nhận giao diện trên ứng dụng thật và
  hoàn tất nhận diện riêng (xem TRADEMARK.md).
