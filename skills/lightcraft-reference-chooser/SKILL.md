---
name: lightcraft-reference-chooser
description: Create three references labeled A, B, and C from one baseline image using the ArtCraft Rust CLI. Use when the user wants to compare three editing styles and choose a direction before editing a RAW file.
---

# Compare Three Editing Styles

## Choose Three Directions from One Baseline

1. Confirm the target image by ID and path, or use the image the user supplied. For a LightCraft photo, export one sRGB JPEG from the current Develop settings. Use that exact file for all three references and keep the Develop settings at this stage. [ArtCraft Rust CLI guide](../../backends/lightcraft.md)
2. Review the light, original palette, subject, and brief. Choose three directions that look distinct at the same viewing size. Differentiate them through color, the distribution of light and shadow, or contrast. Preserve the face, pose, clothing, setting, and composition across all three. Focus on changes you can reproduce with Develop, the Color Mixer, and masks in LightCraft.
3. Label the directions A, B, and C and give each a short name. Write three separate UTF-8 prompts. In each, describe two or three visible changes and the details to preserve. For an outdoor wedding session, consider these directions if they suit the baseline.

   | Label | Style | Visible differences |
   | --- | --- | --- |
   | A | Bright and Airy | Brighter midtones, soft whites, and neutral skin tones. |
   | B | Warm Film Look | Slightly warm highlights, muted olive foliage, and soft blacks. |
   | C | Moody Cinematic | A darker, slightly cooler background, with a well-lit face and contrast concentrated around the subject. |

## Export the Three References with Rust

- Use the output directory the user chose or create a dedicated directory for the run. Save each prompt under its label and run `reference` three times. Use the same input file, model, size, and quality for all three. Choose one aspect ratio that suits the baseline so the results are easy to compare. [Rust reference command](../lightcraft-raw-enhance/references/openai.md#generate-a-reference-image)
- Save the PNGs as `A.png`, `B.png`, and `C.png`. If one run fails, keep the successful outputs and retry the missing label when possible. If you can deliver only some of the images, identify the missing label and explain why.
- Open all three results and check that the subject and composition are consistent and the styles look distinct. Save a `choices.md` alongside the images with the path to the baseline or RAW file, the LightCraft ID if available, and each label's style name, short description, and PNG filename.

## Present the Options

Show A, B, and C in order using Markdown images with absolute paths. Add one sentence per image describing a concrete difference, and invite the user to respond with the label or style name. End the turn after sending the available options and wait for the selection.

If the user asked only for references, confirm the choice and return its PNG. If they asked to apply a style to the RAW file, read `choices.md`, confirm the target photo, and apply the selected style. Use the AI reference to guide color and lighting while preserving the original RAW detail. Render before and after at the same crop for comparison. [RAW Enhancement](../lightcraft-raw-enhance/SKILL.md)
