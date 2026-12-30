---
name: strength-coach-guide
description: Orientation guide for the Strength Coach for Garmin repo (taurfit) — a Tauri 2 desktop app with a Rust backend and a React + TypeScript frontend that syncs Garmin watches over USB/MTP and Garmin Connect. Load it before implementing a feature, fixing a bug, reviewing a change, analyzing or explaining how something works, proposing ideas, or running/using the app locally (dev mode, debug CLI flags, database, logs). Use it whenever the task touches src/, src-tauri/, resources/ddl or resources/translations, even if the request doesn't mention the architecture.
---

# Strength Coach for Garmin — working guide

A desktop app for Linux and Windows that imports strength activities from Garmin watches, suggests
progressions, and pushes workouts back to the watch. Offline-first, with one or more profiles
(users), each with its own local SQLite file. Package/binary name: `strength-coach-for-garmin`
(the repo folder is `taurfit`).

Read the README for the feature list. This file covers what the README doesn't: how the pieces
fit together and the conventions the code follows.

## Layout

| Path | What lives there |
|---|---|
| `src-tauri/src/logic/<domain>/` | Backend features. `commands.rs` holds thin `#[tauri_rs_ts_ipc::command]` wrappers (traced: debug logs of their params, result and time; `log_payload = false` logs only sizes); `mod.rs` holds the logic each command calls; everything else lives in `helpers/`, one file per topic (e.g. `activities/helpers/{import,queries,geolocation,edit}.rs`, `workouts/helpers/{import,queries,sync}.rs`). `garmin` covers both ways to reach the watches: `helpers/connect/` (Garmin Connect) and `helpers/mtp/` (USB), with what they share in `helpers/{devices,deliveries}.rs`. Helper items the domain's `mod.rs` uses are `pub(in crate::logic::<domain>)`; `pub(super)` keeps one within `helpers/`. Domains: activities, app, body (composition, measurements and daily health), exercises, garmin, prompts, report, workouts |
| `src-tauri/src/dao/<domain>/` | One file per table, the main one of the domain in its `mod.rs` and the rest without its prefix (`workouts/step.rs`): rusqlite_orm entities + repository queries |
| `src-tauri/src/dto/` | Types that cross the IPC boundary (serde) |
| `src-tauri/src/fit/` | FIT parser and writer (activities in, workouts/schedules out) |
| `src-tauri/src/ai/` | AI providers of the assistant, each running a command installed on the computer, in `providers/`: `claude_code.rs`, and `codex.rs` and `copilot.rs` over JSON-RPC (`json_rpc.rs`); `registry.rs` builds them and caches their models |
| `src-tauri/src/mcp/` | MCP server the assistant reads and changes the profile's data through: `server.rs` holds `CoachServer` and what the tools share (confirming a change, telling the views to reload, errors); `tools/<domain>.rs` one file per domain with its tools, params, helpers and router, read-only tools annotated `read_only_hint`; `output.rs` the JSON they return, `confirm.rs` the Markdown of the confirmations |
| `src-tauri/src/garmin/mtp/`, `src-tauri/src/udev/` | USB device access and udev rules |
| `src-tauri/src/garmin/connect/` | Garmin Connect client — own code; HTTP through the shared reqwest client in `utils/http.rs`. A folder per domain (`auth/`, `body/`, `nutrition/`), or a file when one is enough (`activities.rs`, `workouts.rs`, `profile.rs`); `client/` has the requests and their models |
| `src-tauri/src/tests/` | Backend tests (`#[cfg(test)] mod tests` in `lib.rs`) |
| `src/components/<Area>/` | React UI per tab: Home, Activities, Exercises, Workouts, BodyComposition, BodyMeasurements, Health, Nutrition, Profiles, Report |
| `src/context/` | Providers: App, Device, I18nSettings, Loading |
| `src/hooks/` | `useBackendList`, `useBackendEvent`, `useLoadingTask`, … |
| `src/utils/backend/` | **Generated** `client.ts`, `listener.ts`, `models.ts` — never edit by hand |
| `resources/ddl/NNN_*.sql` | Versioned schema migrations, applied at startup |
| `resources/translations/` | `translations.yaml` (UI strings, `en`/`es`) and `catalog/*.yaml` (exercises, muscles, sports) |
| `resources/linux/` | Files for the user's system: udev rules, launcher run by them and AppStream metadata |
| `resources/packaging/` | One folder per package format (`arch`, `deb`, `rpm`, `appimage`, `nsis`) and the toolchain setup the release workflow runs |
| `resources/scripts/` | Python scripts behind `just release`, `publish` and `update` |
| `resources/versions/` | Dependency versions of the current and previous release, for the changelog |

Extra entry points: `workout.html`/`src/workout.tsx` (printable workout),
`report.html`/`src/report.tsx` (printable report) and `conversation.html`/`src/conversation.tsx`
(printable conversation with the assistant).

## How a feature flows end to end

1. **Schema** — add `resources/ddl/<next number>_<name>.sql`. Its first line is a brief,
   self-contained comment, used as the description of the migration. If the migration needs Rust code
   (data rewrites), register an `update_fn` for that version in `schema_ddls()` in `lib.rs`.
2. **DAO** — extend the entity/repository in `dao/`. Use the rusqlite_orm query builder only, no
   raw SQL strings. If the builder can't express a query, the fix belongs in the ORM (the
   maintainer has a local copy at `rusqlite_orm/`, gitignored; the crate is used from crates.io).
3. **Logic** — implement in `logic/<domain>/mod.rs`. The logic sees Tauri only through the
   `&AppHandle<R>` (generic `R: Runtime`) it emits events with: no `State`, windows or dialogs. It
   takes the state it uses as plain parameters (`&DatabasePool`, `&SettingsLock`,
   `&ConnectHandle`, `&MtpLock`, `&Prompts`, `&AppHandle<R>`) and clones them (cheap) into the
   background tasks it spawns. Run DB work through `pool.run_in_connection(...)` /
   `run_in_transaction(...)`. On errors, use
   `report_error(e, settings, "<translation_key>", "<log message>")`: it shows a localized
   notification and returns the message the frontend promise rejects with.
4. **Command** — add the thin wrapper in `commands.rs` with a doc comment (it ends up in the
   generated TS), annotated `#[tauri_rs_ts_ipc::command]` (it adds `#[tauri::command]` itself:
   never add that one too), then list it in the `ipc!` of `lib.rs`. The command
   extracts the `State`s and passes them down; anything needing the `AppHandle` (file dialogs,
   opening/printing windows, `app.exit`) is done here, using the helpers in
   `utils/ui.rs`, and the logic gets the result (a path) or a callback.
5. **Events** (backend → frontend) — as with tauri-specta, each event is its own type in
   `utils/events.rs`, `#[derive(TsEvent)]` (it implements `Serialize` too), named after the type
   in snake case: a unit struct has no payload, a newtype sends its field (a payload with fields is
   a `#[model]` type wrapped by the event). List it in the `events` of the `ipc!` in
   `lib.rs`, and send it with `Event(payload).emit(app)` (with `tauri_rs_ts_ipc::TsEvent` in
   scope; a failure is logged, so `let _ =` is enough). Tests and the PGO workload pass the handle
   of `tauri::test::mock_app()` (`tests::common::mock_handle()`); `tests::commands` records the
   events it gets.
6. **Regenerate TS bindings** — `just bindings` writes them without starting the app (a debug run
   of `strength-coach-for-garmin` without `IN_DEBUG` set does too), and `tests::bindings` fails
   while they're stale. Commit the regenerated `src/utils/backend/*.ts` with the change. Only
   commands listed in `ipc!` and the types they reach are generated. Every type crossing the IPC
   is annotated `#[tauri_rs_ts_ipc::model]` instead of deriving `Serialize`/`Deserialize` (it
   derives both plus `TsType`; `model(serialize)` or `model(deserialize)` for one way), and a
   field type without `TsType` is a compile error. Every struct crossing the IPC carries
   `#[serde(rename_all = "camelCase")]`, so the TypeScript side is camelCase; `TsType` follows
   the serde attributes (`rename`, `skip`,
   `skip_serializing_if`, `default`, `flatten`, enum tagging), and command arguments are sent in
   camelCase as Tauri expects.
7. **Frontend** — call `BackendClient.xxx(...)` wrapped in `useLoadingTask()` (or `withLoading`)
   so the loading overlay shows; subscribe to events with `useBackendEvent(BackendListener.onX, cb)`.
   When one call depends on another, chain the promises (`return loadingTask(next)` inside
   `.then`) instead of nesting them; parallel independent calls stay unchained.
8. **Strings** — every user-visible string is a key in `translations.yaml` with both `en` and `es`.
   Frontend: `translate(key)` from `I18nSettingsContext`. Backend: `translate` /
   `translate_and_replace` in `utils/translations.rs` (the map is generated by `build.rs`).

## Conventions that aren't obvious from the code

- **Language**: code, comments, docs and commit messages in English.
- **Commits**: one line, `[fix|feature|improve|chore] <sentence>` (the hook also allows docs,
  test, refactor, release…). `chore` is only for internal changes the user doesn't see. No
  trailers. Commits go straight to `main`.
- **Tests**: backend tests in `src-tauri/src/tests/` use an in-memory DB from
  `tests::common::test_db()` with the real schema, copied from a template built once per run, and
  run in parallel: keep them independent of each other (unique temp file names, no shared
  state). Frontend tests (vitest) cover `src/utils/` and
  the backend client/listener only — no React component tests.
- **Notifications** go through `notify-send` (`utils/notifications.rs`) on purpose on Linux, and as toasts on Windows;
  tauri-plugin-notification doesn't offer the needed control.
- **Platforms**: Linux is the main one, where it is developed; Windows is built by the release
  workflow. What differs is behind `#[cfg(target_os = "linux")]` / `#[cfg(windows)]` in the module
  that needs it, with the same function on both sides: `utils/constants.rs` (folders, locale),
  `utils/single_instance.rs`, `utils/{pdf,notifications}.rs`, `logic/app/helpers/profiles.rs`
  (restart) and `garmin/connect/auth/credentials.rs` (the Windows keyring limits each entry to 2560
  bytes, so values are split). udev and the AppImage only exist on Linux. Dependencies of one
  platform go in its `[target.…]` table of `Cargo.toml`, and the Windows bundle in
  `tauri.windows.conf.json`.
- **Scope decisions** — don't propose these, they were rejected on purpose: a light theme (the app
  is dark-only), reminder or nudge features.
- **Profiles**: several users share one install through profiles, each with its own folder
  (`profiles/<name>/`: database, pending files), its own keyring entries (keys prefixed with the
  profile name) and Connect session. The profile is picked from `ST4G_PROFILE`, else
  `latestProfile`, else `$USER`, else `default` (`utils/constants.rs`); switching or renaming one
  restarts the app. Anything stored per user must live under `PROFILE_DIR` or be keyed by profile.
- **Garmin quirk**: the watch ignores a re-pushed workout with the same serial/time, and it
  empties its schedule if the schedule references a mismatching `file_id`. Keep this in mind when
  touching the workout/schedule FIT writer or the upload queue.
- React 19 with the React Compiler: prefer `useEffectEvent` for callbacks used from effects (an
  effect event can't be called from event handlers — call the client directly there).

## Verifying a change

```bash
just lint   # eslint --fix + tsc, clippy on macros and backend
just test   # vitest + cargo test
```

For a quicker loop: `npx tsc --noEmit -p .`, `npx prettier --check <file>`,
`cd src-tauri && cargo check` / `cargo test --lib <name>`.

## Running and using the app

- `just run` — dev mode (`pnpm tauri dev`, verbose logs, sccache + mold). `just build` for a
  release bundle.
- On Windows the data is in `%LOCALAPPDATA%\strength-coach-for-garmin`, with the same layout.
- Data: `~/.local/share/strength-coach-for-garmin/profiles/<profile>/database.db` (SQLite), with
  the profile's logs beside it in `logs/` (the app log and `mcp-audit.log`, the MCP tool calls and
  confirmations, target `mcp_audit`), and `latestProfile` (the profile last used) in
  `~/.local/share/strength-coach-for-garmin/`.
  The profiles hold real training data — read them freely, but never write to them, delete them
  or run migrations against them outside the app. It runs in WAL mode, so the latest commits may
  only be in `database.db-wal`: to experiment, snapshot it into the scratchpad with
  `sqlite3 <db> "VACUUM INTO '<scratchpad>/db.db'"` instead of copying the file.
- Garmin Connect tokens live in the system keyring, one set per profile, not in the DB.
- Debug-only CLI flags on the debug binary (`src-tauri/target/debug/strength-coach-for-garmin`):
  `--decode <file.fit>...` (dump a FIT file; also `just decode <file.fit>...`), `--encode`,
  `--dump` (copy a plugged device's files into `./dump`), `--dump-delete <path>`,
  `--ls-mtp [path]`. `-v` enables debug logging.
- Only one instance runs at a time (`utils/single_instance.rs`).

## Analyzing or proposing ideas

- Grep the code before claiming something is missing or proposing it as new — many features exist
  under different names (see the README feature list too).
- When reviewing behavior, follow the data from the React component → `BackendClient` method →
  `commands.rs` → `logic/<domain>/mod.rs` → DAO. The `// From src-tauri/...` comments in the
  generated client name the file of the command.
- The maintainer is a senior Rust developer: skip basic Rust explanations and lead with the
  finding and the concrete file/line.
