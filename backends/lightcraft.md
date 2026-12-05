# Chạy LightCraft qua CLI Rust

Chạy tại thư mục gốc ArtCraft Skills. ArtCraft chuyển đối số cho `lightcraft-cli` và giữ mã thoát của lệnh. CLI LightCraft được tìm trong `PATH` hoặc `~/.local/bin`. Dùng biến `LIGHTCRAFT_CLI` khi bản cài ở đường dẫn khác.

Mở LightCraft với cổng điều khiển `--control 7980` để làm việc trong thư viện đang mở. Xác nhận đúng thư viện và ảnh trước khi chỉnh. Nếu bản đang mở không có cổng điều khiển, kiểm tra cách nó được khởi chạy trước khi mở thêm phiên. Khi chạy một thư viện thử riêng, có thể dùng `--memory --no-demo` với thư mục cấu hình riêng hoặc trống.

```bash
cargo run --quiet -- lightcraft run --connect ui.inspect '{}'
cargo run --quiet -- lightcraft run --connect catalog.query '{"limit":20}'
cargo run --quiet -- lightcraft run --connect engine.commands '{"filter":"mask."}'
cargo run --quiet -- lightcraft run --connect develop.controls '{"section":"light"}'
```

Mỗi lệnh trả một dòng JSON có `ok` và `result` hoặc `error`. Dùng ID thật từ `catalog.query` hoặc kết quả `library.import` với `mode: "add"`. Các lệnh chỉnh trên ảnh active nên bắt đầu bằng `library.select` chỉ với ảnh đích. Đọc `develop.get` và `history.list` trước khi thử chỉnh.

```bash
cargo run --quiet -- lightcraft run --connect library.select '{"ids":[42],"mode":"replace"}'
cargo run --quiet -- lightcraft run --connect develop.get '{"id":42}'
cargo run --quiet -- lightcraft run --connect app.export \
  '{"path":"/absolute/path/before.jpg","format":"jpeg","colorSpace":"srgb","longEdge":1600,"metadata":"none","background":false}'
```

Xuất preview sang đường dẫn mới mỗi lần và giữ cùng kích thước, crop, không gian màu khi so sánh. Với ảnh đang chọn, `app.export` dùng ảnh active khi xuất một file. Tra tham số theo phiên bản trước khi dùng lệnh mới. Với một nhóm lệnh đã biết, `lightcraft run --connect --script <file>` nhận JSON Lines dạng `{"command":"<id>","params":{}}` và dừng khi gặp lỗi theo mặc định.

Tọa độ mask và điểm heal chuẩn hóa từ `0` đến `1`, gốc ở góc trên trái. Với crop chữ nhật, góc xoay 0, tắt lật ảnh và phối cảnh mặc định, đổi điểm đo trên preview `(u, v)` thành `(x0 + u × (x1 − x0), y0 + v × (y1 − y0))`, dùng khung từ `develop.get` tại `crop.geometry.rect`. Với hình học khác, xác minh vị trí bằng một điểm hoặc mask thử trên preview. Khi cần xem ở mức pixel thật, dùng `view.detail` rồi `view.zoom100` trong phiên UI.

Dùng `history.restore` với cursor mốc trên đúng ảnh để quay lại một lượt thử. Nếu chưa có bước History, Undo đúng lượt thử. Nếu cần giữ các bước History phía sau cursor, dùng bản sao ảo để thử. Dùng đường dẫn đầu ra mới khi giao, kể cả với preview và TIFF trung gian.
