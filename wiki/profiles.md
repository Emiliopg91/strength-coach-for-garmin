# Profiles, settings and backups

## Profiles

Several people can share an install. Each profile has its own database, files and Garmin Connect session.

- **Create** a profile, then **switch** to it: the app restarts on it. The first start of a profile opens this dialog, to fill in its user data.
- **Rename** the current one; its data and Connect session move with it.
- Names use letters, numbers, dots, dashes and underscores, without a leading dot.
- The app starts on the profile last used. The `ST4G_PROFILE` environment variable picks one for a single run without changing that.

## User data

![Profile dialog: user data, Garmin Connect and backups](../resources/screenshots/screenshot22.png)

- **Name**: the name of the profile; renaming it restarts the app.
- **Gender**: male or female, the body the muscle maps are drawn on.
- **Date of birth**: optional, it can be left empty, saved with its **Apply** button.
- **Height**: in meters, optional too, saved with its **Apply** button.
- **Goal**: keep your weight, or lose or gain a half, a quarter or an eighth of a kilo a week (with pounds, a pound, a half or a quarter). The [coach](assistant.md) takes it into account.
- **Daily activity**: how much you move through the day, training aside, for the [calories burned](nutrition.md#calories-burned-without-connect) estimated without Garmin Connect: sitting most of the day (1.2), on foot at times (1.35, the default), on foot most of the day (1.5) or a physical job (1.7).
- Gender and height left unset are taken from the next activity imported, from the user profile of the watch that recorded it. With a Garmin Connect session, gender, height and date of birth left unset are also taken from the Connect profile when syncing. None of them is changed once set.

## Garmin Connect

Sign in to Garmin Connect, or out of it, and turn on or off *Sync on startup* and *Automatic sync*, which refreshes its data every 5 minutes and is on by default. See [Watch and Garmin Connect](sync.md#garmin-connect-optional).

## Backups

- **Save** writes a copy of the database of the current profile to a `.db` file of your choice. It is consistent even while the app is writing.
- **Restore** replaces the data of the current profile with a backup, after asking, and restarts the app. The backup is checked first; one from an older version is migrated, and one from a newer version is rejected. The replaced data is kept next to the database as `database.db.before-restore`.
- The Garmin Connect session is not part of the backup: it lives in the system keyring.

## Interface settings

Language (English, Spanish), weight unit and distance unit, in **Profiles**. Each profile has its own.

## Where the data lives

| System | Folder |
|---|---|
| Linux | `~/.local/share/strength-coach-for-garmin` |
| Windows | `%LOCALAPPDATA%\strength-coach-for-garmin` |

Inside it, each profile has a folder `profiles/<name>/` with its SQLite database, `database.db`, the files still pending and its logs, in `logs/`: the app log and `mcp-audit.log`, what the coach read and changed.

---

[Home](../README.md) · [← Watch and Garmin Connect](sync.md) · [Troubleshooting →](troubleshooting.md)
