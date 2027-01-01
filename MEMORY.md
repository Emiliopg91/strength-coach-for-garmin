# MEMORY.md

What was learned working on this project: corrections, decisions and their reasons. One entry per fact; update
or remove those that stop being true. Nothing personal about the user goes here.

## Way of working

- **One change at a time**: with several changes to make, do one, let the user review it, commit it once
  approved, then start the next without asking again. *Why*: five optimisations piled up in the working tree
  couldn't be reviewed separately.
- **Verify before suggesting**: grep the code to confirm a feature is missing before proposing it, not just the
  README. *Why*: several proposed ideas already existed.
- **Light verification**: the minimum that tells the change works (`cargo check` or the relevant tests, in
  debug), not tests, build and clippy in every profile. *Why*: it's slow and excessive.
- **Don't launch the app**: stop at checks and tests, and say it's ready to try. *Why*: the user tests it.
- **Update the wiki and README**: any functionality added, changed or removed goes into `wiki/*.md` and
  `README.md` in the same change; the README stays brief. *Why*: so the documentation never lags behind.
- **Repository files in English**, whatever the language of the chat.

## Commits

- **On `main`**, with no feature branch unless asked.
- **One terse line**, `[fix|feature|improve|chore] <summary>`: one idea in a handful of words, no body and no
  `Co-Authored-By`. `chore` is only for internal work with no change the user sees.
- **Always include `src-tauri/Cargo.lock`** when it is modified, even by something else; if it's the only
  change, `[chore] Cargo.lock`.

## Code

- **ORM queries only**: no raw SQL in the DAOs, except in tests (`EXPLAIN QUERY PLAN`) and existing migration
  hooks. What the builders can't express is added to the local `rusqlite_orm` copy, with tests and docs.
  *Why*: the ORM is the user's own and the app stays on its typed API.
- **Cross-cutting logic out of the DAO**: with the DB plus something else (Connect, watch, events), compare and
  propagate in `logic/<domain>/` or its helpers. Don't change a DAO signature to serve a sync.
- **Backend tests in `src-tauri/src/tests/`**, even small unit tests, never inline `#[cfg(test)]` modules.
- **No React component tests**: only `src/utils/` and the backend client/listener.
- **Migrations grouped until the release**: extend the first unreleased DDL file, even if already committed,
  instead of adding another. *Why*: one migration per release; the versions between only existed on development
  profiles, which need the change applied by hand.
- **Flags in the existing tables rather than new tables** for pending states, as `deleted` in `WORKOUT` and
  `WORKOUT_PLANNING`, whose rows stay hidden until their copies are gone. *Why*: the user rejected new queue tables
  for it.
- **The Garmin Connect client is owned code**, not vendored: edit it when needed, and reuse
  `utils::http::client()` instead of building new `reqwest::Client`s.

## Decisions

- **Dark theme only**: no light theme, toggle or `prefers-color-scheme`. *Why*: the look is meant to be dark.
- **No nagging features**: no reminders about inactivity, missed goals or syncs; passive stats are fine. *Why*:
  everyone is responsible for their own things.
- **`notify-send` is intentional**: don't propose tauri-plugin-notification. *Why*: it lacks the control needed
  over each notification (icon, expiry, app name).
- **Multi-profile**: each profile has its own database, data and Connect credentials; never treat the app as
  single-user.
- **No database views**, materialized or not. *Why*: tried in December 2026 and reverted; on real data they
  were no faster, several 2-7x slower.
- **One palette and five text sizes**: charts take the `--data-*` colors of `styles/charts.css` and text the
  `--font-*` sizes of `styles/typography.css`. *Why*: pure colors and some 20 sizes had piled up. The primary blue is
  too dark as text: use `--primary-text-color`.
- **Muscles worked take the primary color of the app**, dimmed for the secondary ones. Rejected: purple, and red
  with yellow. *Why*: the user wants the tone of the app, and red read as overloaded.
- **Disabled workouts stay in the list**, in gray after the enabled ones. Rejected: folding them under a line.

- **The training zone is of the workout**, optional, and without it there are no automatic notes. Rejected: choosing
  it when planning or for the PDF, and a default zone. *Why*: the plans of a workout share its file on the watch; for
  two zones, the workout is duplicated.
- **Any warm-up can have several sets**, one by default, with no concept of "ramp-up sets" nor a type to choose: rejected.
  They are plain warm-up steps, folded in the editor when consecutive with the same exercise (or none) and rest, with
  nothing stored to mark them. *Why*: no migration, and the imported workouts and those of the coach show them too.
- **Only warm-ups round their % of the 1RM down to what the equipment can load**; working sets keep rounding to the
  increment. Typed weights are never adjusted, just reported as not loadable. *Why*: the user's choice.
- **Past plans are kept**: a planned workout missed stays on its day as a record; rescheduling it plans it again
  on the new day instead of moving it.
- **No code graph (graphify)**. *Why*: tried in December 2026 and reverted; Claude ignored it unless told to use it, the
  answers were no better than with `grep`, and it missed many calls to Rust methods and all those through the IPC.
- **The macros entered by hand prevail over Connect**, and with the three given the calories consumed are worked out from
  them, also over those of MyFitnessPal. *Why*: the user wants them editable always. A check
  of the macros against those calories, within 8 kcal, was tried and removed by the user.
- **Nutrition is independent of the health metrics**: table, `pending` flag, download and event of its own, by the user's
  choice, although both read the daily summaries. `pending` is NULL on the days only entered by hand. *Why*: taken for
  downloaded, they would make the first sync skip the history.
- **Nutrition works without Connect**, unlike Health: the calories burned it lacks are estimated when read, never stored.

- **The food of Connect isn't stored**, only the totals of the day: meals, searches, recent foods and favorites are asked
  each time. *Why*: the user's choice. Without session, network or Connect+, the meals are just not shown, with no
  notice; only what the user asks for (searching, logging, changing, deleting) notifies its errors.
- **The lists to add a food are asked in the background on opening the details of a day** (`useFoodLists`), with commands
  of their own that don't notify failures; a list still missing is asked when its tab is opened. The recent foods take
  their portion from the food logs of the last 7 days. *Why*: the user wants the dialog to open with them ready.
- **Totals of the food log only update days already downloaded**. *Why*: a new row would be taken for a sync and make the
  next one skip the days before it.
- **Favorites aren't edited**, only starred and unstarred, in a tab of their own when adding food. *Why*: the user
  wants them to find a food quickly. The meals the user creates have a star too, and are shown with
  them. The coach doesn't manage favorites nor recipes for now.
- **The foods and meals the user creates in Connect (`customFood`, `customMeal`) are supported**, reversing the decision
  to leave them out. All online, nothing in the database. The coach finds, logs and creates them, the foods only with
  the figures the user gives, but doesn't change nor delete them. A meal is logged as separate foods, not
  grouped. Setting up the meals of the day (`meals`) was left out by the user.
- **The last portion logged of a food is kept in its Connect favorite**, only for the favorites. Rejected: a local table.
  *Why*: the user wants it in the mobile app too.
- **A recipe with an ingredient not understood isn't opened**, instead of leaving it out. *Why*: recipes are saved whole, so
  it would be lost. Connect identifies them by their `foodId`, not their `recipeId`, still tells the ingredients taken
  out (`isInactive`) and wants those to take out with `deleteIngredient` (from `python-garminconnect`).

## Screenshots of the wiki

How those of `resources/screenshots/` were taken in December 2026 (`9f84d9d5`), on KDE Wayland:

- **On the demo database** (`resources/demo/`, restored with `demo-database.py`), never on a real profile nor on newly
  made-up data. *Why*: they must be consistent between versions. If a migration adds data they show, fill it in the
  stored database first.
- **No scripts in the repository**, only the database: rejected. They are written each time in the scratchpad.
- **A visible instance of the debug binary, isolated**: `HOME` and `XDG_RUNTIME_DIR` (mode 700) of its own in the
  scratchpad, `WAYLAND_DISPLAY` as the absolute path of the real socket, `ST4G_PROFILE=Demo`, `LANG` and `LC_ALL`
  `en_US.UTF-8`, `XDG_{DATA,CONFIG,CACHE}_HOME` unset, under `dbus-run-session`. *Why*: sharing the runtime folder would
  close the instance of the user. A virtual compositor and WebKitWebDriver were tried, and hang.
- **The frontend served by a Vite of its own** on port 1420, with a config in the scratchpad that extends the one of the
  repository (`--configLoader runner`, no HMR) and injects a script in the page. Its `cacheDir` has to be under a
  `node_modules` folder: otherwise the React Compiler transforms the dependencies and the hooks fail.
- **What the injected script and the config fake**: the clock, at 15:40 of the day; the signed-in user of Connect, the
  providers and replies of the coach, and the food of Connect (meals of the day, adding up to its totals in the database,
  favorites, own foods and meals), by intercepting `invoke` in `client.ts`; and the tiles of the map, a made-up street
  grid. *Why*: nothing is sent to a provider, and no real place or account shows.
- **Driven from the page**: the script polls the Vite server for JavaScript to run (click, type, scroll) and sends back the
  result. The confirmations of the coach are shown by emitting `prompt_requested`.
- **Taken with `spectacle -b -n -a -e`**, which takes the active window: activate that of the app with a KWin script
  (`qdbus6`) and check by its pid that it's the active one before each shot. *Why*: once it took another window of the
  user.
- **Finished at 1100x920**: the transparent pixels of the rounded corners filled with the color beside them, then scaled down
  (Lanczos), as the screen has a scale factor. Check them all in a montage before replacing the old ones.
- **At the end**, stop only the processes whose `HOME` is that of the scratchpad, and unload the KWin scripts.
- The published wiki links them at the tag of the last release, so the new ones show up with the next one.

## Coach

- **Internet asked once per question**, not per search, and only when the user asks for it, plainly or by what
  they want. *Why*: a prompt for each search was a nuisance. Allowing it approves no change to the data, nor the
  other way around, so a web page can't slip changes in.
- **Accept or decline all only with several changes**; declining goes on the left of the prompts, accepting on the
  right.
- **Claude Code opens some sites without asking** (seen with `docs.python.org`), even with a permission prompt
  tool: the `ask` rule in the `--settings` of `ai/providers/claude_code.rs` is what makes it always ask.
- **Claude Code runs the tools that change something one at a time**, so the app can't see the changes to come: the
  model tells it in the `moreChanges` argument.
- **Codex runs in isolated threads** (`isolatedDynamicTools`, experimental): the app gives it the tools and runs them
  through its own MCP server. *Why*: its models bring tools of their own (`apply_patch`, sub-agents) that no setting
  takes out, and test models unknown to Codex don't show them. It asks no permission to search the web and an isolated
  thread has none, so `search_web` runs a separate process that only gets the query.
- **Copilot runs in a `COPILOT_HOME` of its own per process**, in the runtime folder and removed with it, with a copy of
  the user's `config.json`. *Why*: it saves every session, uploads them to the GitHub account unless told not to, and
  applies the user's setup. The sign-in is in the system keyring, and `config.json` tells the account. Its own
  instructions, about coding, can't be taken out: those of the app go in as an agent.
- **The coach logs only foods its tools found**, remembered in the `Conversation`, not in `CoachServer`. *Why*: what the
  user confirms (name, calories) must come from Connect, not from the model; and MCP 2026-07-28 has no sessions, so
  `rmcp` makes a server for each call and what it keeps is lost (no food could be logged, January 2027).
- **Codex and Copilot tell their models, not a list in the code**: they change often and may depend on the account.
- **No images in the replies**: the app has no CSP, so showing one would download it without permission.

- **Asking the coach from a dialog leaves the dialog open**, with the panel above it. *Why*: the user wants to go back to
  it. So those dialogs reload on `DataChanged`, except for what is being edited.

## Garmin

- **Workout import on the watch** (seen on an EPIX, November 2026): a workout pushed to `GARMIN/NewFiles` is
  silently discarded if `GARMIN/Workouts` has one with the same `file_id` serial and `time_created`, even if
  manufacturer or product differ. Importing `Schedule.fit` drops each entry whose (manufacturer, product, serial,
  time_created) matches no workout file. So, when workouts or schedules don't show up, compare those `file_id`s
  with what the writer produces before suspecting the schedule writer; after changing how the `file_id` is
  written, the old files must be deleted from the watch.
- **Heart rate times**: watches record at an irregular pace, so never assume evenly spaced samples. Migration
  013 stores the times of records, sets and laps, and the heart rate per set is matched by time in
  `utils/heart_rate.rs`. Some stored times may be interpolated, and FIT files the app regenerated
  (`file_id.product` 65534) have made-up ones: never backfill from them.
- **Body Battery of an activity**: in the FIT `session`, the undocumented fields 215 (start) and 216 (end), checked in
  December 2026 against the `differenceBodyBattery` of Connect. Re-uploaded files lack them. A 5 → 5 is stored as null.
  *Why*: 5 is the minimum, so it doesn't tell what the activity took.
- **Food logged in Connect (Connect+)**: the `consumedValue` of the daily summaries may miss it (668 of 2848 kcal, seen
  in December 2026), so the calories consumed come from `/nutrition-service/food/logs/<day>`, one day per request, and
  the summary is the fallback. It also has the macros, but only for food logged in Connect: with MyFitnessPal it just
  tells the calories.
- **Writing the food log (Connect+)**: the endpoints come from `python-garminconnect` (`docs/API_ENDPOINTS.md`), which has
  many more (barcode, custom foods, recipes, quick add). Logging isn't retried, as it could be logged twice, and an
  update sends the whole item. Connect rejects food at a time within the hours of another meal for some of them.
  The shape of the recent foods, favorites and suggestions isn't documented, so they are parsed leniently.
  The last food log is kept in memory to change it without asking for it first, and the answer to a change is taken for
  the new log only if it's whole and has the change (`is_log_after`); otherwise the day is asked again. *Why*: each
  request takes 150-250 ms, and what Connect answers isn't documented.
- **A favorite food of Connect can't be changed**: adding it again with another serving or `servingQty` is a 400 ("already
  in your favorites", seen in December 2026), so it's taken out and added again. The list does tell both, in
  `servingQty` and `selectedNutritionContent`.
- **The refresh every 5 minutes asks for little and stays quiet**: only today, each activity tried once per run, download
  errors just logged, and a rejected session asks to log in once. *Why*: repeated as the sync is, it would download a
  week and repeat its notices and the login prompt each time.
- **A quick add in Connect comes with a `foodMetaData` without `foodId`** (seen in December 2026), which made the whole day
  fail to parse. Such entries are read as calories without a food: shown, and only deletable. They are logged with
  `PUT /food/logs/quickAdd` (`python-garminconnect`), with whole calories; no way to update them is known.
- **The total of a food log may add two sources**: on a day, 2848 kcal were the 2180 of its food plus the 668 of the
  `consumedValue` of the summary (December 2026), which have no macros. They seem to be those of MyFitnessPal.
- **No known endpoint tells whether the account has Connect+** (looked for in December 2026): none in `python-garminconnect`
  or `garth`. Guessing paths without a session proves nothing: Connect answers 404 also in services that exist. To find it,
  look at the requests of the web app signed in.
- **Changing the meals of Connect** (`PUT /nutrition-service/meals/<day>`, seen in December 2026): naming, enabling or
  disabling them needs the header `version: 2` and exactly the 7 meals of `/meals/range?enabledOnly=false`, with
  `editable`. It answered 409 until `handleFutureLoggedFoodDeletion` was true, even with no food logged from that day on;
  by its name it may delete food, so check there is none first. It applies from that day on, but the name of a custom
  meal changes in the days before too.
