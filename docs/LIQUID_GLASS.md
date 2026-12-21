# Liquid Glass trên fork

Vào **Thiết lập → Chung → Liquid Glass** để bật. Tùy chọn mặc định tắt,
lưu qua lần mở lại, và đi theo tông Sáng/Tối/Hệ thống. OLED vẫn giữ nền
đen: hiệu ứng tự tạm ngưng mà không xóa tùy chọn đã lưu.

Bản này dùng một hình sóng xanh–tím vẽ bằng SVG chạy liền dưới cả khung ứng dụng,
với thanh bên trái tách nhẹ và mép khung bo có viền sáng. Danh sách hội thoại,
đầu chat, panel thông tin khi nằm cạnh chat, bong bóng tin và ô soạn có nền
bán trong. Chế độ Sáng dùng cùng hình nền với mức màu dịu hơn.
Tin đi giữ màu nhấn; sticker, bình chọn, ảnh độc lập và tin có kiểu chữ riêng
giữ nguyên cách hiển thị. Khi dùng ảnh nền chat, ứng dụng làm mờ một bản sao
trên luồng nền, thêm lớp phủ để giữ độ đọc và chỉ giữ kết quả cho ảnh đang dùng.
Cài đặt ảnh gốc không đổi. Lúc đợi làm mờ, nền chuyển sắc vẫn hiện.

Thiết kế lấy cảm hứng từ [Apple HIG: Materials](https://developer.apple.com/design/human-interface-guidelines/materials).
Đây là hiệu ứng kính trên nền bên trong Zalux, không chụp desktop, không làm
mờ từng bong bóng khi cuộn. Thanh tiêu đề Windows chỉ đổi màu theo nền,
không thay các nút và hành vi cửa sổ mặc định. Không thêm
thư viện, shader hoặc hoạt ảnh.

## Kiểm tra bản thử Windows

- Trong một hội thoại với tin đến và tin đi, bật/tắt ở cùng một góc để so sánh
  nền, bong bóng và ô nhập. Mở panel thông tin ở cửa sổ rộng để kiểm tra nền
  chạy liền qua ba cột; ở cửa sổ hẹp đảm bảo drawer vẫn dễ đọc. Thử ở Sáng, Tối,
  Hệ thống và OLED.
- Thử không dùng ảnh nền và dùng ảnh sáng/tối. Đổi nhanh giữa các hội thoại
  có ảnh khác nhau: ảnh cũ không được lóe lên, và ảnh gốc phải trở lại khi tắt.
- Thử tin chữ, tin có ảnh kèm chú thích, tin đang gửi, tin lỗi, sticker và
  bình chọn; kiểm tra nhập tiếng Việt, focus, chọn chữ, cuộn và kéo thả.
- Thoát hẳn, mở lại và kiểm tra tùy chọn được giữ. Thử trong môi trường
  Windows cách ly, không dùng chung dữ liệu hoặc phiên đăng nhập đang chạy.
- Trước khi phát hành công khai, xác nhận giao diện trên ứng dụng thật và
  hoàn tất nhận diện riêng (xem TRADEMARK.md).
