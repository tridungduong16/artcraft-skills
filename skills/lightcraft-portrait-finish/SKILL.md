---
name: lightcraft-portrait-finish
description: Finish portraits and wedding photos in LightCraft with spot healing and local skin-tone adjustments. Use for temporary blemishes, uneven color, or oily highlights while preserving the subject's identity and skin texture.
---

# Natural Portrait Finishing in LightCraft

Start with the person's appearance and the retouching scope in the brief. View the full image to spot uneven skin tones, then inspect the area at 100%. Preserve identifying features, moles, freckles, expression lines, the hairline, body shape, and natural differences in skin tone according to the brief.

## Choose the Tool for the Problem

| What you see | How to adjust it |
| --- | --- |
| A temporary blemish or speck of dust | Use Heal with a stroke just large enough to cover the spot. If the automatic source picks up another detail, sample nearby skin with similar light and texture. |
| A green, red, or purple patch on the cheek or neck | Use a soft brush. Adjust Tint or Saturation slightly and check the transition, especially between the face and neck. |
| Under-eye circles, oily shine, or a small reflection | Use a separate mask. Lift Shadows slightly where dark areas lack detail or lower Highlights in shiny spots. Preserve the shadows that define the area under the eyes, the cheeks, and the chin. |
| Lighting makes skin texture look harsh | Inspect at 100% and lower Texture locally as needed. Check that pores remain visible and that eyes, lips, and hair stay sharp after rendering. |

## Retouch and Review

1. Select only the target photo and save a baseline. Open `view.detail` and `view.zoom100` to inspect the small areas. For an advice-only request, describe the areas and suggest adjustments. [ArtCraft Rust CLI guide](../../backends/lightcraft.md)
2. Use `spot.add` with `mode: "heal"` and normalized `points`. The `size` is a fraction of the long edge. If you set `source`, pass the offset `[dx, dy]` from the target point. Review each spot in the preview and use `spot.update` to refine the source as needed. If YuNet is available, `spot.findBlemishes` with `add: false` can suggest candidates. Review them manually and heal the selected spots individually.
3. For a patch of uneven tone, create a brush with `mask.add` and use its ID with `mask.brushStroke` and `mask.adjust`. Give color and brightness corrections separate masks so you can adjust each independently. Compare skin tones with the baseline at the same magnification and lighting.
4. Compare before and after at full frame and at 100%. Look for repeated skin texture, visible healing edges, mask halos, or abrupt color transitions around the jaw and hairline. If the user needs separate retouching layers, follow the PhotoCraft handoff in the RAW Enhancement skill. [RAW Enhancement](../lightcraft-raw-enhance/SKILL.md)
