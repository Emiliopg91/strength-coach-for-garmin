# Troubleshooting

### The watch is plugged in but nothing happens (Linux)

The USB rule may be missing: restart the app and enter your password when asked. Make sure no other program, such as a file manager, has the watch open over MTP.

### I can't sign in to Garmin Connect on Linux

A Secret Service provider, such as GNOME Keyring or KWallet, must be running to store the session.

### A workout doesn't change on the watch

Changed workouts are sent the next time the watch is plugged in or through Garmin Connect. Check **Devices** for the last sync.

### A step has no plate notes

Check that the exercise has equipment assigned, that the workout has the [zone](equipment.md#training-zones) of that equipment, and that the weight can be built with your equipment; otherwise the workout lists it as a loading issue.

### No progression is suggested

Progression must be enabled for the exercise, with a rep range and weight increment, and every set of the latest activity must share a weight and reach the range. Activities hidden from stats don't count.

### An activity has the wrong exercise or reps

Edit its sets in the activity detail; records, 1RM and progression follow the edit.

### There is no Health tab

It only appears while you are signed in to Garmin Connect, from **Profiles**.

### The details of a day in Nutrition don't show its meals

They need a session in Garmin Connect, an internet connection and Connect+, as the app doesn't store the food. The calories and macros of the day are shown anyway.

### The coach says its provider is not installed, or doesn't list it

Install [Claude Code](https://claude.com/claude-code), [Codex](https://developers.openai.com/codex/cli) or [GitHub Copilot CLI](https://docs.github.com/copilot/how-tos/copilot-cli), sign in to it and open the coach again. The app looks for their commands in the `PATH` and in these folders:

- `claude`: `~/.local/bin` and `~/.claude/local`.
- `codex` and `copilot`: `~/.local/bin` and `~/.npm-global/bin`.

### The coach says Codex is too old

It needs Codex 0.180 or later: older versions may not keep the coach away from your files. Update it and ask again.

### GitHub Copilot stops as soon as I ask

Update Copilot CLI: older versions don't know some of the options that keep the coach away from your files and your conversations out of your GitHub account. It was tested with 1.0.129.

### Windows warns about an unknown publisher

The installer is not signed: choose **More info** and then **Run anyway**.

### Where are the logs?

In the `logs/` folder of each profile, `profiles/<name>/logs/` in the data folder (see [Where the data lives](profiles.md#where-the-data-lives)). Next to the app log, `mcp-audit.log` records every tool the coach used and every change you approved or declined.

---

[Home](../README.md) · [← Profiles, settings and backups](profiles.md) · [Development →](development.md)
