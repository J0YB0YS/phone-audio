<h1 align="center">Phone Audio</h1>

<p align="center">
  Hear your phone on your PC headset over Bluetooth. Music, videos, games and calls.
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

You're on your PC with a headset on and want to listen to something on your phone. Phone Audio turns your PC into a Bluetooth speaker for the phone, so Spotify, Instagram, YouTube or a game all play in your headset. Volume and play/pause still work from the phone.

It can take your phone calls too. You hear the caller in your headset, talk through your PC mic, and get a small pop-up with the caller's name and Accept and Decline buttons.

Works with Android phones and iPhone, and nothing needs to be installed on the phone. The Android companion app is optional and only adds the call pop-up.

## Features

- Pick where the phone's sound plays, like your headset, while the PC's own sound stays on your speakers
- Save several phones and switch between them, or let only one connect at a time
- Tap the PC in the phone's Bluetooth menu and it connects by itself
- Connects when the app opens, and can start with Windows next to the clock
- Phone calls through the PC with the mic you choose
- Call pop-up for normal calls, WhatsApp, Telegram, Instagram, Signal and more, with the caller's name in any language (emoji too)
- Written in Rust, no animations, very low memory use
- English and Persian interface

<p align="center">
  <img src="docs/audio-devices.png" alt="Choosing the output and the call microphone" width="560">
  &nbsp;
  <img src="docs/incoming-call.png" alt="Incoming call pop-up with Accept and Decline" width="400">
</p>

## Install

1. Download `PhoneAudio-Setup.exe` from the [latest release](../../releases/latest) and run it. It installs for your user only, so no admin rights are needed.
2. Pair the phone with your PC once in Settings > Bluetooth & devices, if it isn't paired already.
3. Open Phone Audio, pick the phone and press Connect. Or just tap your PC's name in the phone's Bluetooth menu.

Want the call pop-up on Android? Install `PhoneAudioLink.apk` from the same release, open it and allow what it asks for (notification access and Bluetooth). It only talks to your PC and has no internet permission.

The installer isn't code-signed yet, so Windows SmartScreen might warn you. Click More info, then Run anyway.

## Requirements

- Windows 10 (version 2004 or newer) or Windows 11, with Bluetooth
- Any Android phone or iPhone with Bluetooth
- Android 10 or newer for the companion app

Tested on a Galaxy S24 Ultra, a Galaxy Z Fold7 and an iPhone 15 Pro Max.

## How it works

```
Phone --Bluetooth audio (A2DP)--> Windows --> the output you picked
  |
  +--Bluetooth hands-free (calls)--> Windows --> your headset, and PC mic --> phone
  |
  +--Phone Audio Link app --Bluetooth (RFCOMM)--> call pop-up --> Accept / Decline
```

Audio uses the `AudioPlaybackConnection` API that's built into Windows, which lets the PC receive Bluetooth audio the way a speaker does. To play it on a device other than the Windows default, the app uses Windows' "Listen to this device" setting.

Calls use the normal Bluetooth hands-free profile. The app sends the call audio to your output and your mic to the phone.

The pop-up comes from the companion app in `android/`. It reads call notifications on the phone and sends the caller's name and call type to the PC over Bluetooth. Accept and Decline press the same buttons on the phone's notification.

Everything stays between your phone and your PC. The app doesn't use the internet at all.

## Build from source

You'll need [Rust](https://rustup.rs) and [Inno Setup 6](https://jrsoftware.org/isinfo.php).

```powershell
git clone https://github.com/J0YB0YS/phone-audio
cd phone-audio
cargo build --release    # just the app
.\build.ps1              # app + installer
```

The companion app in `android/` is a regular Gradle project (JDK 17+, Android SDK 35). `android/build-apk.ps1` makes your own signing key the first time you run it. That key stays on your PC.

## Credits

- [Tauri](https://tauri.app)
- [windows-rs](https://github.com/microsoft/windows-rs)
- [Vazirmatn](https://github.com/rastikerdar/vazirmatn) font (SIL Open Font License)

## License

[MIT](LICENSE)
