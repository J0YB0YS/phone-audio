<h1 align="center">Phone Audio</h1>

<p align="center">
  <b>Hear your phone on your PC headset — music, videos, games and calls — over Bluetooth.</b><br>
  Your Windows PC becomes a Bluetooth speaker and hands‑free kit for your Android phone or iPhone.
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Download" src="https://img.shields.io/badge/Download-Windows%20installer-3DD68C?style=for-the-badge&logo=windows&logoColor=white"></a>
</p>

<p align="center">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6">
  <img alt="Android and iPhone" src="https://img.shields.io/badge/Phones-Android%20%7C%20iPhone-3DDC84">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-Tauri%202-DEA584">
  <img alt="License" src="https://img.shields.io/badge/License-MIT-blue">
</p>

<p align="center">
  <img src="docs/main.png" alt="Phone Audio with a connected Galaxy S24 Ultra" width="720">
</p>

## What it does

You're working on your PC with a headset on, and you want to listen to something on your phone —
Spotify, Instagram, a YouTube video, a game. Phone Audio connects the phone to the PC over Bluetooth and
plays **everything the phone plays** through your PC headset. Volume and play/pause still work from the phone.

It can also take your **phone calls on the PC**: you hear the caller in your headset, talk with your PC
microphone, and get a small pop‑up with the caller's name and **Accept / Decline** buttons.

Nothing has to be installed on the phone for audio. Calls work too; the optional Android companion app
only adds the incoming‑call pop‑up.

## Features

- Phone sound on any output you pick — e.g. phone on your headset while the PC's own sound stays on the speakers
- Several phones saved at once; connect one at a time or switch between them
- Phone can connect by itself: just tap the PC in the phone's Bluetooth menu
- Connects automatically when the app starts, and can start with Windows (waits next to the clock)
- Phone calls through the PC, with your choice of microphone
- Incoming‑call pop‑up on the PC for normal calls, WhatsApp, Telegram, Instagram, Signal and more —
  caller name in any language (and emoji), voice or video, Accept or Decline
- Light and fast: written in Rust, no animations, very low memory use
- English and Persian interface

<p align="center">
  <img src="docs/audio-devices.png" alt="Choosing the output and the call microphone" width="560">
  &nbsp;
  <img src="docs/incoming-call.png" alt="Incoming call pop-up with Accept and Decline" width="400">
</p>

## Install

1. Download **PhoneAudio-Setup.exe** from the [latest release](../../releases/latest) and run it.
   It installs for your user only — no admin rights needed.
2. Pair your phone with the PC once in Windows **Settings → Bluetooth & devices** (if it isn't paired already).
3. Open Phone Audio, pick the phone and press **Connect** — or tap the PC's name in the phone's Bluetooth menu.

**Incoming‑call pop‑up (Android, optional):** install **PhoneAudioLink.apk** from the same release on the phone,
open it and allow the permissions it lists (notification access and Bluetooth). It talks only to your PC over
Bluetooth and has no internet permission.

> **Windows SmartScreen:** the installer is not code‑signed yet, so Windows may say it "protected your PC".
> Click **More info → Run anyway**.

## Requirements

| | |
|---|---|
| PC | Windows 10 (version 2004 or newer) or Windows 11, with Bluetooth |
| Phone | Any Android phone or iPhone with Bluetooth |
| Companion app | Android 10 or newer (only for the incoming‑call pop‑up) |

Tested with Samsung Galaxy S24 Ultra, Galaxy Z Fold7 and iPhone 15 Pro Max.

## How it works

```
 Phone ──Bluetooth audio (A2DP)──► Windows ──► the output you chose (headset, speakers…)
   │
   ├──Bluetooth hands‑free (calls)──► Windows ──► your headset   /   PC mic ──► phone
   │
   └──Phone Audio Link app ──Bluetooth (RFCOMM)──► call pop‑up on the PC ──► Accept / Decline
```

- **Audio** uses Windows' built‑in `AudioPlaybackConnection` API, which lets the PC receive Bluetooth audio
  the same way a speaker does. To send it to a device other than the Windows default, the app uses Windows'
  *"Listen to this device"* setting on the phone's audio endpoint.
- **Calls** use the standard Bluetooth hands‑free profile; the app routes the call audio to your chosen output
  and your chosen microphone to the phone.
- **The pop‑up** comes from the Android companion app (`android/`): it watches call notifications on the phone
  and sends the caller's name and type to the PC over a Bluetooth connection between the paired devices. Accept and Decline press
  the matching button of that notification on the phone.

Everything stays between your phone and your PC — the app doesn't use the internet.

## Build from source

You need [Rust](https://rustup.rs) and [Inno Setup 6](https://jrsoftware.org/isinfo.php).

```powershell
git clone <this repository>
cd phone-audio
cargo build --release          # the app
.\build.ps1                    # app + installer (uses Inno Setup)
```

The Android companion app is a plain Gradle project in `android/` (JDK 17+, Android SDK 35).
`android/build-apk.ps1` creates your own signing key the first time; it stays on your PC and is never uploaded.

## Project layout

```
src/            Rust app: main.rs (phones, tray, calls), audio.rs (output routing), link.rs (Bluetooth link)
ui/             the window and the call pop‑up (plain HTML/CSS/JS)
android/        Phone Audio Link, the optional Android companion app (Java)
installer.iss   Windows installer script
docs/           screenshots
```

## Credits

- [Tauri](https://tauri.app) — app framework
- [windows-rs](https://github.com/microsoft/windows-rs) — Windows APIs from Rust
- [Vazirmatn](https://github.com/rastikerdar/vazirmatn) font — SIL Open Font License

## License

[MIT](LICENSE)
