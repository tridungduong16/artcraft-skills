---
name: lightcraft-sculpt-light
description: Tạo chiều sâu và dẫn mắt bằng chỉnh sáng tối cục bộ trong LightCraft. Dùng cho ảnh chân dung, ảnh cưới, ảnh ngược sáng hoặc ánh sáng phẳng khi cần làm nổi chủ thể, giữ khối gương mặt và làm dịu vùng sáng hút mắt.
---

# Tạo chiều sâu bằng ánh sáng trong LightCraft

Khi xem ảnh ở kích thước vừa màn hình, vùng người dùng muốn nhấn nên hút mắt trước. Giữ lại hướng sáng, vùng chuyển sáng tối tạo khối và chi tiết cần thiết như viền tóc, ren, vải trắng hay phản chiếu tự nhiên. Nếu người dùng chỉ muốn nhận xét hoặc thông số, dùng preview hiện tại để chỉ rõ vùng, mask và thông số đề xuất.

## Đọc ảnh và chọn cách chỉnh

1. Xác nhận ảnh đích theo tên, đường dẫn hoặc ID trong LightCraft. Đọc `develop.get` và xuất preview mốc theo [CLI Rust của ArtCraft](../../backends/lightcraft.md). Xem cả khung để biết mắt bị kéo đi đâu, rồi xem vùng quan trọng ở kích thước lớn để phân biệt nếp da, kết cấu vải và vùng mất chi tiết.
2. Xác định điểm muốn người xem nhìn đầu tiên, vùng đang cạnh tranh với nó và vùng tối hoặc viền sáng đang tạo khối. Với ảnh nhóm, xem sáng tối giữa các mặt trước khi quyết định nhấn riêng một người. Nếu độ sáng toàn ảnh đã hợp lý, bắt đầu bằng mask cục bộ. Nếu cả khung cùng thiếu hoặc thừa sáng, cân nhẹ toàn ảnh, render lại rồi xác định vùng cục bộ.
3. Chọn thao tác cục bộ theo dấu hiệu trong bảng.

| Dấu hiệu | Cách chỉnh | Chi tiết cần kiểm tra |
| --- | --- | --- |
| Gương mặt chìm trong ảnh ngược sáng | Dùng brush mềm hoặc radial vừa vùng mặt và cổ cần nâng. Tăng Exposure hoặc Shadows theo lượng chi tiết thiếu. | Chuyển sáng liền mạch giữa mặt và cổ. Giữ bóng dưới cằm, nếp da và viền sáng của tóc. |
| Nước, trời hoặc mảng nền sáng kéo mắt khỏi chủ thể | Dùng linear cho vùng sáng trải từ mép ảnh, radial hoặc brush cho vùng khu trú. Hạ Highlights trước nếu chỉ các đỉnh sáng gây chú ý. Khi cả mảng quá sáng, giảm Exposure cục bộ. | Giữ độ sáng có lý của nguồn sáng và phản chiếu. Dùng viền mềm hoặc trừ phần giao với chủ thể nếu mask lấn vào tóc, da hay trang phục. |
| Ánh sáng phẳng dù chủ thể đã đủ sáng | Tăng nhẹ chênh lệch sẵn có giữa mặt hướng sáng và bóng bằng hai mask nhỏ hoặc giảm sáng nền ngay sau chủ thể. | Giữ chuyển độ tự nhiên trên má và hàm. Nếu nhìn nhỏ đã thấy mảng sáng tối riêng rẽ, giảm cường độ hoặc sửa hình mask. |

Ví dụ với cô dâu cạnh hồ, nếu mặt nước hút mắt trước, thử dịu mảng phản chiếu rồi mới quyết định có cần thêm sáng lên mặt và cổ. So chi tiết tóc ngược sáng, ren váy và vùng chuyển sáng tối trên da sau mỗi thay đổi.

## Áp dụng bằng CLI Rust của ArtCraft

1. Chọn riêng ảnh đích bằng `library.select` với `mode: "replace"` trước khi chỉnh. Các lệnh `mask.*` tác động lên ảnh active. Kiểm tra lại ID nếu đổi ảnh trong lúc làm. Đọc `history.list` để ghi vị trí mốc trước khi thử. Nếu cần cân toàn ảnh, tra control bằng `develop.controls` rồi dùng `develop.set`.
2. Tra tham số lệnh qua `engine.commands`. Gọi `mask.add`, đặt tên theo mục đích như `Nâng sáng mặt và cổ` hoặc `Dịu phản chiếu`. Lấy `activeMask` trả về rồi truyền rõ ID đó vào `mask.brushStroke`, `mask.adjust` hoặc `mask.addComponent`. Tạo mask riêng cho từng hiệu ứng để dễ tinh chỉnh. Brush, radial và linear dùng được khi hình vùng đã rõ. Chọn mask AI khi đường viền thực sự cần tách và phiên LightCraft có mô hình tương ứng.
3. Tọa độ mask chuẩn hóa từ `0` đến `1`, gốc ở góc trên trái. Với crop chữ nhật có góc xoay bằng 0, tắt lật ảnh và dùng phối cảnh mặc định, đọc `crop.geometry.rect` từ `develop.get` rồi đổi điểm `(u, v)` đo trên preview đã crop thành `(x0 + u × (x1 − x0), y0 + v × (y1 − y0))`. Nếu tính bán kính radial từ preview crop, nhân từng trục với chiều rộng hoặc chiều cao tương ứng của khung crop chuẩn hóa. Với hình học khác, kiểm tra vị trí bằng một mask thử nhỏ trên preview trước khi chỉnh cả vùng.
4. Thêm từng hiệu ứng và render lại trước khi tăng độ mạnh. So với mốc bằng preview cùng crop, góc xoay và kích thước. Nếu thử một thay đổi khiến ảnh kém hơn, giảm `amount`, sửa phạm vi mask hoặc quay lại bước đã kiểm tra bằng `history.restore` trên đúng ảnh. Khi mốc chưa có bước History để quay lại, dùng Undo cho các thao tác của lượt thử. Nếu mốc ban đầu có các bước History phía sau cần giữ, thử trên bản sao ảo để tránh thay nhánh chỉnh sửa.

## Kiểm tra trước khi giao

- Xem toàn khung và xác nhận điểm nhấn đúng brief. So ảnh ở kích thước lớn tại vùng chuyển giữa sáng và tối, đặc biệt quanh tóc, hàm, cổ và viền áo. Quay lại sửa nếu có quầng, đường viền mask, da bệt hoặc mảng vải trắng mất chi tiết.
- Dừng ở phiên bản nhẹ nhất đạt hiệu quả mong muốn. Đọc lại `develop.get` để xác nhận các mask đã áp dụng trên đúng ảnh. Khi đã chỉnh trực tiếp, cho xem trước và sau và nêu các vùng đã xử lý. Xuất file khi người dùng cần bản giao.
