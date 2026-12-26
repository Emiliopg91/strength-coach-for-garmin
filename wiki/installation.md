# Installation

Packages for every release are on the [releases page](https://github.com/Emiliopg91/strength-coach-for-garmin/releases).

> [!NOTE]
> On Linux, signing in to Garmin Connect needs a Secret Service provider, such as GNOME Keyring or KWallet, to store the session.

## Arch Linux

Install `strength-coach-for-garmin` from the AUR.

The [coach](assistant.md) needs one of its optional dependencies: `claude-code`, `openai-codex` or `github-copilot-cli`.

## Debian 12+ / Ubuntu 22.04+

```bash
sudo apt install ./strength-coach-for-garmin_<version>_amd64.deb
```

## Fedora / openSUSE

```bash
sudo dnf install ./strength-coach-for-garmin-<version>-1.x86_64.rpm                           # Fedora
sudo zypper install --allow-unsigned-rpm ./strength-coach-for-garmin-<version>-1.x86_64.rpm   # openSUSE
```

## Other distributions (AppImage)

```bash
chmod +x Strength_Coach_for_Garmin.AppImage
./Strength_Coach_for_Garmin.AppImage
```

Requires `sudo`, `udev`, `notify-send` and `xdg-open`. Tools such as AppImageUpdate or Gear Lever can update it, downloading only what changed.

## Windows 10 / 11 (64-bit)

Run the `-setup.exe`. It installs for the current user, without administrator rights. The installer is not signed, so Windows may warn that it comes from an unknown publisher: choose **More info** and then **Run anyway**.

## From source

Requires Rust, pnpm and the Tauri prerequisites.

```bash
git clone https://github.com/Emiliopg91/strength-coach-for-garmin.git
cd strength-coach-for-garmin
pnpm install
pnpm tauri build
```

## USB access on Linux

To talk to the watch over USB, the app installs a udev rule, `99-strength-coach-for-garmin.rules`, for Garmin devices (USB vendor `091e`). The first time it is missing or outdated, the app asks for your password to install it with `sudo`. The rule also keeps the desktop from claiming the watch as an MTP device, so the app can use it.

---

[← Home](../README.md) · [Getting started →](getting-started.md)
