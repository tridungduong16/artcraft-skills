---
name: lightcraft-color-harmony
description: Harmonize colors in LightCraft with White Balance, the Color Mixer, and color-range masks. Use to correct a color cast, mute an overpowering background, remove reflected color from skin, or refine a palette.
---

# Color Harmony in LightCraft

View the photo at a normal size and use the image and brief to identify the dominant color, an accent color, and areas that need accurate color, such as skin, a white dress, or a product. Adjust the palette so the accent supports the focal point and the background retains enough tonal variation to show the setting.

## Assess the Color Before Editing

| What you see | How to adjust it |
| --- | --- |
| Skin, background, and neutral objects share a color cast | Check a neutral area with visible detail under the main light. Adjust Temperature and Tint globally, then compare the skin and white objects. Avoid sampling blown highlights or white objects with reflected color. |
| Two areas receive different light | Set White Balance for the subject or the main light source. Adjust Temperature or Tint locally in the remaining area and preserve any intended warm-to-cool difference between the light sources. |
| Foliage, a sign, or clothing draws too much attention | Reduce Saturation or Luminance for the competing color range. Limit the adjustment with a mask if skin, flowers, or clothing share that range. |
| White balance is correct, but the colors feel disconnected | Choose a dominant color and an accent already in the image. Shift Hue slightly in the distracting range, then check tonal transitions and the appearance of the materials. Use Color Grading when tinting highlights or shadows serves the brief. |

For a garden wedding photo, check skin tones and the white dress after balancing the main light. If vivid leaves compete with the face, reduce foliage saturation. If foliage casts green light onto the skin, correct it with a separate mask and compare the face with the neck.

## Apply the Adjustments

1. Select the target photo, inspect Develop, and save a baseline preview. For an advice-only request, use the preview to identify which colors to preserve, which range to adjust, and why. [ArtCraft Rust CLI guide](../../backends/lightcraft.md)
2. Look up `color`, `mixer`, or `grading` in `develop.controls` before using `develop.set`. For example, `mixer.green.sat` controls Saturation in the green range. Change one property first to see what it affects, then decide whether to adjust Hue or Luminance.
3. To isolate a color, use `mask.add` with `kind: "colorRange"`, then use the returned ID with `mask.sampleColor` to sample a representative point. Check other elements in the same range. Refine the mask with a brush or a subtract or intersect component, then use `mask.adjust` to change `temp`, `tint`, `hue`, or `saturation`. For a cast caused by light falling on a particular area, a soft brush or gradient often follows the affected area better.
4. Compare before and after previews at the same crop. Check skin tones across the face, neck, and hands, detail in whites, transitions in foliage, and highly saturated areas. Narrow the mask or reduce the adjustment if it produces harsh color edges or uneven skin tones.
