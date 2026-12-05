# ArtCraft Skills

A Rust starter repository for organizing photo-editing skills. Its layout draws on [photo-editing-craft](https://github.com/aipiratesMunich/photo-editing-craft).

Skills guide editing decisions. Recipes describe repeatable steps that an editing backend can run and define how to check the resulting image.

## Before and After Examples

Every example starts from the same AI-generated outdoor portrait. The edited versions were exported from LightCraft.

### [RAW Enhancement](skills/lightcraft-raw-enhance/SKILL.md)

Correct the white balance, brighten the face, and lower highlights to preserve detail in the shirt.

| Before | After |
| --- | --- |
| ![Original portrait with a slightly dark face and a yellow-green cast](docs/examples/before.jpg) | ![Portrait with a brighter face and corrected white balance](docs/examples/raw-enhance-after.jpg) |

### [Shape Light for Depth](skills/lightcraft-sculpt-light/SKILL.md)

Use masks to brighten the face and tone down the reflections in the background so attention stays on the subject.

| Before | After |
| --- | --- |
| ![Face in shade with bright reflections on the water](docs/examples/before.jpg) | ![Brighter face and muted reflections after local adjustments](docs/examples/sculpt-light-after.jpg) |

### [Color Harmony](skills/lightcraft-color-harmony/SKILL.md)

Reduce the yellow-green cast on the skin and shirt, then use the Color Mixer to mute the foliage.

| Before | After |
| --- | --- |
| ![Portrait with a yellow-green cast from light reflected by foliage](docs/examples/before.jpg) | ![More neutral skin and shirt tones with less saturated foliage](docs/examples/color-harmony-after.jpg) |

### [Portrait Finishing](skills/lightcraft-portrait-finish/SKILL.md)

Compare the same close-up before and after using Heal to remove small blemishes while preserving skin texture.

| Before | After |
| --- | --- |
| ![Close-up of the cheek with small blemishes](docs/examples/portrait-finish-before.jpg) | ![Close-up of the cheek after healing, with skin texture still visible](docs/examples/portrait-finish-after.jpg) |

### [Black-and-White Editing](skills/lightcraft-black-and-white/SKILL.md)

Use the B&W Mixer to separate skin tones from foliage in grayscale and preserve detail in the shirt.

| Before | After |
| --- | --- |
| ![Color portrait with a light shirt and green foliage](docs/examples/before.jpg) | ![Black-and-white portrait with the face and shirt standing out against darker foliage](docs/examples/black-and-white-after.jpg) |

### [Compare Three Editing Styles](skills/lightcraft-reference-chooser/SKILL.md)

Three LightCraft renders show how to compare color and lighting before choosing a style.

| Before | After · A. Bright and Airy |
| --- | --- |
| ![Original portrait used for all three styles](docs/examples/before.jpg) | ![Option A with bright midtones and neutral skin tones](docs/examples/reference-a.jpg) |

| After · B. Warm Film Look | After · C. Moody Cinematic |
| --- | --- |
| ![Option B with warm tones, olive foliage, and soft shadows](docs/examples/reference-b.jpg) | ![Option C with a darker, cooler background and light focused on the face](docs/examples/reference-c.jpg) |

## Quick Start

You need Rust 1.85 or later and Cargo. Install `lightcraft-cli` or set `LIGHTCRAFT_CLI` to the executable path. Launch LightCraft with `--control 7980` to edit photos in the open library.

```sh
cargo build
cargo run -- --help
cargo run -- --version
cargo run --quiet -- lightcraft run --connect ui.inspect '{}'
```

Start with [RAW Enhancement](skills/lightcraft-raw-enhance/SKILL.md) to choose among the four specialized editing workflows. The [LightCraft CLI guide](backends/lightcraft.md) covers selecting, inspecting, and editing photos from the command line.

To use `suggest` or `reference`, set `OPENAI_API_KEY` in a `.env` file in your working directory. See the [OpenAI examples](skills/lightcraft-raw-enhance/references/openai.md) for both commands. Use [Reference Chooser](skills/lightcraft-reference-chooser/SKILL.md) to generate three styles from the same baseline image and review them before editing the RAW file.

## Repository Layout

```text
artcraft-skills/
├── Cargo.toml
├── src/
│   └── main.rs       # Rust CLI entry point
├── skills/           # Agent skills, one directory per skill
├── craft/            # Shared photo-editing guidance
├── recipes/          # Repeatable editing steps
├── backends/         # Editor integration guides
├── docs/examples/    # Before and after images for the README
└── tests/
    └── fixtures/     # Sample images for checking results
```

Each skill starts at `skills/<skill-name>/SKILL.md`. Keep integration-specific instructions in `backends/` so skills can share them.
