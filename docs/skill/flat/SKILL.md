---
name: klad-flat
license: MIT (LICENSE-MIT in the klad repository)
description: How to draw with flat, hard-edged shapes in klad. Shapes and holes, telling things apart without outlines or shading, limited colours, pattern, and what goes wrong. Use it after the klad drawing skill, only when the look calls for flat shape.
---

# Flat shapes

How to get a picture out of flat colour and hard edges in klad. Decide the look first (`klad skill drawing`). This page does not choose the palette, the subject or the composition, and flat does not have to mean geometric, cheerful or minimal: cut paper, a crowded pattern and a stark black shape are all flat.

## Choose the shape

Settle these for the picture, and try them on one object before you draw the rest:

- **The edge.** Ruled, cut with a knife, drawn by hand, torn. Every shape gets the same kind.
- **The shape language.** Long and curved, blocky, spiky, swollen. Exaggerate what is typical of the subject and drop the rest.
- **How many colours,** and whether two may touch. Every colour is one flat value: no gradient, no soft shadow, no glow.
- **How much is empty.** Empty space is a shape too. Draw it on purpose.

## Make the shapes in klad

- Vector layers suit this best: `path`, `rect` and `ellipse` nodes with only a `fill`. They stay sharp at any size, and the person can edit their points.
- Shapes from shapes: `klad combine` unites, subtracts, intersects or excludes shapes. `clip` on a node keeps what is inside it within an outline.
- Edges drawn by hand: put a small irregular wobble in the path itself, or fill a lasso on a paint layer (`klad fill art.klad <layer> --polygon '...'`).
- Keep the palette small and named (`klad palette art.klad --add '#...' --name reed`), so one change of colour is one decision.
- Draw back to front, and give each thing its own group.

## Tell things apart without outlines or shading

- **By contrast with what lies behind.** Two shapes that touch need a different value, not only a different hue. Check it in grey.
- **By a gap.** A thin line of the background colour between two shapes of the same colour separates them.
- **By letting them join.** Two shapes of one colour can become one shape, with a single detail that shows which is which.
- **By a cut.** Inner detail is cut out in the background colour or put on in one other colour: a wing is a few cuts, not a drawing of feathers.
- **By overlap and size** for depth: what is in front covers, what is far is smaller or higher.
- **By pattern.** Stripes, dots or a repeated mark make another tone out of the same colours. Give it one scale and one direction for each area.

If the look has light in it, make that a flat shape as well, with a hard edge and one colour for all shadow.

## What goes wrong

- **Shading creeps back in:** gradients, blurs, soft shadows, a lighter tint on the lit side. Take it out. If a shape needs shading to be understood, its outline is not good enough yet.
- **Clip art.** Circles and rounded rectangles stuck together. Redraw the outline from the real thing, with long and short segments and a few hard corners.
- **Everything the same size.** Use one very large shape, some medium ones and a few small ones.
- **Detail spread evenly** with no large quiet area to rest on, in a picture that is not a pattern.
- **Too many colours.** Remove one and see whether the picture gets better. Often it does.
- **Near misses.** Edges that almost touch or almost line up look like mistakes. Overlap them clearly, align them exactly or leave a real gap.
- **Hairlines of background** between shapes that should meet. Let the lower shape run on under the upper one.
- **Bodies in pieces.** Draw a figure as one or two shapes and cut the limbs free, instead of joining tubes.
- **Lettering in another style than the shapes.** Cut the letters with the same edge.
