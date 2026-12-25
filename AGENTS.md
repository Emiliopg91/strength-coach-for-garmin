# AGENTS.md

This file provides guidance to coding agents when working with code in this repository.

Strength Coach for Garmin (repo folder `taurfit`, binary `strength-coach-for-garmin`): a Tauri 2 desktop app
for Linux (main platform) and Windows. Rust backend in `src-tauri/`, React 19 + TypeScript + MUI frontend in
`src/`. It imports strength activities from Garmin watches over USB/MTP or Garmin Connect, suggests
progressions and pushes workouts back to the watch. Offline-first, several profiles, one SQLite file each.

`.claude/skills/strength-coach-guide/SKILL.md` is the detailed working guide (feature flow, events, bindings,
platforms, data locations, debug flags). Read it before non-trivial work.

## Memory

`MEMORY.md` keeps what was learned working on the project. Read it before starting, and write in it, without
being asked, whatever is worth remembering in later sessions: corrections and preferences of the user on how to
work here, decisions with their reasons, rejected ideas, and quirks found the hard way (Garmin, Connect, tools).

- One entry per fact, short, with its *why*, in the section it belongs to. Update or remove the entry that covers
  it already instead of adding another.
- Leave out what the code, the git history or this file already tell, and what only matters to the task at hand.
- Nothing personal about the user (health, equipment, routines, credentials): the repository is on GitHub. That
  goes in the agent's private memory, if it has one.

## Skills

Use these when they are installed; without them, go on as usual:

- **`grill-me`** (it runs `grilling`, the one an agent can call): before building a feature or a change with design
  decisions still open, to settle them with the user. Not for small or already clear requests.
- **`frontend-design`**: when creating a view or component or reshaping an existing one, within the look of the
  app (MUI, dark theme only).

## Code graph

`graphify-out/graph.json`, when it exists, is a graph of the code made with
[graphify](https://github.com/Graphify-Labs/graphify). It is optional: without it, go on as usual.

- For the impact of a change or how the code connects, start with `graphify affected "<symbol>"`,
  `graphify explain "<path>::<symbol>"` or `graphify path "<A>" "<B>"`. For a known text, symbol or file, search as
  usual.
- `graphify query "<words>"` matches the names in the code, not the meaning: give it words of the identifiers
  (`upload queue workout schedule`), not a sentence, and check its answer against the code.
- The hooks in `.githooks/` update it after each commit and merge. With uncommitted changes, run
  `graphify update .` before asking it.
- To build it the first time: `uv tool install "graphifyy[sql]"` and `graphify extract . --code-only`.

## Commands

All recipes are in the `justfile` (they use `mold` and `sccache`).

```bash
just run         # dev mode (pnpm tauri dev, verbose logs) — the user runs the app; don't launch it
just dev         # same, on a copy of the user's profile named "develop"
just test        # vitest + cargo test --lib --bins --tests
just lint        # eslint --fix + tsc, cargo clippy --all-targets
just bindings    # regenerate src/utils/backend/*.ts from the Rust commands/events/types
just build       # release bundle
just decode <file.fit>...   # dump FIT files with the debug binary
```

Single tests and quick checks:

```bash
cd src-tauri && cargo test --lib tests::plate_notes          # one backend test module (src-tauri/src/tests/plate_notes.rs)
cd src-tauri && cargo test --lib <test_name>                 # by name filter
pnpm vitest run src/test/utils/WorkoutUtils.test.ts          # one frontend test file
npx tsc --noEmit -p .
cd src-tauri && cargo check
```

Keep verification light: run the minimal relevant check, not the full lint+test+build after every change.

## Architecture

**Backend layers** (`src-tauri/src/`):
- `logic/<domain>/` — one folder per feature domain. `commands.rs` holds thin `#[tauri_rs_ts_ipc::command]`
  wrappers that extract `State`s and handle anything needing the `AppHandle` (dialogs, windows); `mod.rs` holds
  the logic, which takes plain state params (`&DatabasePool`, `&SettingsLock`, …) plus `&AppHandle<R>` only to
  emit events; the rest goes in `helpers/`, one file per topic. Cross-cutting work (DB + Connect/device) is
  orchestrated here, never in the DAO.
- `dao/<domain>/` — rusqlite_orm entities and repository queries, one file per table: the main table of the domain
  in `mod.rs` (`WORKOUT` in `workouts/mod.rs`), the rest named without its prefix (`WORKOUT_STEP` in
  `workouts/step.rs`).
  **Query builder only, no raw SQL**; if it can't express a query, extend the ORM (local copy at `rusqlite_orm/`,
  gitignored; the crate comes from crates.io — the path dependency is commented out in `Cargo.toml`). Same for
  `tauri-rs-ts-ipc/`.
- `dto/` — types crossing the IPC, annotated `#[tauri_rs_ts_ipc::model]` with `#[serde(rename_all = "camelCase")]`.
- `fit/` — FIT parser (activities in) and writer (workouts/schedules out).
- `garmin/connect/` (own Garmin Connect client, HTTP via the shared reqwest client in `utils/http.rs`) and
  `garmin/mtp/` (USB); `udev/` for udev rules.
- `utils/events.rs` — one `#[derive(TsEvent)]` type per backend→frontend event.
- `lib.rs` — the `tauri_rs_ts_ipc::ipc!` macro lists every command and event; `schema_ddls()` registers migrations.

**IPC bindings**: `src/utils/backend/{client,listener,models}.ts` are generated from the `ipc!` list — never
edit by hand. After changing a command, event or IPC type, run `just bindings` and commit the result;
`tests::bindings` fails while they're stale.

**Frontend** (`src/`): `components/<Area>/` per tab, `context/` providers, `hooks/` (`useLoadingTask`,
`useBackendEvent`, `useBackendList`). Backend calls go through `BackendClient.x(...)` wrapped in
`useLoadingTask()`; chain dependent promises instead of nesting. React Compiler is on: prefer `useEffectEvent`
for callbacks used from effects. Extra entry points: `workout.html`/`src/workout.tsx`,
`report.html`/`src/report.tsx` and `conversation.html`/`src/conversation.tsx` (printable pages).

**Schema**: `resources/ddl/NNN_*.sql`, applied at startup. Unreleased DDL changes go into the first migration
after the last release tag (check `git tag`), not a new file each time. The first line of each file is a brief,
self-contained comment, stored and logged as the description of the migration.

**Strings**: every user-visible string is a key in `resources/translations/translations.yaml` with `en` and `es`
(frontend `translate(key)`; backend `utils/translations.rs`, map generated by `build.rs`). Exercise/muscle/sport
catalogs are in `resources/translations/catalog/`.

## Conventions

- Code, comments, docs and commit messages in English.
- Commits go straight to `main`, one line: `[fix|feature|improve|chore] <sentence>` (enforced by
  `.githooks/commit-msg`, which also allows docs/test/refactor/release…). `chore` only for changes the user
  doesn't see. No trailers. Include `src-tauri/Cargo.lock` when it changed.
- Backend tests live in `src-tauri/src/tests/<module>.rs` (registered in `tests/mod.rs`), never inline
  `#[cfg(test)]` modules. They use `tests::common::test_db()` (in-memory DB, real schema) and run in parallel,
  so keep them independent. Frontend tests (`src/test/`) cover `src/utils/` and the backend client/listener
  only — no React component tests.
- Platform differences sit behind `#[cfg(target_os = "linux")]` / `#[cfg(windows)]` with the same function on
  both sides; notifications use `notify-send` on Linux on purpose.
- Anything stored per user must live under the profile dir or be keyed by profile.
- The profiles under `~/.local/share/strength-coach-for-garmin/profiles/` hold real data: read only. To
  experiment, `sqlite3 <db> "VACUUM INTO '<scratch>/db.db'"` (WAL mode).
- Garmin quirk: the watch ignores a re-pushed workout with the same serial/time, and empties its schedule when
  it references a mismatching `file_id`. Mind this in the FIT writer and upload queue.
- Rejected on purpose, don't propose: light theme, reminder/nudge features, SQL views.
