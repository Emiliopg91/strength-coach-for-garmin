# Health

![Health metrics with the HRV chart](../resources/screenshots/screenshot16.png)

The **Health** tab shows the daily health metrics of your Garmin Connect account. It only appears while you are [signed in](sync.md#garmin-connect-optional).

They are downloaded on every start with *Sync on startup*, or by hand with **Sync with Garmin Connect**. The first download brings the last 90 days, and the next ones the days missing and always the last 7 again, today included, so what you complete later in Connect, such as the food log, is updated. A day downloaded before it was over is shown as partial and downloaded again on the next sync.

## Chart

![Calories consumed and burned each day, with their balance](../resources/screenshots/screenshot17.png)

Choose what to see and how to group it:

| View | What it shows |
|---|---|
| HRV | The HRV of the night, its moving average and your baseline. |
| Sleep | Time asleep, sleep score and stress during the sleep. |
| Stress | Average stress, resting heart rate and Body Battery at wake. |
| Steps | Steps of the day against its goal, the one Connect had that day. |
| Calories | Calories consumed, as logged in Connect, next to those burned at rest and by activity. The daily chart adds the 7-day average of the balance. |

| Period | Covers | HRV average |
|---|---|---|
| Daily | The last 28 days | 7 days |
| Weekly | The last 6 months, averaged by weeks | 4 weeks |
| Monthly | The last 12 months, averaged by months | 3 months |
| Day of the week | The last 28 days, averaged by day of the week: all the Mondays, all the Tuesdays... | Not shown |

Weeks and months are counted back from today. All but the daily chart leave out the days still partial.

## Days

![Every health metric of a day](../resources/screenshots/screenshot18.png)

The list has a row per day, with the HRV colored by whether it is below, within or above your baseline. The Body Battery is the level the day ended with, or the latest one downloaded for today, with the charged and the drained in parentheses. The steps are followed by the goal of that day. The total calories are followed by the active ones in parentheses and, today, by those the day would end with by only resting until midnight, from the calories burned at rest in the last whole day. The calories consumed are followed by the balance in parentheses, today against that projection. Click a day to see all its metrics, including the sleep stages, the Body Battery charged and drained, the intensity minutes and the calorie balance: the calories consumed minus all those burned, so a negative one is a deficit.

## Macros

Connect tells the calories consumed, but not the macronutrients. Enter the grams of protein, carbohydrates and fat of a day in its details, among the calories, or tell them to the [coach](assistant.md). Syncing with Connect keeps them.

They have to add up to the calories consumed that day, at 4 kcal per gram of protein and carbohydrates and 9 per gram of fat, give or take 8 kcal for the rounding of the grams. Otherwise an exclamation mark shows in the **Health** tab. A day isn't checked until it is over, nor with one of the three empty; a 0 counts as a value.

---

[Home](../README.md) · [← Body measurements](body-measurements.md) · [Coach →](assistant.md)
