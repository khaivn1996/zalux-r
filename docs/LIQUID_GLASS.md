# Liquid Glass trên fork

Vào **Thiết lập → Chung → Liquid Glass** để bật. Tùy chọn mặc định tắt,
lưu qua lần mở lại, và đi theo tông Sáng/Tối/Hệ thống. OLED vẫn giữ nền
đen: hiệu ứng tự tạm ngưng mà không xóa tùy chọn đã lưu.

Bản này sử dụng nền chuyển sắc xanh–tím phủ toàn khung bên trong ứng dụng,
với các lớp phủ bán trong ở danh sách hội thoại, bong bóng tin và ô soạn.
Tin đi giữ màu nhấn; sticker, bình chọn, ảnh độc lập và tin có kiểu chữ riêng
giữ nguyên cách hiển thị. Khi dùng ảnh nền chat, ứng dụng làm mờ một bản sao
trên luồng nền, thêm lớp phủ để giữ độ đọc và chỉ giữ kết quả cho ảnh đang dùng.
Cài đặt ảnh gốc không đổi. Lúc đợi làm mờ, nền chuyển sắc vẫn hiện.

Thiết kế lấy cảm hứng từ [Apple HIG: Materials](https://developer.apple.com/design/human-interface-guidelines/materials).
Đây là hiệu ứng kính trên nền bên trong Zalux, không chụp desktop, không làm
mờ từng bong bóng khi cuộn và không đổi thanh tiêu đề Windows. Không thêm
thư viện, shader hoặc hoạt ảnh.

## Kiểm tra bản thử Windows

- Trong một hội thoại với tin đến và tin đi, bật/tắt ở cùng một góc để so sánh
  nền, bong bóng và ô nhập. Thử ở Sáng, Tối, Hệ thống và OLED, cửa sổ rộng/hẹp.
- Thử không dùng ảnh nền và dùng ảnh sáng/tối. Đổi nhanh giữa các hội thoại
  có ảnh khác nhau: ảnh cũ không được lóe lên, và ảnh gốc phải trở lại khi tắt.
- Thử tin chữ, tin có ảnh kèm chú thích, tin đang gửi, tin lỗi, sticker và
  bình chọn; kiểm tra nhập tiếng Việt, focus, chọn chữ, cuộn và kéo thả.
- Thoát hẳn, mở lại và kiểm tra tùy chọn được giữ. Thử trong môi trường
  Windows cách ly, không dùng chung dữ liệu hoặc phiên đăng nhập đang chạy.
- Trước khi phát hành công khai, xác nhận giao diện trên ứng dụng thật và
  hoàn tất nhận diện riêng (xem TRADEMARK.md).
