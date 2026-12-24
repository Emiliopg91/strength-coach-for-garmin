# Exercises and progression

| ![Exercises with personal records and 1RM](../resources/screenshots/screenshot6.png) | ![Exercise detail with a progression suggestion and its history](../resources/screenshots/screenshot7.png) |
| :---: | :---: |

The exercise catalog is Garmin's own, translated, with the primary and secondary muscles of each exercise. Each one shows its personal record, estimated 1RM, 1RM relative to body weight and its full history.

## Double progression

Give an exercise a **rep range**, as steps such as `10-12-15`, and a **weight increment**, then enable progression. After each activity:

1. If every set was done with the same weight, the app finds the highest step of the range that the *weakest* set reached.
2. Below the top step, it suggests the next step: from 10 to 12 reps, then to 15.
3. At the top step, it suggests adding the weight increment and going back to the lowest step.

A suggestion can be accepted, which updates the workouts that program the exercise, or dismissed until a newer activity.

The **current progression**, the highest load programmed for the exercise, can also be edited by hand from the exercise detail. A heavier load raises the steps programmed below it and a lighter one lowers those above it, as accepting a suggestion or a deload would, and the workouts are updated and sent again.

> [!TIP]
> **Example** with range `10-12-15` and 2.5 kg increment: 3×12 at 40 kg → suggests 3×15 at 40 kg. 3×15 at 40 kg → suggests 3×10 at 42.5 kg.

## Stalls and deloads

An exercise counts as stalled when it misses the rep target in some set of each of its latest 3 activities, spanning at least 14 days, without doing more reps in the latest than in the oldest, all at the highest weight programmed for it. The app then suggests going back about 10 % lighter, rounded to whole weight increments and never less than one.

## 1RM and percentage loads

- The 1RM is estimated from every set, with the Brzycki formula for low reps and Epley for higher ones.
- A workout step can load a percentage of the 1RM instead of a fixed weight. It uses the best estimated 1RM of the last 8 weeks, rounded to the exercise weight increment, and is recomputed and sent again whenever that 1RM changes.
- In the warm-ups, the percentage goes down to the closest weight the [equipment](equipment.md) of the zone of the workout can load, or to the weight increment without equipment or zone, and is recomputed when the equipment changes too. If nothing so light can be loaded, the workout [says so](equipment.md#loading-issues).

## Unilateral exercises

For an exercise marked unilateral, the reps recorded per set are the sum of both sides: 24 reps are 12 with each arm or leg. Progression and 1RM take that into account.

## Notes

Each exercise can have its own notes, sent with every workout step that uses it. In the workouts with a [zone](equipment.md#training-zones), the steps of the exercises with equipment in it get generated ones instead.

---

[Home](../README.md) · [← Activities](activities.md) · [Workouts and planning →](workouts.md)
