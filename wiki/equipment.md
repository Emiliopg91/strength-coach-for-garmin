# Equipment and plate notes

![Equipment of a zone: adjustable dumbbells and the weights they can be set to](../resources/screenshots/screenshot11.png)

## Training zones

Equipment belongs to a **zone**: home, the gym or wherever you train. Add, rename and delete them at the top of **Equipment**, and choose there the one to see. Each piece is in a single zone; enter it in each one if you carry it around.

Choose the zone of each workout in its editor, or none. To do the same workout in two places, duplicate it and change the zone of the copy.

Deleting a zone deletes its equipment, and leaves its workouts without zone nor the automatic notes they had. The notes you wrote for exercises without equipment are kept.

## What to enter

Open **Equipment** to enter what the zone has, a tab per kind:

| Kind | What you enter | Notes |
|---|---|---|
| Barbells | Name, weight, units | Straight or EZ bars, loaded with the same plates on both sides. |
| Dumbbells | Name, handle weight, units | Loadable dumbbell handles; an exercise uses one or two. |
| Adjustable dumbbells | Name, selectable weights, units | Dumbbells with a selector: the weights each one can be set to, separated by semicolons or spaces, such as `2.5; 5; 7.5`. They take no plates. |
| Plates | Weight, units | Shared by every bar and dumbbell of the zone. |
| Elastic bands | Resistance, units | Several are used at once to add up the resistance. |
| Ballast | Name, ingot weight, ingots | Weight vests, belts and the like, loaded with equal ingots. |

## Assigning equipment to an exercise

In the exercise detail, choose how it is loaded. With several zones, it is chosen for each one:

- a **bar** (barbell, or one or two dumbbells), optionally with **ballast**;
- **plates held without a bar**;
- **ballast** alone;
- **bands**, which go alone.

## Automatic plate notes

Workouts with a zone get **automatic notes**, and those without one don't. Saving the workout writes in each step whose exercise has equipment in its zone what to load:

- **Bars**: the plates of each side, such as `(1+5+10+20)---(20+10+5+1)`. Within a superset, plates in use by another exercise are not reused. The two dumbbells of an exercise are loaded alike whenever the plates allow it.
- **Adjustable dumbbells**: the weight to select, such as `10`, or `2×10` for a pair. The exercises of a superset share them even with different weights, changing the selection between one and the next.
- **Bands**: the fewest bands that add up to the weight, such as `18+9`.
- **Ballast**: the number of ingots closest to the weight.

The notes of the workout itself become a summary of the equipment to have at hand: the bars, and the plates, bands and ballast needed.

When there is a choice, the dumbbells get their plates before the barbells.

In the enabled workouts, notes are regenerated when the equipment, the loads or the 1RM change, and the affected workouts are sent again. **Recalculate notes** forces it for a workout.

## Loading issues

When a weight can't be built with the equipment of its zone, the workout says so: the weight that can't be loaded and the closest ones that can, or that there aren't enough bars or plates to load a superset at once. Progression suggestions warn about it too.

While an enabled workout has any of these issues, a **!** marks it in the list of workouts, and the **Workouts** tab as well.

---

[Home](../README.md) · [← Workouts and planning](workouts.md) · [Body composition →](body-composition.md)
