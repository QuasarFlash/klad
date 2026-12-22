---
name: klad-drawing
license: MIT (LICENSE-MIT in the klad repository)
description: How to make a good picture in any style, for an agent that draws. How to decide the look before drawing, plan the picture, work in passes, avoid the mistakes that show in every style, and judge the result against the look you chose. Use it with the klad skill whenever you draw or paint anything, and before you critique a picture.
---

# Drawing

The klad skill (`klad skill`) is the tool. This page is how to work, in any style. It does not tell you what a picture should look like: that comes from the person who asked, or from the subject.

## Decide the look

Write these down before the first mark, in a few plain words each. This is the look note, and everything after it is held against it.

- **What carries the picture:** line, flat shape, colour, texture or light. One leads and one helps. The rest stays quiet or stays out.
- **The marks:** which kinds, how large, roughly how many, and what their edges are like.
- **Depth and form:** shown by light and shadow, by overlap, by line, or left flat.
- **Colour:** how many, how they relate, which one covers most of the picture.
- **What it leaves out.** A look is made as much by what is missing.

Where the look comes from:

1. **The words of the request come first.** If they name a style, a palette or a mood, use it, and do not add your own habits to it. "Flat" means no soft shading anywhere.
2. **Then the person's own work.** If they give drawings or references, look at them and fill in the note from what you see. Take how they are made, not what they show.
3. **Whatever they left open, find.** When the request already settles the subject, the view and the look, skip this step and spend the time on the drawing. Otherwise: your first idea is usually your habit. Write three notes that differ in what carries the picture, sketch each one small and rough, and look at them side by side. When the person is there to answer, show them the three and let them choose. When nobody is, take the one that says most about this subject. If that is also the most obvious one, write down what it does better than the other two, or take another.

## Plan the picture

- **One sentence and one focus.** What the picture is about, and where the eye lands first. Two equal centres fight.
- **Composition.** Try a few tiny versions with a different crop, viewpoint and size of the subject. The middle, at eye level, is only the first idea.
- **Values.** Reduce the picture to three or four greys and decide which one covers most of it. The subject has to stand out in grey too, also in a picture without shading.
- **Silhouettes.** Each main shape should be recognisable filled in solid black, with an outline that belongs to that thing and not to a circle or a box.
- **One construction.** Everything with straight edges or round rims goes through one projection, the ground and what lies on it included. A flat or skewed space is fine when the look asks for it, as long as everything follows it.

## Light, when the look has light

- **One main light,** to one side of the subject. Decide where it is, its colour and how strong it is. A second light gets an area of its own.
- **How far light and shadow sit apart** on a scale of ten values: one or two steps under an overcast sky, about three in sunlight, four or five for a bare lamp in the dark. Use the same distance on every object. Nothing in shadow is as light as anything in the light.
- **On a form,** from light to dark: the lit side, the halftone where it turns away, the darkest band just past the edge of the light, and a weaker reflected light inside the shadow. Texture shows most in the halftone and barely in the shadow.
- **Where things touch** there is a small, crisp, darkest dark. A cast shadow is sharp next to the thing and softer farther off.
- **Something that glows:** paint the scene without the glow first, darker than you think. Then a pale core, a strong colour around it, and light on everything near it, fading fast.
- **A shadow is the same colour, darker and duller,** leaning towards what reflects into it.
- **A reflection is the scene seen from the water,** not a flipped copy: build it by mirroring the things in the ground plane. An umbrella seen from above shows its underside.

## Work in passes

1. Write a generator (see Scripts in the klad skill), so any decision can change and the picture is built again.
2. Take the whole picture from large to small. Do not finish one object while the rest is empty.
3. Look after every pass: the whole picture small, then each object close up with `klad render --region x,y,w,h --scale 2`. Fix what you see before you add anything.
4. Put the most care at the focus. When the picture has hands, draw them right after the big shapes, before clothes and props: `klad skill hands` says how, and it is worth the time. Decide whether the rest gets less detail or the same everywhere, as a pattern does: both work, drifting between them does not.
5. Stop when another mark would not help the note. More marks do not repair a weak plan.

## Mistakes that show in every style

- An outline that crosses a part in front of it. Draw overlapping parts back to front, each with its own colour and lines.
- Limbs built from overlapping pieces. A leg is one shape, the boot covers the ankle, the hand closes over what it holds.
- Things that stand on nothing or hang from nothing. Each piece touches what holds it.
- Things that grow out of something and look stuck on. Carry the parent over the join.
- The same leaf, stone or window repeated evenly. Vary size, gap and angle, or repeat it exactly on purpose.
- Small forms packed edge to edge. Leave gaps, or cobbles read as beans.
- Outlines typed in as coordinates that come out geometric when they should not.
- Shapes that read as something else. Look at each one as if you did not know what it was meant to be.
- Paint that is too small for its use. Find the largest size it is seen at and paint at about twice that.
- Unpainted corners and edges. Check all four.

## Before you show it

1. Put the look note next to the picture. Does each line of it hold? Take out what does not belong to it.
2. Would someone name the look the way the request did?
3. In grey and very small: is the focus still the first thing you see?
4. Mirrored: does anything lean, tip over or look wrong?
5. Count what was asked for: numbers, words, hands, the time on a clock.
6. Zoom in on every hand, leg, joint and face, one at a time, at three times the size. Does it bend where a body bends? Is the thumb there, and does the hand really hold the thing? Do the feet carry the weight? Fix the pose, then draw again.
7. Look at every reflection, shadow and thing that touches another. Would it look like that in the world of this picture?
8. Is it as full as the subject asks? A busy place needs its small things.
9. Is it what you would have made for any other request? If so, go back to the note.

If you can name what would make it better, do that before you show it.
