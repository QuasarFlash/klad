---
name: klad-painterly
license: MIT (LICENSE-MIT in the klad repository)
description: How to paint with visible brushwork in klad. Brushes, layers, order of work, two ways to place strokes, light and shadow, and what goes wrong. Use it after the klad drawing skill, only when the look calls for visible paint.
---

# Painterly

How to get visible brushwork in klad. Decide the look first (`klad skill drawing`). This page does not choose the palette, the light, the subject or the composition, and brushwork does not have to mean warm light, soft edges or realism: thick bright strokes, dry grey ones and a few wide sweeps are all painterly.

## Choose the stroke

Settle these for the picture, and try them on one object before you paint the rest:

- **Size and number.** Strokes that are large for the object show decisions. Tens of thousands of small ones add up to a smooth render with a brushy skin. When the picture looks like a photograph under a filter, remove the small strokes and paint with fewer, larger ones.
- **The brush.** `flat-bristle` and `round-bristle` for streaks, `dry-brush` for broken paint that lets the layer below through, `oil` for soft-edged strokes that build up, `oil-load` for thick ones that keep their edge, `marker` for even opaque strokes, `chalk` for grain. Change one or make your own when the note asks for something else (New brushes, in the klad skill). One or two brushes carry a picture.
- **Direction.** Along the form, all one way, or against the form: each gives another picture. Choose one, and break it only where it matters.
- **What shows between strokes.** Paint edge to edge, or a coloured ground that stays visible.

## Two ways to place strokes

**Directly.** Lay each mass as a flat shape in its own colour, then put down strokes you chose one by one: this one is the lit side of the sleeve. Good for loose, bold or stylised work, and the one to try first.

**From a light model.** Build the objects in 3D, work out the light at each place and let every stroke take its colour there. `docs/skill/drawkit.py` in the klad repository has the camera, solids, shadows and strokes; `klad paint` does it for single forms. Good for solid, realistic form, and it always tends towards the look of a render. Then paint over the result by hand with fewer and larger strokes, mainly at the focus.

## Order of work

1. A ground colour over the whole canvas.
2. The large masses, each a flat fill in its middle value on a layer of its own, back to front.
3. Lock each layer (`klad set art.klad <layer> lockAlpha=true`) so strokes can run past the edge of the shape and stay inside it. Set it back when you are done.
4. Large strokes over everything, then smaller ones only where they are needed.
5. Edges: decide for each one whether it is sharp, broken or lost.
6. The last strokes, few and definite, at the focus.

## Light, when the picture uses it

- Decide where it comes from and how far light and shadow sit apart, and keep that the same on every object.
- Shadow colour is a choice: darker and duller, a different hue, or one flat colour for all shadows. A colour that is only multiplied darker goes brown.
- Cast shadows go on a `multiply` layer above the brushwork, so the strokes under them still show. On a transparent sprite use a normal layer with a dark, see-through colour.
- Thick paint: `klad effect art.klad <layer> relief strength=2` lights strokes of brushes with `body` (`oil`, `oil-load`). Low on large quiet surfaces, higher on small rich ones.

## What goes wrong

- **Texture before masses.** A wall built from rows of short strokes reads as gravel. Lay broad strokes first, then a few quiet forms.
- **Mud.** `wet` and `blender` pull in what is below. Build with an opaque brush and mix only at small transitions.
- **Every stroke the same width.** Vary the width and give each its own pressure: it presses in, peaks and lifts off.
- **Gaps at the edge of a plane** from tapered ends. Start and end the stroke outside the plane.
- **Light teeth in the shadow.** A stroke that crosses from light into shadow carries its colour along. Cut it where the light changes.
- **Leopard spots** in backgrounds, from too much variation in value. Keep it to a few percent.
- **Scratches in the distance** from thin random strokes. Use a few wide ones.
- **Foliage as one leaf scattered evenly,** or as a smooth ball. Paint clumps first, then single leaves at some of their edges.
- **Skin and other smooth things that look like bark.** Use fewer and wider strokes.
- **Lettering that wobbles.** Build each letter from separate strokes along straight guides, and check it at full size.
