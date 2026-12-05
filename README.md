# ArtCraft Skills

Bộ khung Rust để tổ chức các skill chỉnh sửa ảnh. Cấu trúc lấy ý tưởng từ [photo-editing-craft](https://github.com/aipiratesMunich/photo-editing-craft).

Ý tưởng của repo mẫu là tách hướng dẫn chỉnh ảnh khỏi công cụ thực thi. Recipe mô tả các bước chỉnh sửa có thể lặp lại. Khi có backend, quy trình có thể chạy các bước đó rồi kiểm tra ảnh đầu ra theo tiêu chí của recipe.

## Ví dụ trước và sau khi chỉnh

Các ví dụ dùng chung một ảnh PNG chân dung cưới tạo bằng AI. Các bản chỉnh được xuất từ LightCraft.

### [Chỉnh đẹp ảnh RAW](skills/lightcraft-raw-enhance/SKILL.md)

Cân bằng trắng, nâng sáng gương mặt và dịu vùng sáng để giữ chi tiết trên váy.

| Trước | Sau |
| --- | --- |
| ![Chân dung cưới ban đầu với mặt hơi tối và ám vàng xanh](docs/examples/before.jpg) | ![Chân dung sau khi cân sáng và cân bằng trắng](docs/examples/raw-enhance-after.jpg) |

### [Tạo chiều sâu bằng ánh sáng](skills/lightcraft-sculpt-light/SKILL.md)

Dùng mask nâng sáng gương mặt và hạ vùng phản chiếu phía sau để dẫn mắt về chủ thể.

| Trước | Sau |
| --- | --- |
| ![Gương mặt trong bóng râm và vùng phản chiếu sáng ở hậu cảnh](docs/examples/before.jpg) | ![Gương mặt sáng hơn và vùng phản chiếu dịu hơn sau khi chỉnh bằng mask](docs/examples/sculpt-light-after.jpg) |

### [Chỉnh hòa sắc](skills/lightcraft-color-harmony/SKILL.md)

Giảm ám vàng xanh trên da và váy, rồi dùng Color Mixer làm dịu màu lá.

| Trước | Sau |
| --- | --- |
| ![Chân dung với tông vàng xanh từ ánh sáng phản chiếu của tán lá](docs/examples/before.jpg) | ![Sắc da và váy trung tính hơn, màu lá dịu hơn](docs/examples/color-harmony-after.jpg) |

### [Hoàn thiện chân dung](skills/lightcraft-portrait-finish/SKILL.md)

Cận cảnh cùng một vùng da trước và sau khi dùng Heal để xử lý đốm nhỏ và giữ kết cấu da.

| Trước | Sau |
| --- | --- |
| ![Cận cảnh má với các đốm nhỏ trước khi dùng Heal](docs/examples/portrait-finish-before.jpg) | ![Cận cảnh má sau khi xử lý đốm, vẫn thấy kết cấu da](docs/examples/portrait-finish-after.jpg) |

### [Chỉnh ảnh đen trắng](skills/lightcraft-black-and-white/SKILL.md)

Dùng B&W Mixer để tách sắc độ da và tán lá, giữ chi tiết trên váy.

| Trước | Sau |
| --- | --- |
| ![Ảnh màu với da, váy trắng và tán lá xanh](docs/examples/before.jpg) | ![Ảnh đen trắng với gương mặt và váy nổi trên nền lá tối hơn](docs/examples/black-and-white-after.jpg) |

### [So sánh ba phong cách chỉnh ảnh](skills/lightcraft-reference-chooser/SKILL.md)

Ba bản dựng trong LightCraft minh họa cách so sánh màu và ánh sáng trước khi chọn phong cách.

| Trước | Sau · A. Sáng trong |
| --- | --- |
| ![Ảnh mốc chung để so sánh ba phong cách](docs/examples/before.jpg) | ![Phương án A với vùng trung gian sáng và sắc da trung tính](docs/examples/reference-a.jpg) |

| Sau · B. Ấm kiểu phim | Sau · C. Điện ảnh trầm |
| --- | --- |
| ![Phương án B với sắc ấm, nền xanh olive và vùng tối mềm](docs/examples/reference-b.jpg) | ![Phương án C với nền tối lạnh hơn và ánh sáng tập trung vào gương mặt](docs/examples/reference-c.jpg) |

## Chạy thử

Cần Rust 1.85 trở lên và Cargo. Cài `lightcraft-cli` hoặc đặt `LIGHTCRAFT_CLI` thành đường dẫn executable. Mở LightCraft với `--control 7980` để chỉnh trong thư viện hiện tại.

```sh
cargo build
cargo run -- --help
cargo run -- --version
cargo run --quiet -- lightcraft run --connect ui.inspect '{}'
```

Bắt đầu từ [raw-enhance](skills/lightcraft-raw-enhance/SKILL.md), điểm vào cho bốn hướng chỉnh ảnh. Xem [cách chạy LightCraft](backends/lightcraft.md) để chọn, xem và chỉnh ảnh qua CLI.

Để dùng `suggest` hoặc `reference`, đặt `OPENAI_API_KEY` trong `.env` tại thư mục chạy. Xem [ví dụ OpenAI](skills/lightcraft-raw-enhance/references/openai.md). Dùng [Reference Chooser](skills/lightcraft-reference-chooser/SKILL.md) để tạo ba hướng từ cùng một ảnh mốc và duyệt trước khi chỉnh RAW.

## Cấu trúc repo

```text
artcraft-skills/
├── Cargo.toml
├── src/
│   └── main.rs       # Điểm vào của CLI Rust
├── skills/           # Skill dành cho agent, mỗi skill một thư mục
├── craft/            # Hướng dẫn chỉnh ảnh dùng chung
├── recipes/          # Các bước chỉnh sửa có thể chạy lại
├── backends/         # Tài liệu tích hợp với công cụ chỉnh ảnh
├── docs/examples/    # Ảnh minh họa trước và sau trong README
└── tests/
    └── fixtures/     # Ảnh mẫu để kiểm tra kết quả
```

Mỗi skill có điểm vào `skills/<ten-skill>/SKILL.md`. Đặt hướng dẫn riêng của từng tích hợp trong `backends/` để các skill dùng chung.
