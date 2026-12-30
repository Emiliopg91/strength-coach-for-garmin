# Nutrition

The **Nutrition** tab shows the calories and macros of each day, with or without Garmin Connect. What it can fill in by itself depends on it:

| | Calories consumed | Macros | Calories burned |
|---|---|---|---|
| Without Connect | Those of the macros you enter | Entered by you | [Estimated](#calories-burned-without-connect) |
| Signed in to Connect | Those of Connect, or of the macros you enter | Entered by you | Those of Connect |
| With Connect+ | Those of the food logged in Connect, or of the macros you change | Those of the food logged in Connect, which you can change | Those of Connect |

While you are [signed in](sync.md#garmin-connect-optional), the data is downloaded on its own, apart from the [health metrics](health.md): on every start with *Sync on startup*, or by hand with **Sync with Garmin Connect**, and today is refreshed every 5 minutes with *Automatic sync*. Each sync downloads the last 7 days again, so the food you log later is updated. A day downloaded before it was over is shown as partial and downloaded again on the next sync.

## Chart

![Calories consumed and burned each day, with their balance](../resources/screenshots/screenshot17.png)

| View | What it shows |
|---|---|
| Calories | Calories consumed next to those burned at rest and by activity. The daily chart adds the 7-day average of the balance. |
| Macros | Grams of protein, carbohydrates and fat. |

They can be grouped by the same [periods](health.md#chart) as the health metrics.

## Days

The list has a row per day, at least the last 90 even without data, with the calories consumed, all those burned, the balance and the macros. The balance is the calories consumed minus all those burned, so a negative one is a deficit. Today, the calories burned according to Connect are followed by those the day would end with by only resting until midnight, from the calories burned at rest in the last whole day, and the balance is against them. Click a day to see its details and enter or change its macros.

## Meals

![The meals of a day, with their goals and food](../resources/screenshots/screenshot27.png)

With Connect+, the details of a day also show its meals, as you have set them up in Garmin Connect, with the food logged in each one. The calories and macros of the day and of each meal are shown next to their goals in Garmin Connect, with bars of the progress, where what goes over the goal is hatched (or, without goals for the macros, a bar of how the calories are split among them), those of the day adjusted to its activity if you chose so there.

- **Add** a food with the **+** of a meal: search the food database of Garmin Connect, which suggests searches as you type, or by the digits of a barcode, typed or read with a USB scanner, or choose one from the **Recent**, **Favorites**, **Foods**, **Meals** and **Recipes** tabs, all in alphabetical order. In **Foods**, those you have created, you can create the one you miss. Then choose the serving and how many of them, such as 0.5 of 100 g for 50 g, with its calories and macros shown before adding it. A favorite or a recent food is listed with the amount you last logged of it, with its calories and macros, and starts with it; for the recent ones, if you logged it in the last 7 days.
- **Log a meal of yours** at once from the **Meals** tab: its foods are shown with their amounts and the total, all ticked; untick what you didn't have. They are logged as separate foods, so you can change or delete each one later.
- **Save a meal** of the day as one of yours, to log it again, with **Save as a meal of yours** in the **⋮** menu of the meal: give it a name and adjust its foods before saving it. The calories of a **Quick add** aren't a food, so they are left out.
- **Quick add**, in the same dialog, logs macros or calories without choosing a food, with a name if you want. The calories are worked out from the macros, at 4 kcal per gram of protein and carbohydrates and 9 per gram of fat, unless you type them. To change them, delete them and add them again.
- **Star** a food, in the meals of the day, in the search or in the tabs, or a meal of yours, in **Meals**, to have it in **Favorites**, or unstar it to take it out. They are those of Garmin Connect. One starred in a meal of the day keeps the amount logged there. The amount last logged of each food is kept in Garmin Connect too: logging another one from the app takes the favorite out and stars it again, as it can't be changed.
- **Copy** the food of a meal to a meal of the same or another day, up to today: in the **⋮** menu of a meal, **Copy to another meal** copies its food to another one, and **Copy from another meal** brings that of another one to it. All of it is ticked; untick what you don't want to copy. It is added to what the meal already has.
- **Click a food** to change its amount or delete it.
- **Tell the [coach](assistant.md#what-it-can-change)** what you ate, and it logs it once you confirm.

The changes are made in Garmin Connect right away. The app doesn't store the food, only the totals of the day, so the meals aren't shown while offline or signed out. Macros [entered by hand](#macros) prevail over the meals.

## My foods

![My foods: the favorite foods and meals](../resources/screenshots/screenshot28.png)

While signed in, **My foods**, above the chart, shows what you have in Garmin Connect (with Connect+):

- **Favorites**: your favorite foods and meals. Unstar one to take it out, or search other foods to star them.
- **Foods**: those you have created, for what isn't in the food database. Click one to change it, or create a new one with its name, brand, serving, calories and macros, and the rest of its label, such as fiber, sugars, saturated fat or sodium, under **Other nutrients**. The calories are worked out from the macros unless you type them. If a food has several servings, only the first one can be changed here. Deleting a food can't be undone.
- **Meals**: some foods with their amounts and a name, to log them at once. Click one to change it, star it to have it in **Favorites**, or create a new one from the food database, your favorites, your foods and your recipes. They have nothing to do with the meals of the day, such as lunch. One with a food the app doesn't understand is listed but not opened nor logged, so as not to lose it. Deleting a meal can't be undone.
- **Recipes**: click one to see it and change its name, the servings it makes, its ingredients and its notes, or create a new one. The calories and macros of each serving are worked out from the ingredients as you change them. Deleting a recipe can't be undone.

## Macros

Enter the grams of protein, carbohydrates and fat in the details of the day, with the pencil if it has them already, or tell them to the [coach](assistant.md).

- They prevail over those of Connect, and syncing keeps them.
- With the three given, the calories consumed are worked out from them, at 4 kcal per gram of protein and carbohydrates and 9 per gram of fat. They replace those of Connect too, such as the ones it gets from MyFitnessPal.
- Leave the three empty to remove them: the data of Connect comes back, if it has any.

## Calories burned without Connect

On the days without data from Connect, they are estimated and marked with ≈: the basal metabolic rate times 1.35, for a day on foot at times, plus the active calories of the activities of that day. The basal rate is worked out with Katch-McArdle if the weigh-in has body fat, otherwise with Mifflin-St Jeor, from your last weight up to that day, so it needs a weight and either the body fat or the gender, height and date of birth of the profile. Those of today are already for the whole day.

---

[Home](../README.md) · [← Health](health.md) · [Coach →](assistant.md)
