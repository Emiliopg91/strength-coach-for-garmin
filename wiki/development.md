# Development

Built with Tauri 2: a Rust backend (`src-tauri/`) and a React 19 + TypeScript frontend (`src/`) with MUI, Recharts and Leaflet. Source on [GitHub](https://github.com/Emiliopg91/strength-coach-for-garmin).

## Recipes

The `justfile` uses `mold` and `sccache`.

| Command | What it does |
|---|---|
| `just run` | The app in dev mode, with verbose logs. |
| `just dev` | Copies your profile to `develop` and runs the app on the copy. |
| `just test` | Frontend (vitest) and backend tests. |
| `just lint` | eslint, tsc and clippy. |
| `just bindings` | Regenerates the TypeScript bindings without starting the app. |
| `just build` | Release bundle, with cross-language LTO when clang matches rustc's LLVM. |
| `just pgo` | Gathers the PGO profile from an instrumented release run. |
| `just publish` | Checks, tests and commits a new version, which the CI then releases. |
| `just update` / `just catalog` | Update the dependencies / the exercise catalog. |
| `just decode <files>` / `just dump` | Dump FIT files / copy a plugged device's files into `./dump`. |

On Windows, use `pnpm tauri dev` and `cargo test --lib` instead. The bindings and the PGO profile are only generated on Linux.

## Layout

| Path | Contents |
|---|---|
| `src-tauri/src/logic/<domain>/` | Features: thin commands in `commands.rs`, logic in `mod.rs`, the rest in `helpers/`. |
| `src-tauri/src/dao/<domain>/` | One file per table, with rusqlite_orm. |
| `src-tauri/src/dto/` | Types crossing the IPC boundary. |
| `src-tauri/src/fit/` | FIT parser and writer. |
| `src-tauri/src/garmin/mtp/`, `src-tauri/src/udev/` | USB access and udev rules. |
| `src-tauri/src/garmin/connect/` | Garmin Connect client. |
| `src-tauri/src/ai/` | AI providers of the coach: runs Claude Code, Codex and GitHub Copilot CLI. |
| `src-tauri/src/mcp/` | MCP server the coach reads and changes the data through, with its tools in `tools/<domain>.rs`. It only listens on the loopback interface, with a token made at each start. |
| `src-tauri/src/tests/` | Backend tests. |
| `src/components/<Area>/` | React UI per tab. |
| `src/utils/backend/` | Generated client, listener and models: never edit by hand. |
| `resources/ddl/` | Versioned schema migrations. |
| `resources/translations/` | UI strings and catalogs, in English and Spanish. |
| `resources/demo/` | Database of the demo profile, the one of the screenshots. |
| `resources/packaging/` | Arch, deb, rpm, AppImage and NSIS packaging. |

## A feature end to end

1. Migration in `resources/ddl`
2. DAO with the ORM query builder
3. Logic in `logic/<domain>`
4. Command, listed in the `ipc!` of `lib.rs`
5. `just bindings`
6. React UI and translations

- **Schema**: add `resources/ddl/NNN_name.sql`. Unreleased changes are grouped into the first migration after the last release. The first line of the file is a brief, self-contained comment, used as the description of the migration.
- **DAO**: rusqlite_orm query builder only, no raw SQL. If it can't express a query, extend the ORM.
- **Logic** only sees Tauri through the `AppHandle<R>` it emits events with: it takes the state it uses as parameters, runs database work through `run_in_connection` / `run_in_transaction` and reports errors with `report_error`.
- **Commands** extract the state, handle dialogs and windows, and call the logic.
- **Events** are one type each in `utils/events.rs`, deriving `TsEvent` and listed in the `ipc!` of `lib.rs`; they are sent with `Event(payload).emit(app)`.
- **Bindings**: run `just bindings` and commit `src/utils/backend/*.ts`; `tests::bindings` fails while they are stale.
- **Strings**: every user-visible string is a key in `translations.yaml` with `en` and `es`.

## Conventions

- Code, comments, docs and commit messages in English.
- Commits: one line, `[fix|feature|improve|chore|docs|…] sentence`, straight to `main`.
- Backend tests in `src-tauri/src/tests/`, on an in-memory database with the real schema; frontend tests cover `src/utils/` and the backend client and listener only.
- Platform differences live behind `#[cfg(target_os = "linux")]` / `#[cfg(windows)]`, with the same function on both sides.
- The app is dark-themed only.
- The wiki on GitHub is generated from the README and `wiki/` on every release (`.github/workflows/wiki.yml`, which can also be run by hand): edit the files here, never the wiki. A new page must be listed in the documentation section of the README.

## Debug tools

The debug binary `src-tauri/target/debug/strength-coach-for-garmin` accepts `--decode <file.fit>…`, `--encode`, `--dump`, `--dump-delete <path>` and `--ls-mtp [path]`; `-v` enables debug logging.

## Demo profile

The screenshots are taken on a profile with made-up data, always the same so they stay consistent between versions. To restore it, with its dates moved to end today, and open it:

```bash
PROFILE=~/.local/share/strength-coach-for-garmin/profiles/Demo
mkdir -p "$PROFILE"
python resources/scripts/demo-database.py "$PROFILE/database.db"
ST4G_PROFILE=Demo just run
```

The app applies the later migrations when it opens it. An existing database is never overwritten. When a migration adds data shown in the screenshots, such as the macros, fill it in the stored database and leave the rest as it is.

---

[Home](../README.md) · [← Troubleshooting](troubleshooting.md)
