---
name: lightcraft-black-and-white
description: Chuyển ảnh sang đen trắng trong LightCraft bằng B&W Mixer, tone curve và mask. Dùng khi cần tách chủ thể và nền bằng sắc xám, giữ chi tiết vùng sáng tối hoặc tạo bản monochrome có chủ đích.
---

# Chỉnh ảnh đen trắng trong LightCraft

Đọc ảnh màu trước để biết các vật đang tách nhau nhờ màu hay nhờ độ sáng. Xác định vùng muốn hút mắt, vật cần còn chi tiết ở vùng sáng, và bóng sâu nào tạo hình. Khi màu biến mất, điều chỉnh để các vùng đó vẫn đọc được.

## Tạo phân lớp sắc xám

1. Lưu preview màu. Chọn riêng ảnh đích rồi chuyển bằng `develop.treatment` với `bw: true` qua [CLI Rust của ArtCraft](../../backends/lightcraft.md). Kiểm tra bản đen trắng cơ sở ở kích thước xem thông thường. Nếu một kênh phản ứng yếu, xem lại Color Mixer và các mask giảm bão hòa có sẵn trên bản đang thử. Khi brief cần cả bản màu và bản đen trắng, tạo bản sao ảo bằng `photo.virtualCopy` và chọn ID mới.
2. Xem cặp vùng đang nhập thành cùng sắc xám. Tra `develop.controls` của `bwMix`. Dùng `develop.set` với các kênh gốc như `bw.orange`, `bw.green` hoặc `bw.blue`, mỗi lần một dải để thấy vật nào thay đổi. Nếu da và nền dùng chung dải, dùng mask cục bộ để kiểm soát từng bên. Khi muốn thử một xuất phát điểm khác, `develop.autoBwMix` tạo bản mix tự động, rồi so với bản mốc.
3. Chỉnh tương phản sau khi đã tách vùng. Dùng light controls hoặc `develop.curve` với `channel: "master"` để giữ khoảng chuyển trong midtones nơi có mặt và chất liệu. Dùng mask nâng hoặc hạ riêng vùng dẫn mắt. Với ảnh có váy trắng, mây hoặc da dưới nguồn sáng mạnh, xem texture vùng sáng trước khi tăng Whites. Giữ chi tiết trong vùng bóng quan trọng.
4. Đặt grain khi brief cần chất ảnh phim. Kiểm tra ở kích thước giao và 100%, nhất là vùng trời, vùng chuyển xám trên da và đường biên có sắc màu mạnh trong bản gốc.

Ví dụ với chân dung cạnh hàng cây, da và lá có thể bằng sáng sau khi chuyển. Thử hạ kênh lá thực tế, thường là Green hoặc Yellow, sau đó so da, tóc và trang phục. Nếu kênh đó kéo theo vùng cần giữ, thu phạm vi bằng mask và dùng ít tương phản cục bộ hơn.

Khi chỉ cần đề xuất, nêu cặp vùng cần tách và kênh hoặc mask sẽ thử. Khi đã chỉnh, so bản đen trắng cuối với bản đen trắng cơ sở ở cùng crop. Kiểm tra viền, vùng mất chi tiết và chuyển xám trước khi xuất.
