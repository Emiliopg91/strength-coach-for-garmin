# Watch and Garmin Connect

## USB

![Registered devices](../resources/screenshots/screenshot23.png)

When a watch is plugged in, the app:

1. registers it in **Devices**, where you can rename it;
2. imports the new activities; those that fail to download are kept and retried on the next import;
3. sends the workouts and plans waiting for it.

Leave the watch plugged in until the sync ends; the app shows it while it runs.

## Garmin Connect (optional)

Sign in from **Profiles**. If your account uses two-step verification, the app asks for the code. The session is stored in the system keyring, one per profile.

- **Import** activities, weigh-ins, [health metrics](health.md) and [nutrition](nutrition.md), by hand or on every start with *Sync on startup*.
- **Refresh** them every 5 minutes while the app is open, unless you turn off *Automatic sync*: new activities and weigh-ins, and the health metrics and nutrition of today.
- **Activities imported from the watch** over USB that Connect doesn't have yet are uploaded to it.
- **Edits** to activities are synced back.
- **Workouts** are uploaded and sent to the watch wirelessly, and **plans** scheduled.
- Uploads that fail while Connect is unreachable are retried when it is back.

## FIT files

Import activities and workouts from `.fit` files, and export activities, workouts and the pending planning to them.

## Notifications

Imports, new records and new releases are notified on the desktop.

---

[Home](../README.md) · [← Coach](assistant.md) · [Profiles, settings and backups →](profiles.md)
