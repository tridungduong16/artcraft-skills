---
name: lightcraft-color-harmony
description: Chỉnh hòa sắc ảnh trong LightCraft bằng White Balance, Color Mixer và mask theo dải màu. Dùng khi ảnh bị ám màu, nền quá rực, da lẫn màu môi trường hoặc cần một bảng màu có chủ đích.
---

# Chỉnh hòa sắc trong LightCraft

Xem ảnh ở kích thước xem thông thường rồi chọn màu chủ đạo, màu nhấn và vùng cần giữ đúng sắc như da, váy trắng hoặc sản phẩm. Lấy chúng từ ảnh và brief. Chỉnh đến khi màu nhấn hỗ trợ điểm nhìn và nền còn đủ sắc độ để mô tả cảnh.

## Đọc màu trước khi chỉnh

| Dấu hiệu | Quyết định chỉnh |
| --- | --- |
| Da, nền và vật trung tính cùng lệch màu | Kiểm tra một vùng trung tính có chi tiết, được chiếu bởi nguồn sáng chính. Chỉnh Temperature và Tint toàn ảnh, rồi đối chiếu da và vật trắng. Tránh lấy mẫu ở vùng cháy sáng hoặc vật trắng đang phản chiếu màu. |
| Hai vùng nhận ánh sáng khác nhau | Cân White Balance theo chủ thể hoặc nguồn sáng chính. Chỉnh Temperature hoặc Tint cục bộ cho vùng lệch còn lại, giữ chênh lệch ấm lạnh có chủ đích giữa các nguồn sáng. |
| Cây, bảng hiệu hoặc trang phục hút mắt quá mạnh | Giảm Saturation hoặc Luminance của dải màu đang tranh điểm nhìn. Nếu da, hoa hoặc trang phục dùng chung dải màu, giới hạn bằng mask. |
| Ảnh đã cân màu nhưng các màu thiếu liên kết | Chọn một màu chủ đạo và một màu nhấn có sẵn. Dịch Hue nhẹ ở dải gây lạc tông, rồi kiểm tra chuyển độ và vật liệu thật. Color Grading chỉ cần khi thêm sắc vào vùng sáng hoặc vùng tối phục vụ brief. |

Ví dụ với ảnh cưới trong vườn, kiểm tra sắc da và váy trắng sau khi cân nguồn sáng chính. Nếu lá xanh gắt đang lấn gương mặt, giảm riêng độ bão hòa của lá. Nếu da đón ánh xanh từ cây, sửa ám trên vùng da đó bằng một mask riêng và đối chiếu mặt với cổ.

## Thao tác

1. Dùng [CLI Rust của ArtCraft](../../backends/lightcraft.md) để chọn ảnh, đọc Develop và lưu preview mốc. Với yêu cầu chỉ góp ý, nêu màu cần giữ, dải cần chỉnh và lý do trên preview.
2. Tra `develop.controls` theo `color`, `mixer` hoặc `grading` trước khi dùng `develop.set`. Ví dụ `mixer.green.sat` là Saturation của dải xanh lá. Đổi một thuộc tính trước để thấy dải màu thực tế bị tác động, rồi quyết định có cần chỉnh Hue hoặc Luminance.
3. Khi cần khoanh màu, tạo `mask.add` với `kind: "colorRange"`, lấy ID trả về rồi dùng `mask.sampleColor` ở một điểm đại diện. Kiểm tra các vật cùng dải. Có thể giới hạn vùng bằng brush hoặc thành phần subtract/intersect, rồi chỉnh `temp`, `tint`, `hue` hoặc `saturation` với `mask.adjust`. Với ám màu do ánh sáng đổ lên một vùng, brush hoặc gradient mềm thường bám đúng vùng chiếu sáng.
4. So preview trước và sau ở cùng crop. Kiểm tra sắc da qua mặt, cổ và tay, chi tiết vùng trắng, chuyển độ của lá và vùng bão hòa cao. Nếu viền màu bị gắt hoặc màu da lệch, thu hẹp mask hoặc giảm mức chỉnh trước khi giao.
