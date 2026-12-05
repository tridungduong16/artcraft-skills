---
name: lightcraft-raw-enhance
description: Edit individual RAW photos, including Sony ARW files and wedding photos, in LightCraft through the ArtCraft Rust CLI. Use for tonal and color adjustments, retouching, black-and-white conversion, OpenAI references, or a 16-bit TIFF handoff to PhotoCraft.
---

# RAW Enhancement in LightCraft

Work on one confirmed RAW photo by default. If the user asks only for feedback or settings, use the preview to make recommendations. If they ask only for a reference image, follow the reference workflow and deliver that image. If they ask for three styles to choose from, use Reference Chooser before editing the RAW file. [Reference Chooser](../lightcraft-reference-chooser/SKILL.md)

## Workflow

1. **Capture the baseline.** Confirm the RAW file by name, path, and ID. Inspect Develop, including the crop and masks, then export an sRGB preview with a long edge of about 1,600–1,800 px. Look at the direction of the light, color casts, highlight and shadow detail, and which areas draw the eye. [ArtCraft Rust CLI guide](../../backends/lightcraft.md)
2. **Choose a technique for the image.** For direct edits, adjust White Balance, Exposure, Highlights, or Shadows according to the issues you see across the image. Use an appropriate lens profile if the brief calls for optical corrections. Follow the relevant skill below and apply it to the active photo through the Rust CLI.

   | Goal | Skill |
   | --- | --- |
   | Emphasize the subject, add depth, or tone down a bright background | [Shape Light for Depth](../lightcraft-sculpt-light/SKILL.md) |
   | Balance the palette, correct a cast, or mute background colors | [Color Harmony](../lightcraft-color-harmony/SKILL.md) |
   | Retouch skin locally while preserving texture and identity | [Portrait Finishing](../lightcraft-portrait-finish/SKILL.md) |
   | Create a black-and-white version with distinct tonal layers | [Black-and-White Editing](../lightcraft-black-and-white/SKILL.md) |

3. **Use OpenAI when the brief calls for it.** Use the Rust commands and `.env` configuration to analyze the preview or explore a look with a reference image. Review the resulting image or suggestions, then choose changes you can reproduce on the RAW file. Preserve identity, body shape, composition, and original details according to the brief. [OpenAI analysis and reference guide](references/openai.md)
4. **Compare before and after.** Render both with the same crop, profile, and dimensions. Review skin, white dresses, shadows, and mask edges. View small retouched areas at 100%. For a request to iterate N times, use the best version as the next round's baseline. For N separate versions, start each from the same original Develop settings.
5. **Deliver the files.** For tonal and color edits, prefer an sRGB JPEG at the resolution appropriate for the crop, or use the format the user requests. When retouching requires layers, send a 16-bit TIFF to PhotoCraft and save a PSD and the appropriate delivery file. Write to new output paths. Verify that exported files open and have the expected dimensions and color profile. Describe the main changes and attach the reference image if you made one. [PhotoCraft handoff](references/photocraft.md)
