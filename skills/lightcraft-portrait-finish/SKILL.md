---
name: lightcraft-portrait-finish
description: Hoàn thiện chân dung và ảnh cưới trong LightCraft bằng heal và chỉnh cục bộ sắc da. Dùng cho đốm tạm thời, mảng da lệch màu hoặc điểm bóng dầu khi cần giữ nhận diện và kết cấu da.
---

# Hoàn thiện chân dung tự nhiên trong LightCraft

Bắt đầu với diện mạo người trong ảnh và vùng retouch theo brief. Kiểm tra ở mức vừa khung để thấy sắc da chênh nhau ở đâu, rồi mở vùng cần chỉnh ở 100%. Giữ đặc điểm nhận diện, nốt ruồi, tàn nhang, nếp biểu cảm, đường tóc, hình thể và khác biệt tự nhiên giữa các tông da theo brief.

## Chọn công cụ theo dấu hiệu

| Dấu hiệu | Cách chỉnh |
| --- | --- |
| Một đốm nhỏ tạm thời hoặc hạt bụi | Heal với nét vừa phủ đốm. Nếu nguồn tự động kéo vào chi tiết khác, chọn da gần đó có ánh sáng và kết cấu tương tự. |
| Má hoặc cổ có mảng ám xanh, đỏ hay tím | Dùng brush mềm. Chỉnh Tint hoặc Saturation nhẹ và so qua vùng chuyển tiếp, đặc biệt ranh giới mặt và cổ. |
| Quầng mắt, bóng dầu hoặc mảng phản sáng nhỏ | Dùng mask riêng. Nâng nhẹ Shadows cho vùng tối thiếu chi tiết hoặc giảm Highlights trên điểm bóng. Giữ lại bóng tạo khối dưới mắt, trên má và ở cằm. |
| Kết cấu da hơi gắt do ánh sáng chụp | Xem ở 100% và giảm Texture cục bộ khi cần. Kiểm tra lỗ chân lông và độ sắc trên mắt, môi, tóc sau khi render. |

## Thao tác và kiểm tra

1. Chọn riêng ảnh đích và lưu mốc theo [CLI Rust của ArtCraft](../../backends/lightcraft.md). Mở `view.detail` và `view.zoom100` để xác nhận các vùng nhỏ. Nếu người dùng chỉ muốn góp ý, đánh dấu vùng trong mô tả và đề xuất cách chỉnh.
2. Dùng `spot.add` với `mode: "heal"` và `points` chuẩn hóa. `size` là phần của cạnh dài. Nếu đặt nguồn bằng `source`, nó là độ lệch `[dx, dy]` tính từ điểm đích. Xem từng điểm trong preview và dùng `spot.update` khi cần sửa nguồn. Khi LightCraft đã có YuNet, `spot.findBlemishes` với `add: false` có thể gợi ý điểm để xem. Duyệt thủ công và dùng heal riêng lẻ cho những điểm được chọn.
3. Để sửa mảng, tạo một brush bằng `mask.add`, dùng ID đó với `mask.brushStroke` và `mask.adjust`. Tách mảng lệch màu khỏi mảng cần đổi sáng để điều chỉnh từng phần độc lập. Kiểm tra sắc da ở cùng độ phóng đại và ánh sáng so với bản mốc.
4. So trước và sau ở toàn khung và 100%. Xem có vệt lặp da, mép heal, quầng mask hoặc chuyển màu bị đứt quanh hàm và mép tóc. Với retouch cần layer riêng, chuyển theo phần PhotoCraft trong [raw-enhance](../lightcraft-raw-enhance/SKILL.md) nếu người dùng yêu cầu.
