---
name: lightcraft-sculpt-light
description: Shape light and shadow locally in LightCraft to add depth and guide attention. Use for portraits, wedding photos, backlit scenes, or flat light when the subject needs separation, facial contours need definition, or bright areas distract.
---

# Shape Light for Depth in LightCraft

At fit-to-screen size, the area the user wants to emphasize should draw the eye first. Preserve the direction of the light, tonal transitions that describe form, and details such as rim-lit hair, lace, white fabric, and natural reflections. For requests limited to feedback or settings, use the current preview to identify the area, mask shape, and suggested values.

## Assess the Image and Choose an Adjustment

1. Confirm the target photo by name, path, or ID in LightCraft. Read `develop.get` and export a baseline preview. Start with the full frame to see where attention goes, then inspect important areas at a larger size to distinguish skin folds, fabric texture, and lost detail. [ArtCraft Rust CLI guide](../../backends/lightcraft.md)
2. Identify where the viewer should look first, what competes for attention, and which shadows or edges of light define form. In a group photo, compare the brightness of faces before emphasizing one person. If overall exposure is appropriate, start with a local mask. If the entire frame is underexposed or overexposed, make a small global correction and render again before choosing local adjustments.
3. Choose a local adjustment based on what you see.

   | What you see | How to adjust it | What to check |
   | --- | --- | --- |
   | A face is too dark in a backlit photo | Use a soft brush or radial mask fitted to the face and neck. Raise Exposure or Shadows according to how much detail is missing. | Keep the brightness transition continuous between the face and neck. Preserve the shadow under the chin, skin folds, and the light along the hair. |
   | Bright water, sky, or background pulls attention away from the subject | Use a linear mask for bright areas extending in from the edge, or a radial mask or brush for a localized area. Lower Highlights if the brightest points are the issue. Lower local Exposure if the entire area is too bright. | Keep the light source and reflections at a natural brightness. Use a soft edge or subtract the overlapping part of the subject if the mask spills onto hair, skin, or clothing. |
   | Lighting is flat even though the subject is bright enough | Slightly increase the existing difference between the lit and shaded sides with two small masks, or darken the background directly behind the subject. | Preserve natural transitions across the cheek and jaw. Reduce the strength or reshape the mask if light and dark patches look disconnected at a small viewing size. |

In a portrait of a bride beside a lake, if the water draws the eye first, tone down the reflections before deciding whether the face and neck need more light. Check backlit hair, dress lace, and tonal transitions on the skin after each change.

## Apply the Adjustments with the ArtCraft Rust CLI

1. Select only the target photo with `library.select` and `mode: "replace"`. The `mask.*` commands act on the active photo. Recheck the ID if you switch photos. Read `history.list` to record the baseline cursor before trying changes. For a global correction, look up the control with `develop.controls` and use `develop.set`.
2. Check command parameters with `engine.commands`. Call `mask.add` and name the mask after its purpose, such as `Brighten face and neck` or `Tone down reflections`. Pass the returned `activeMask` ID explicitly to `mask.brushStroke`, `mask.adjust`, or `mask.addComponent`. Use a separate mask for each effect so you can refine it independently. Use brush, radial, or linear masks when the area has a clear shape. Use AI masking when the edge needs precise separation and the LightCraft session has the corresponding model.
3. Mask coordinates run from `0` to `1`, with the origin at the top left. For a rectangular crop with zero rotation, flips off, and default perspective, read `crop.geometry.rect` from `develop.get` and map the point `(u, v)` from the cropped preview to `(x0 + u × (x1 − x0), y0 + v × (y1 − y0))`. For a radial mask measured on the cropped preview, multiply the radius on each axis by the corresponding normalized crop width or height. For other geometry, verify the position with a small test mask on the preview before adjusting the full area.
4. Add and render one effect at a time before increasing its strength. Compare with a baseline preview at the same crop, rotation, and size. If an adjustment makes the photo worse, lower `amount`, refine the mask, or use `history.restore` on the correct photo to return to the last reviewed step. If there is no baseline History step, undo the changes from that attempt. If you need to preserve History steps after the baseline cursor, work on a virtual copy to avoid branching the original edit history.

## Review Before Delivery

- Check the full frame and confirm that the focal point matches the brief. Compare light-to-shadow transitions at a larger size, especially around the hair, jaw, neck, and clothing edges. Refine the edit if you see halos, visible mask edges, smoothed-out skin, or lost detail in white fabric.
- Stop at the lightest adjustment that achieves the intended effect. Read `develop.get` again to confirm the masks are on the correct photo. After editing, show before and after and describe the areas you adjusted. Export a file when the user needs one.
