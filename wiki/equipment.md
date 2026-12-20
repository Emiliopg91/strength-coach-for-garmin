# Equipment and plate notes

![Equipment: barbells, dumbbells, plates, bands and ballast](../resources/screenshots/screenshot11.png)

Open **Equipment** to enter what you have, a tab per kind:

| Kind | What you enter | Notes |
|---|---|---|
| Barbells | Name, weight, units | Straight or EZ bars, loaded with the same plates on both sides. |
| Dumbbells | Name, handle weight, units | Loadable dumbbell handles; an exercise uses one or two. |
| Adjustable dumbbells | Name, selectable weights, units | Dumbbells with a selector: the weights each one can be set to, separated by semicolons or spaces, such as `2.5; 5; 7.5`. They take no plates. |
| Plates | Weight, units | Shared by every bar and dumbbell. |
| Elastic bands | Resistance, units | Several are used at once to add up the resistance. |
| Ballast | Name, ingot weight, ingots | Weight vests, belts and the like, loaded with equal ingots. |

## Assigning equipment to an exercise

In the exercise detail, choose how it is loaded:

- a **bar** (barbell, or one or two dumbbells), optionally with **ballast**;
- **plates held without a bar**;
- **ballast** alone;
- **bands**, which go alone.

## Automatic plate notes

For the exercises with automatic notes enabled, saving a workout writes in each step what to load:

- **Bars**: the plates of each side, such as `(1+5+10+20)---(20+10+5+1)`. Within a superset, plates in use by another exercise are not reused. The two dumbbells of an exercise are loaded alike whenever the plates allow it.
- **Adjustable dumbbells**: the weight to select, such as `10`, or `2×10` for a pair. The exercises of a superset share them even with different weights, changing the selection between one and the next.
- **Bands**: the fewest bands that add up to the weight, such as `18+9`.
- **Ballast**: the number of ingots closest to the weight.

Notes are regenerated when the equipment, the loads or the 1RM change, and the affected workouts are sent again. **Recalculate notes** forces it for a workout.

## Loading issues

When a weight can't be built with your equipment, the workout says so: the weight that can't be loaded and the closest ones that can, or that there aren't enough bars or plates to load a superset at once. Progression suggestions warn about it too.

---

[Home](../README.md) · [← Workouts and planning](workouts.md) · [Body metrics →](body-metrics.md)
