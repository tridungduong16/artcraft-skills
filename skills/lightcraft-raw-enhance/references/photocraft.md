# Retouch một ảnh trong PhotoCraft

1. **Xuất TIFF từ bản Develop đã kiểm tra.** Dùng CLI Rust của ArtCraft để chọn riêng ảnh đích rồi gọi `app.export` với đường dẫn mới. Ví dụ tham số `{"id":42,"path":"/path/to/output/developed.tif","format":"tiff","bitDepth":16,"colorSpace":"srgb"}`. Giữ kích thước đầy đủ sau crop bằng cách bỏ qua các tùy chọn resize. Chọn không gian màu theo brief. Có thể dùng sRGB khi JPEG sRGB là đích bàn giao. Kiểm tra kích thước, `BitsPerSample` và ICC profile trên tệp đã xuất.
2. **Mở TIFF và kiểm tra tài liệu.** Nếu có PhotoCraft MCP, dùng `doc_open` rồi đợi kết quả. Xác nhận tài liệu và depth qua `doc_inspect`, dùng `doc_select` nếu cần chọn lại tài liệu. Nếu dùng CLI, chạy `photocraft-cli info <TIFF>` để đọc kích thước, mode, depth và layer. Trên macOS, bản cài đặt có thể kèm CLI tại `/Applications/PhotoCraft.app/Contents/MacOS/photocraft-cli`. Nếu dùng MCP headless, thư mục chứa TIFF và đầu ra cần nằm trong các root đọc và ghi đã cấu hình. Nếu TIFF mở sai độ sâu hoặc lệch màu, kiểm tra tùy chọn export, profile và cảnh báo import trước khi retouch.
3. **Retouch đúng vùng trên layer riêng.** Tra `command_list` hoặc `photocraft-cli commands --filter <từ khóa> --json` để xác nhận lệnh, tham số và công cụ của bản đang chạy. Giữ TIFF làm nền, dùng layer riêng hoặc bản sao lớp nền cho clone và healing. Có thể dùng adjustment layer và mask cho dodge & burn. Với ví dụ ảnh cưới có người phía sau, chỉ retouch vùng người đó nếu brief yêu cầu, rồi xem 100% để kiểm tra đường viền, hoa văn nền, bóng và phần giao với tóc hoặc trang phục. Với da, giữ kết cấu thật và nét mặt. Nếu thao tác cần giao diện hoặc công cụ hiện tại thiếu khả năng cần thiết, báo đúng phần còn thiếu và giao các đầu ra đã hoàn thành.
4. **Lưu PSD, rồi xuất JPEG.** Dùng `doc_export` với một đường dẫn `.psd` mới để lưu bản có layer và mask. Với CLI, lưu kết quả chỉnh qua `photocraft-cli run <TIFF> ... --out <PSD>`. Mở lại PSD hoặc dùng `photocraft-cli info <PSD>` để kiểm tra depth, kích thước, layer và mask. Nếu PSD dùng profile khác sRGB, dùng Convert to Profile trên bản dùng để xuất JPEG và giữ PSD theo profile làm việc. Xuất JPEG sang đường dẫn mới ở độ phân giải yêu cầu. CLI hỗ trợ `photocraft-cli run <PSD> --out <JPEG> --quality 95` khi PSD đã ở sRGB.

Trên macOS có thể kiểm tra các tệp đã ghi bằng lệnh sau. Đối chiếu màu và vùng retouch trên ảnh render bên cạnh việc đọc metadata.

```bash
exiftool -FileType -ImageWidth -ImageHeight -BitsPerSample -BitDepth -ProfileDescription \
  "/path/to/developed.tif" "/path/to/retouched.psd" "/path/to/final.jpg"
```

[LightCraft MCP](https://github.com/storytold/lightcraft/blob/main/docs/mcp.md) · [PhotoCraft Control Protocol](https://github.com/storytold/photocraft/blob/main/docs/control-protocol.md)
