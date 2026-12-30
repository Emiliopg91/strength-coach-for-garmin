# Strength Coach for Garmin

[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/Emiliopg91/strength-coach-for-garmin)

> [!NOTE]
> Strength Coach for Garmin is an independent, unofficial project. It is not affiliated with, endorsed by, sponsored by or supported by Garmin Ltd. or its subsidiaries. Garmin, Garmin Connect and Garmin Express are trademarks of Garmin Ltd. or its subsidiaries, used here only to describe compatibility. Garmin Connect integration relies on unofficial interfaces that may change or stop working at any time.

**Strength training for Garmin watches on Linux and Windows: offline, with your data in a local file.**

Plug in your watch and your activities are imported, analyzed and turned into your next workout, which goes back to the watch. No account needed; Garmin Connect sync and the AI coach are optional.

## Screenshots

| ![Home: training load, next workout, muscle load and heatmap](resources/screenshots/screenshot1.png) | ![Activities, with the weekly chart by sport](resources/screenshots/screenshot2.png) |
| :---: | :---: |
| ![Strength activity: worked muscles, intensity, performance and heart rate](resources/screenshots/screenshot3.png) | ![Outdoor activity with its map and heart rate](resources/screenshots/screenshot4.png) |
| ![Workouts and planning calendar](resources/screenshots/screenshot5.png) | ![Workout detail: muscles, structure and loads](resources/screenshots/screenshot9.png) |
| ![Exercises with personal records and 1RM](resources/screenshots/screenshot6.png) | ![Exercise detail with a progression suggestion and its history](resources/screenshots/screenshot7.png) |
| ![Health metrics with the HRV chart](resources/screenshots/screenshot16.png) | ![The coach answering about the bench press](resources/screenshots/screenshot19.png) |
| ![Body composition](resources/screenshots/screenshot8.png) | ![Equipment: adjustable dumbbells and the weights they can be set to](resources/screenshots/screenshot11.png) |
| ![Nutrition: calories consumed and burned each day](resources/screenshots/screenshot17.png) | ![The meals of a day, with their goals and food](resources/screenshots/screenshot27.png) |

All the data in the screenshots, including locations, routes and maps, is fictitious.

## What it does

- **[Progression](wiki/exercises.md)**: Double progression per exercise, with suggested raises and deloads after a stall, loads as a percentage of your 1RM and personal records.
- **[Workouts](wiki/workouts.md)**: An editor with estimated duration, supersets and notes, a planning calendar and delivery to the watch over USB or Garmin Connect.
- **[Equipment](wiki/equipment.md)**: Your bars, dumbbells, plates, bands and ballast in each place you train at, turned into notes that tell what to load for every set.
- **[Analysis](wiki/home.md)**: Training load as Garmin computes it, intensity and performance of every set, muscle body maps, heatmaps, activity comparison and a printable progression report.
- **[Body and health](wiki/health.md)**: Weight, body composition and [body measurements](wiki/body-measurements.md), your sleep, HRV, stress and steps from Garmin Connect, and your [nutrition](wiki/nutrition.md): calories consumed and burned, with the macros entered by you or logged in Connect. With Connect+, search its food database, log your meals and manage your favorites, the foods and meals you create and your recipes.
- **[Coach](wiki/assistant.md)**: An optional AI chat, through Claude Code, Codex or GitHub Copilot, that reads your training data and, only after you confirm, changes it: it edits your workouts, applies progressions or registers a session you did without the watch. It can also search the internet when you ask for it, after you allow it.
- **[Sync](wiki/sync.md)**: USB import when the watch is plugged in, optional Garmin Connect sync, FIT import and export, and strength activities [registered by hand](wiki/activities.md#registering-an-activity-by-hand).
- **[Your data](wiki/profiles.md)**: Several profiles, each with its own local SQLite database, backups to a file and restore from them.

## Where to start

1. [Install the app](wiki/installation.md) for your system.
2. Follow [Getting started](wiki/getting-started.md) to import your first activities.
3. Set up your [exercises](wiki/exercises.md) and [equipment](wiki/equipment.md), then build your [workouts](wiki/workouts.md).

Inside the app, the **?** button opens the page of the documentation about the tab you are in, in your browser.

## Documentation

**Using the app**

- [Installation](wiki/installation.md)
- [Getting started](wiki/getting-started.md)
- [Home and training load](wiki/home.md)
- [Activities](wiki/activities.md)
- [Exercises and progression](wiki/exercises.md)
- [Workouts and planning](wiki/workouts.md)
- [Equipment and plate notes](wiki/equipment.md)
- [Body composition](wiki/body-composition.md)
- [Body measurements](wiki/body-measurements.md)
- [Health](wiki/health.md)
- [Nutrition](wiki/nutrition.md)
- [Coach](wiki/assistant.md)
- [Watch and Garmin Connect](wiki/sync.md)
- [Profiles, settings and backups](wiki/profiles.md)
- [Troubleshooting](wiki/troubleshooting.md)

**Contributing**

- [Development](wiki/development.md)

## Acknowledgements

Strength Coach for Garmin builds on the work of these projects and services:

- **[garmin-cli](https://github.com/vicentereig/garmin-cli) (`gccli`)** by Vicente Reig Rincon de Arellano (MIT): the Garmin Connect client in `src-tauri/src/garmin/connect/client/` was vendored from version 2.2.0 and adapted.
- **[garth](https://github.com/matin/garth)** by Matin Tamizi (MIT): the Garmin SSO login flow follows its approach, including its published OAuth consumer credentials.
- **[rustyfit](https://github.com/muktihari/rustyfit)** by Hikmatulloh Hari Mukti (BSD-3-Clause): FIT file decoding and encoding.
- **[mtp-rs](https://github.com/vdavid/mtp-rs)** by David Veszelovszki (MIT or Apache-2.0): USB access to the watch over MTP.
- **[keyring-rs](https://github.com/hwchen/keyring-rs)** (MIT or Apache-2.0): Garmin Connect session storage in the system keyring.
- **[react-body-highlighter](https://www.npmjs.com/package/@mjcdev/react-body-highlighter)** by MichaelMJC (MIT): the front and back muscle body map.
- **[Tauri](https://tauri.app/)**, **[React](https://react.dev/)**, **[MUI](https://mui.com/)**, **[Recharts](https://recharts.org/)** and **[Leaflet](https://leafletjs.com/)**: the application framework, UI, charts and maps.
- **Map data and services**: street tiles © [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors (ODbL), satellite imagery from [Esri World Imagery](https://www.arcgis.com/home/item.html?id=10df2279f9684e4a9f6a7f08febac2a9) (Esri, Maxar, Earthstar Geographics and the GIS User Community), and reverse geocoding by [Nominatim](https://nominatim.org/), using OpenStreetMap data.

## License

Strength Coach for Garmin is free software: you can redistribute it and/or modify it under the terms of the [GNU General Public License](LICENSE) as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version (`GPL-3.0-or-later`).

It is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the [LICENSE](LICENSE) file for details.

Third-party code keeps its own license:

- The Garmin Connect client vendored from garmin-cli (`src-tauri/src/garmin/connect/client/`) remains under the MIT license, with its copyright notice kept in the source.
- Dependencies are used under their own permissive or weak-copyleft licenses (MIT, Apache-2.0, BSD, ISC, MPL-2.0, Zlib, Unicode-3.0 and similar), all compatible with the GPL-3.0.
- Map tiles, satellite imagery and geocoding results are subject to the terms of their providers (see [Acknowledgements](#acknowledgements)).
