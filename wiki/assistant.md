# Coach

![The coach answering about the bench press](../resources/screenshots/screenshot19.png)

An optional chat about your training, progression, recovery and nutrition, which reads your data in the app to answer and can change it once you confirm. It is off until you choose a provider.

## Setting it up

1. Install one of these on your computer and sign in to it with your account. The coach uses that sign-in; the app doesn't ask for any key.
   - [Claude Code](https://claude.com/claude-code), of Anthropic.
   - [Codex](https://developers.openai.com/codex/cli), of OpenAI, version 0.180 or later.
   - [GitHub Copilot CLI](https://docs.github.com/copilot/how-tos/copilot-cli), tested with version 1.0.129.
2. Open the coach from the top bar, and then its settings.
3. Choose the provider, among those installed, the model and the thinking effort: a higher one is slower and costs more of your plan.

> [!IMPORTANT]
> This is the one feature that sends your training data to an AI service: your questions, and the data the coach reads to answer them, are processed by the provider you choose under the terms of your account with it. With the provider set to **Off**, nothing is sent.

## Asking

![A new conversation, with the questions it suggests](../resources/screenshots/screenshot25.png)

- A new conversation suggests a few questions to start with, about the activity, exercise, workout or nutrition attached if there is one. Click one to send it.
- **Enter** sends the question and **Shift+Enter** adds a line. **Escape** or **Stop** stops the reply.
- **Ask the coach**, in the detail of an activity, an exercise, a workout or the nutrition of a day, starts a new conversation with it attached to your first question. The detail stays open below the panel, and shows what the coach changes in it.
- While it answers, the panel shows what it is doing, such as the data it reads, or a changing verb while it thinks.
- Each conversation has its own tab, and several can be answered at once. They are forgotten when you close their tab or the app.
- **Export conversation as PDF** saves the one shown.
- It answers in the language and units of the app.
- It answers clearly and to the point, and gives more detail if you ask for it.
- It is encouraging and honest: it tells you what is holding back your progress, and what to do about it.

## What it can read

Activities with their sets, [intensity and performance](activities.md#intensity-and-performance), heart rate, Body Battery and whether you [kept them out](activities.md#keeping-an-activity-out) of the stats or the report, exercises with their history and records, progression suggestions, sets per muscle, workouts and their schedule, equipment, body composition, body measurements, daily health metrics with the macros you entered, the [meals](nutrition.md#meals) logged in Garmin Connect+ with their goals, and your user data.

It has no access to your files or the connectors of your account.

## Searching the internet

Ask the coach to look something up, plainly (*"search the internet for…"*) or by what you want (*"what do the latest studies say about creatine?"*), and it can search the internet and open web pages to answer. It doesn't do it on its own. While it searches, the panel shows what for.

The app asks you once per question:

- **Accept** allows every search and page it needs until it replies. The next question asks again.
- **Reject** makes it answer without the internet.

**Accept all**, in the changes to your data, doesn't cover the internet, and allowing the internet doesn't accept any change.

Searches and pages go through the provider. The coach is told not to put your data in them; `mcp-audit.log` records each search. With Codex and Copilot, another process does the search, which gets what to look for but neither your data nor the conversation, so it takes longer.

## What it can change

![Confirmation of a change the coach asks for](../resources/screenshots/screenshot20.png)

- **Progression**: apply a suggestion, set where an exercise stands, and change its rep range and weight increment.
- **Workouts**: create, edit, enable or disable them, turn their progression on or off, and schedule, reschedule or unschedule them.
- **Activities**: correct their sets, set the effort, feeling and notes, and [register the ones you did without the watch](activities.md#registering-an-activity-by-hand) from a workout, a previous activity or scratch. Tell it what was different, such as *"I did Push yesterday at 18:00, but only 6 reps in the last bench press set"*. It can delete them too, also from Garmin Connect if you are signed in.
- **Equipment**: add, change or delete it and its training zones, and choose how each exercise is loaded in each one.
- **Your data**: record or delete body composition and [body measurements](body-measurements.md), record the [macros](nutrition.md#macros) of a day, and change your user data.
- **Food**, with Connect+: search the food database of Garmin Connect, also by the digits of a barcode, and log what you ate, change its amount, delete it or copy a whole meal to another one. It also finds the [foods you have created](nutrition.md#my-foods), and creates one with the figures you give it, such as those of a label, and logs [your meals](nutrition.md#my-foods) or creates them, from the foods you tell it or from those logged in a meal. Tell it such as *"I had 200 g of rice and a chicken breast of 150 g for lunch"*.

It can also import from Garmin Connect and generate the progression report as a PDF.

The app shows every change to your data before making it, with the current and new values:

- **Accept** or **Reject** answers just that change.

When it is going to make several changes to answer the same question, there are two more options:

- **Accept all** also accepts, without asking, the rest of them, except deletions, which are always asked.
- **Cancel** declines it and the rest of them.

The tools it used and the changes and internet accesses you accepted or declined are recorded in `mcp-audit.log`, in the [logs of the profile](profiles.md#where-the-data-lives).

## Memory

![Coach settings and what it remembers](../resources/screenshots/screenshot21.png)

The coach saves by itself the facts about you that will matter in later conversations, such as injuries, goals or preferences. When one contradicts your data in the app, it goes by the data and corrects what it remembered. See them, and delete any of them, in **What the coach remembers**, in its settings. What it saves and what you delete also reach the conversations already open, from their next question on. Each profile has its own.

---

[Home](../README.md) · [← Nutrition](nutrition.md) · [Watch and Garmin Connect →](sync.md)
