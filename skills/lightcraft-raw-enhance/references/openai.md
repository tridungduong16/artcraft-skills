# Ảnh tham chiếu và phân tích qua OpenAI

Thêm `OPENAI_API_KEY` vào `.env` ở thư mục gốc ArtCraft Skills. Hai lệnh dưới đây đọc tệp này từ thư mục chạy. Dùng `--env-file` để chọn tệp khác. Chỉ gọi khi brief yêu cầu dùng OpenAI cho ảnh đó. Cả hai nhận preview JPEG hoặc PNG. Dùng preview đã xuất từ LightCraft để giữ trạng thái Develop hiện tại.

## Phân tích ảnh

```bash
cargo run --quiet -- suggest "/absolute/path/current-preview.jpg" \
  --baseline "/absolute/path/before.jpg" \
  --brief "Chân dung cưới có chiều sâu, da tự nhiên và vùng sáng dịu"
```

Có thể thêm `--context` trỏ tới tệp UTF-8 chứa ID control, giới hạn, giá trị hiện tại và nhận xét từ vòng trước. Lệnh in JSON với hướng thẩm mỹ, các chỉnh sửa toàn ảnh, đề xuất mask và tiêu chí kiểm tra. `target` là giá trị Develop tuyệt đối khi context xác nhận control và thang đo, còn `null` cần được đối chiếu từ preview. Mặc định dùng `gpt-5.4-mini`, gửi Responses API với `store: false`. Nếu cần model phù hợp khác, truyền `--model`.

## Tạo ảnh tham chiếu

```bash
cargo run --quiet -- reference "/absolute/path/baseline.jpg" \
  --prompt-file "/absolute/path/prompt.txt" \
  --size 1536x1024 --quality high --out "/absolute/path/reference.png"
```

Ghi trong prompt hai hoặc ba thay đổi cụ thể về hướng sáng, tương phản hay bảng màu. Nêu các chi tiết cần giữ như khuôn mặt, tay, trang phục và bối cảnh. Mặc định dùng `gpt-image-2` và kích thước `auto` nếu bỏ `--size`. Lệnh ghi PNG vào đường dẫn mới. Xem PNG bên cạnh ảnh mốc để chọn điều chỉnh có thể tái tạo trong Develop.
