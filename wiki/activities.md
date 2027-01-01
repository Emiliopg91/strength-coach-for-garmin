# Activities

| ![Activities, with the weekly chart by sport](../resources/screenshots/screenshot2.png) | ![Strength activity: worked muscles, intensity, performance and heart rate](../resources/screenshots/screenshot3.png) |
| :---: | :---: |
| ![Outdoor activity with its map and heart rate](../resources/screenshots/screenshot4.png) | ![Sets of an activity with their intensity, performance and records](../resources/screenshots/screenshot12.png) |

## The list

Above the list, a chart shows each week of the last 6 months by sport: activities, time, load, active calories or the Body Battery they drained, without the activities where it isn't known. It is hidden while the list is filtered.

**Add activity** imports activities from disk, Garmin Connect or a plugged watch, or registers one by hand.

## Registering an activity by hand

![Registering an activity by hand from a workout](../resources/screenshots/screenshot13.png)

For a strength session you did without the watch, choose **Add activity** → **Register manually** and what to start from:

- **a workout**, with its sets as if done as planned;
- **a previous activity**, with the sets you did in it;
- **scratch**.

Then adjust the name, start, duration and sets, by repetitions or by time, and optionally the effort, feeling and notes. The activity counts for records, 1RM and progression, and fulfills the plan of its workout for that day. It stays in the app: it is not uploaded to Garmin Connect.

The [Coach](assistant.md#what-it-can-change) can register it too, from what you tell it.

Calories, training load and heart rate need a watch, so they are shown as not measured, and the averages and calorie estimates leave the activity out.

## The details of an activity

Along with its times, calories, training load and training effect, each activity shows the **Body Battery** as it started and ended, with the change between both. It comes from the file of the watch, so it can't be edited. It isn't shown in the activities imported before the app kept it, when the watch doesn't record it, nor when it was at its minimum of 5 all along, as then it doesn't tell what the activity took.

## Strength activities

- **Sets** grouped by exercise, with weight, reps, duration and the rests between them, next to what the workout asked for.
- **Editing**: fix the exercise, weight or reps of any set, as the watch often gets them wrong. Edits are also sent to Garmin Connect when the activity came from there.
- **Perceived effort** (1–10, from *Very light* to *Maximum*) and **feeling** (from *Very weak* to *Very strong*).
- **Notes** for the whole activity.
- **Worked muscles** on the body map, with the exercises that worked each one as a primary or secondary muscle when hovering it, and heart rate. In the activities imported from version 7.1.0 on, the heart rate chart also tells the set of each moment and leaves the pauses out.
- **Records**: a gold trophy marks the sets that are a personal record, and a silver one those that were when you did them but have been beaten since.

## Intensity and performance

Each set with weight has two percentages, against the best estimated 1RM of its exercise in the 8 weeks up to the activity, itself included:

- **Intensity**: the weight of the set, as a percentage of that 1RM.
- **Performance**: the 1RM estimated from the weight and reps of the set, as a percentage of that 1RM. Matching your best set is 100 %.

Activities, Home and the report show their averages. That of the performance takes only the best set of each exercise, so the fatigue of the later ones doesn't lower it.

## Cardio activities

Heart rate zones, speed, laps and the GPS track on a map (street or satellite view). Place names are looked up from the track.

## Compare and report

| ![Comparison of two activities](../resources/screenshots/screenshot10.png) | ![Cover of the progression report](../resources/screenshots/screenshot14.png) |
| :---: | :---: |

- **Compare**: select two activities to see them side by side.
- **Progression report**: a printable report of a period, also saved as PDF. Its cover names the profile with its user data, and its body composition includes the FFMI. The [body measurements](body-measurements.md) of the period come with their change from the first to the last one. It also gives the average intensity and performance.

## Keeping an activity out

- **Hide from stats**: the activity is kept and viewable, but left out of records, exercise history, muscle sets, workout volume, progressions and 1RM. Useful for a test session or a mistaken import.
- **Hide from report**: left out of the progression report.

## Other actions

Download an activity as a FIT file, or delete it. Deleting an activity that came from Garmin Connect deletes it there too, after asking.

---

[Home](../README.md) · [← Home and training load](home.md) · [Exercises and progression →](exercises.md)
