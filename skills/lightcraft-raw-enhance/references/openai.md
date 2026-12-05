# Image Analysis and References with OpenAI

Add `OPENAI_API_KEY` to `.env` in the ArtCraft Skills repository root. Both commands read this file from the working directory. Use `--env-file` to select a different file. Run these commands only when the brief calls for using OpenAI on the image. Both accept JPEG or PNG previews. Export the preview from LightCraft so it reflects the current Develop settings.

## Analyze an Image

```bash
cargo run --quiet -- suggest "/absolute/path/current-preview.jpg" \
  --baseline "/absolute/path/before.jpg" \
  --brief "A wedding portrait with depth, natural skin tones, and soft highlights"
```

Optionally, use `--context` to pass a UTF-8 file with control IDs, ranges, current values, and notes from the previous pass. The command prints JSON with the visual direction, global adjustments, suggested masks, and review criteria. The `target` is an absolute Develop value when the context confirms the control and its scale. When the value is `null`, use the preview to determine an appropriate adjustment. The default model is `gpt-5.4-mini`. The command calls the Responses API with `store: false`. Use `--model` to select a different model when needed.

## Generate a Reference Image

```bash
cargo run --quiet -- reference "/absolute/path/baseline.jpg" \
  --prompt-file "/absolute/path/prompt.txt" \
  --size 1536x1024 --quality high --out "/absolute/path/reference.png"
```

Describe two or three specific changes to the direction of light, contrast, or palette. Specify details to preserve such as the face, hands, clothing, and setting. The default model is `gpt-image-2`, and the size defaults to `auto` when you omit `--size`. The command writes a PNG to a new path. Compare it with the baseline to choose adjustments you can reproduce in Develop.
