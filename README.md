# Strength Coach for Garmin

[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/Emiliopg91/strength-coach-for-garmin)

> [!NOTE]
> Strength Coach for Garmin is an independent, unofficial project. It is not affiliated with, endorsed by, sponsored by or supported by Garmin Ltd. or its subsidiaries. Garmin, Garmin Connect and Garmin Express are trademarks of Garmin Ltd. or its subsidiaries, used here only to describe compatibility. Garmin Connect integration relies on unofficial interfaces that may change or stop working at any time.

**Strength training for Garmin watches on Linux and Windows: offline, with your data in a local file.**

Plug in your watch and your activities are imported, analyzed and turned into your next workout, which goes back to the watch. No account needed; Garmin Connect sync is optional.

## Screenshots

| ![Home: training status, last activity and next planned workout](resources/screenshots/screenshot1.png) | ![Activities list](resources/screenshots/screenshot2.png) |
| :---: | :---: |
| ![Strength activity: worked muscles, heart rate and sets](resources/screenshots/screenshot3.png) | ![Outdoor activity with map and heart rate zones](resources/screenshots/screenshot4.png) |
| ![Comparison of two activities](resources/screenshots/screenshot10.png) | ![Workouts and planning calendar](resources/screenshots/screenshot5.png) |
| ![Workout detail: muscles, structure and loads](resources/screenshots/screenshot9.png) | ![Exercises with personal records and 1RM](resources/screenshots/screenshot6.png) |
| ![Exercise detail with progression, 1RM and history](resources/screenshots/screenshot7.png) | ![Equipment: barbells, dumbbells, plates, bands and ballast](resources/screenshots/screenshot11.png) |
| ![Body metrics](resources/screenshots/screenshot8.png) | |

Locations, routes and maps in the screenshots are fictitious.

## Features

### Strength

- **Double progression**: set a rep range and a weight increment per exercise, and accept or dismiss the suggested next target.
- **Loads as a percentage of your 1RM**, updated as it changes.
- **Personal records**, estimated 1RM and full history per exercise.
- **Body maps** of the muscles worked, with weekly sets per muscle.
- **Training load** heatmap and workload chart.
- **Activity editing**: sets, notes, perceived effort and feeling.
- **Activity comparison** and printable progression report.
- **Equipment** catalog (barbells, dumbbells, plates, elastic bands and ballast), assigned to each exercise.

### Workouts

- **Editor** with estimated duration and per-exercise notes.
- **Automatic notes** for each exercise, generated from its equipment.
- **Planning calendar**, sent to the watch and Garmin Connect.
- **Print** or save as PDF.

### Cardio and body

- **Heart rate** zones, speed, laps and GPS map.
- **Body measurements**, entered by hand or imported from Garmin Connect.

### Sync

- **USB**: imports new activities and uploads pending workouts when the watch is plugged in.
- **Garmin Connect** (optional): imports activities and weigh-ins (on startup, if enabled), syncs activity edits and workouts, and sends workouts to the watch wirelessly.
- **Manual import** of activities and workouts from `.FIT` files, and export of both to them.

### Desktop

- Starts on boot.
- Several profiles, each with its own data and Garmin Connect session.
- Backup of each profile to a file, and restore from it.
- Notifications for imports, records and new releases.
- English and Spanish, metric and imperial units.
- Data in a local SQLite database; Garmin Connect session in the system keyring.

## Installation

On Linux, Garmin Connect sign-in needs a Secret Service provider, such as GNOME Keyring or KWallet.

### Arch Linux

Install `strength-coach-for-garmin` from the AUR.

### Debian 12+ / Ubuntu 22.04+

Download the `.deb` from the [releases page](https://github.com/Emiliopg91/strength-coach-for-garmin/releases) and run:

```bash
sudo apt install ./strength-coach-for-garmin_<version>_amd64.deb
```

### Fedora / openSUSE

Download the `.rpm` from the [releases page](https://github.com/Emiliopg91/strength-coach-for-garmin/releases) and run:

```bash
sudo dnf install ./strength-coach-for-garmin-<version>-1.x86_64.rpm                           # Fedora
sudo zypper install --allow-unsigned-rpm ./strength-coach-for-garmin-<version>-1.x86_64.rpm   # openSUSE
```

### Other distributions

Download the `.AppImage` from the [releases page](https://github.com/Emiliopg91/strength-coach-for-garmin/releases) and run:

```bash
chmod +x Strength_Coach_for_Garmin.AppImage
./Strength_Coach_for_Garmin.AppImage
```

Requires `sudo`, `udev`, `notify-send` and `xdg-open`. Starting on boot must be enabled again if you move the file.

Tools such as [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) or [Gear Lever](https://github.com/mijorus/gearlever) can update it, downloading only what changed.

### Windows 10 / 11 (64-bit)

Download the `-setup.exe` from the [releases page](https://github.com/Emiliopg91/strength-coach-for-garmin/releases) and run it. It installs for the current user, without administrator rights.

The installer is not signed, so Windows may warn that it comes from an unknown publisher: choose **More info** and then **Run anyway**.

### From source

Requires [Rust](https://www.rust-lang.org/tools/install), [pnpm](https://pnpm.io/) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```bash
git clone https://github.com/Emiliopg91/strength-coach-for-garmin.git
cd strength-coach-for-garmin
pnpm install
pnpm tauri build
```

## Development

Built with [Tauri](https://tauri.app/): a Rust backend with a React + TypeScript frontend.

```bash
pnpm install
just run          # runs the app in dev mode
just test         # frontend and backend tests
just pgo          # PGO profile of an instrumented release run, gathered by `just publish`
just lint         # eslint, tsc and clippy
```

On Windows, use `pnpm tauri dev` and `cargo test --lib` (in `src-tauri`) instead. The TypeScript bindings and the PGO profile are only generated on Linux.

The `justfile` ([`just`](https://github.com/casey/just)) uses [`mold`](https://github.com/rui314/mold) and [`sccache`](https://github.com/mozilla/sccache).

## Acknowledgements

Strength Coach for Garmin builds on the work of these projects and services:

- **[garmin-cli](https://github.com/vicentereig/garmin-cli) (`gccli`)** by Vicente Reig Rincon de Arellano (MIT): the Garmin Connect client in `src-tauri/src/connect/client/` was vendored from version 2.2.0 and adapted.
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

- The Garmin Connect client vendored from garmin-cli (`src-tauri/src/connect/client/`) remains under the MIT license, with its copyright notice kept in the source.
- Dependencies are used under their own permissive or weak-copyleft licenses (MIT, Apache-2.0, BSD, ISC, MPL-2.0, Zlib, Unicode-3.0 and similar), all compatible with the GPL-3.0.
- Map tiles, satellite imagery and geocoding results are subject to the terms of their providers (see [Acknowledgements](#acknowledgements)).
