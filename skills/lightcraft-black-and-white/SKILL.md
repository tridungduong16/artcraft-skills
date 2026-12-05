---
name: lightcraft-black-and-white
description: Convert photos to black and white in LightCraft using the B&W Mixer, tone curves, and masks. Use to separate the subject from the background in grayscale, preserve highlight and shadow detail, or create a deliberate monochrome treatment.
---

# Black-and-White Editing in LightCraft

Read the color image first to see where color or brightness separates elements in the frame. Identify the focal point, the highlights that need to retain detail, and the deep shadows that define form. Adjust their tones so those distinctions remain visible in grayscale.

## Separate Grayscale Tones

1. Save a color preview. Select only the target photo, then enable black and white with `develop.treatment` and `bw: true`. Check the initial conversion at a normal viewing size. If a channel has little effect, inspect the Color Mixer and any masks that already reduce saturation. When the brief calls for both a color and a black-and-white version, create a virtual copy with `photo.virtualCopy` and select its new ID. [ArtCraft Rust CLI guide](../../backends/lightcraft.md)
2. Find areas that have merged into the same shade of gray. Inspect the `bwMix` section with `develop.controls`. Use `develop.set` with channels such as `bw.orange`, `bw.green`, or `bw.blue`, changing one channel at a time to see which elements respond. If skin and background share a color range, use local masks to control them independently. For another starting point, use `develop.autoBwMix` and compare its automatic mix with the baseline.
3. Adjust contrast once the tones are separated. Use the Light controls or `develop.curve` with `channel: "master"` to retain midtone transitions in faces and textured materials. Use masks to brighten or darken the areas that guide the eye. Check highlight texture on white dresses, clouds, and strongly lit skin before raising Whites. Preserve detail in important shadows.
4. Add grain when the brief calls for a film look. Check the result at the delivery size and at 100%, especially in the sky, across grayscale transitions on the skin, and along edges with strong color contrast in the original.

In a portrait beside a row of trees, skin and foliage may become equally bright after conversion. Try lowering the channel that affects the foliage, often Green or Yellow, then check the skin, hair, and clothing. If the adjustment also affects an area you need to preserve, narrow its scope with a mask and use less local contrast.

For an advice-only request, identify the two areas to separate and the channel or mask to try. After editing, compare the final result with the initial black-and-white conversion at the same crop. Check edges, lost detail, and tonal transitions before exporting.
