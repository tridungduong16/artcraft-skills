---
name: lightcraft-raw-enhance
description: Chỉnh từng ảnh RAW, kể cả Sony ARW và ảnh cưới, trong LightCraft qua CLI Rust của ArtCraft. Dùng cho cân sáng, chỉnh màu, retouch, chuyển đen trắng, ảnh tham chiếu OpenAI hoặc chuyển TIFF 16-bit sang PhotoCraft.
---

# Chỉnh đẹp ảnh RAW trong LightCraft

Mặc định chỉnh trên một ảnh RAW đã xác nhận. Khi người dùng chỉ cần nhận xét hoặc thông số, dùng preview để giao đề xuất. Khi họ chỉ cần một ảnh tham chiếu, dùng nhánh ảnh tham chiếu rồi giao ảnh đó. Khi brief yêu cầu ba hướng để lựa chọn, mở [So sánh ba phong cách](../lightcraft-reference-chooser/SKILL.md) trước các bước chỉnh RAW.

## Quy trình

1. **Lấy ảnh mốc.** Xác nhận RAW theo tên, đường dẫn và ID. Mở [CLI Rust của ArtCraft](../../backends/lightcraft.md), đọc Develop gồm crop và mask, rồi xuất preview sRGB cạnh dài khoảng 1.600–1.800 px. Đọc hướng sáng, ám màu, chi tiết vùng sáng tối và vùng nào đang hút mắt.
2. **Chọn kỹ thuật chuyên sâu theo ảnh.** Khi cần chỉnh trực tiếp, cân White Balance, Exposure, Highlights hoặc Shadows theo vấn đề toàn ảnh. Dùng profile ống kính phù hợp nếu brief cần chỉnh quang học. Sau đó đọc hướng dẫn tương ứng và áp dụng trên ảnh active qua CLI Rust.

| Mục tiêu | Skill |
| --- | --- |
| Làm chủ thể nổi lên, tạo chiều sâu, dịu nền sáng | [Tạo chiều sâu bằng ánh sáng](../lightcraft-sculpt-light/SKILL.md) |
| Cân bảng màu, sửa ám, làm dịu màu nền | [Chỉnh hòa sắc](../lightcraft-color-harmony/SKILL.md) |
| Sửa da cục bộ, giữ kết cấu và nhận diện | [Hoàn thiện chân dung](../lightcraft-portrait-finish/SKILL.md) |
| Tạo bản đen trắng có phân lớp sáng tối | [Chỉnh ảnh đen trắng](../lightcraft-black-and-white/SKILL.md) |

3. **Dùng OpenAI khi brief yêu cầu.** Khi cần phân tích qua API hoặc thử tone bằng ảnh tham chiếu, dùng [lệnh Rust và cấu hình .env](references/openai.md). Xem ảnh hoặc đề xuất trả về, rồi chọn những thay đổi khả thi trên RAW. Giữ nhận diện, hình thể, bố cục và chi tiết thật theo brief.
4. **So trước và sau.** Render ở cùng crop, profile và kích thước. Kiểm tra da, váy trắng, vùng tối và viền mask. Khi vùng retouch nhỏ, xem ở 100%. Với yêu cầu “loop N lần”, lấy bản tốt nhất làm mốc của lượt kế tiếp. Với “N phiên bản”, bắt đầu từng hướng từ cùng Develop ban đầu.
5. **Giao ảnh.** Khi cần bản giao ánh sáng và màu, ưu tiên JPEG sRGB đủ độ phân giải theo crop và theo định dạng người dùng yêu cầu. Với retouch cần layer, chuyển TIFF 16-bit sang [PhotoCraft](references/photocraft.md) rồi lưu PSD và bản giao phù hợp. Dùng đường dẫn đầu ra mới. Kiểm tra ảnh xuất mở được, có kích thước và profile phù hợp. Nêu thay đổi chính và đính kèm ảnh tham chiếu nếu đã tạo.
