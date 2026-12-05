---
name: lightcraft-reference-chooser
description: Tạo ba ảnh tham chiếu A, B và C từ cùng một ảnh mốc bằng CLI Rust của ArtCraft. Dùng khi người dùng muốn so ba phong cách chỉnh ảnh và chọn một hướng trước khi chỉnh RAW.
---

# So sánh ba phong cách chỉnh ảnh

## Chọn hướng từ cùng ảnh mốc

1. Xác nhận ảnh đích theo ID và đường dẫn hoặc dùng ảnh người dùng đã cung cấp. Với ảnh trong LightCraft, xuất một JPEG sRGB từ Develop hiện tại bằng [CLI Rust của ArtCraft](../../backends/lightcraft.md). Dùng đúng tệp ảnh mốc đó cho cả ba lượt và giữ trạng thái Develop ở bước này.
2. Quan sát ánh sáng, bảng màu gốc, chủ thể và brief. Chọn ba hướng khác nhau rõ khi nhìn ở cùng kích thước. Phân biệt chúng bằng sắc màu, phân bố sáng tối hoặc độ tương phản. Giữ khuôn mặt, dáng, trang phục, bối cảnh và bố cục trong cùng một brief. Tập trung vào thay đổi có thể tái tạo bằng Develop, Color Mixer và mask trong LightCraft.
3. Đặt mã A, B, C và tên ngắn cho từng hướng. Viết ba prompt UTF-8 riêng, mỗi prompt nêu hai hoặc ba thay đổi có thể thấy trên ảnh và các chi tiết phải giữ. Ví dụ với một bộ ảnh cưới ngoài trời, có thể chọn các hướng dưới đây nếu phù hợp với ảnh mốc.

| Mã | Hướng | Khác biệt nhìn thấy |
| --- | --- | --- |
| A | Sáng trong | Midtones sáng, vùng trắng dịu, tông da trung tính. |
| B | Ấm kiểu phim | Vùng sáng ấm nhẹ, nền xanh olive dịu, vùng đen mềm. |
| C | Điện ảnh trầm | Nền tối hơn và hơi lạnh, mặt vẫn sáng, tương phản tập trung quanh chủ thể. |

## Xuất ba ảnh bằng Rust

- Dùng thư mục đầu ra người dùng chọn hoặc tạo một thư mục riêng cho lượt này. Lưu prompt theo mã và chạy [lệnh Rust `reference`](../lightcraft-raw-enhance/references/openai.md#tạo-ảnh-tham-chiếu) ba lần. Giữ chung ảnh đầu vào, model, kích thước và chất lượng. Dùng cùng một tỉ lệ phù hợp ảnh mốc để dễ so sánh.
- Ghi PNG thành `A.png`, `B.png` và `C.png`. Nếu một lượt lỗi, giữ các ảnh đã thành công và tiếp tục với đúng mã còn thiếu khi có thể. Khi chỉ giao được một phần, nêu mã còn thiếu và nguyên nhân.
- Mở cả ba ảnh để đối chiếu chủ thể, bố cục và độ khác biệt của phong cách. Lưu cạnh ảnh một tệp `choices.md` ghi đường dẫn ảnh mốc hoặc RAW, ID LightCraft nếu có, tên và mô tả ngắn của từng mã, cùng tên PNG tương ứng.

## Cho người dùng chọn

Hiển thị lần lượt A, B và C bằng ảnh Markdown với đường dẫn tuyệt đối. Kèm mỗi ảnh một câu nêu khác biệt cụ thể và mời người dùng trả lời bằng mã hoặc tên. Kết thúc lượt sau khi gửi đủ ảnh có sẵn và chờ lựa chọn.

Nếu brief chỉ yêu cầu tham chiếu, xác nhận lựa chọn và trả lại đúng PNG. Nếu brief yêu cầu áp phong cách lên RAW, đọc lại `choices.md`, xác nhận ảnh đích rồi áp riêng hướng đã chọn qua [RAW Enhance](../lightcraft-raw-enhance/SKILL.md). Dùng ảnh AI làm mốc cho màu và ánh sáng, giữ chi tiết thật từ RAW. Render trước và sau ở cùng crop để kiểm tra.
