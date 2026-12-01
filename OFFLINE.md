# Bloom: offline fork

This fork of [little-systems/bloom](https://github.com/little-systems/bloom) makes **no network requests except the optional weather**, and the weather never uses your location: it only uses a city you type yourself.

## What was removed

| Feature | What it contacted | Change |
| --- | --- | --- |
| Automatic location | `ipapi.co`, `http://ip-api.com` (unencrypted HTTP) | Removed. No default city either: without a city set, no weather request is made. |
| Announcements | `bloom.sehaz.space/announcements.json` | Removed. No announcement is ever shown. |
| Auto-updater | `github.com/.../latest.json` and installer downloads | Plugin removed (`tauri-plugin-updater`). "Check for updates" always reports up to date. |
| Fonts | `fonts.googleapis.com`, `fonts.gstatic.com` | Inter is bundled locally (`@fontsource/inter`). |

## What still uses the network: weather (optional)

- `geocoding-api.open-meteo.com`: only when you type a city in Settings → Notch → Weather, to turn the name into coordinates.
- `api.open-meteo.com`: the forecast for those coordinates.

Open-Meteo sees your IP address, as with any web request, but Bloom never asks for or sends your location. Turn weather off in Settings and nothing leaves your computer.

The webview's Content Security Policy (`src-tauri/tauri.conf.json`) only allows the app itself, Tauri's local IPC channel and those two Open-Meteo hosts. Even if some code tried to reach another host, the webview would block it.

## What still runs, all locally

- **Keyboard hook** (`WH_KEYBOARD_LL`): only reacts to Win + 1-9 for the dock and stores nothing.
- **AI agent alerts** (optional, off by default): hooks for Claude Code, Codex and OpenCode post the session state to `127.0.0.1` with a random token. They send the project folder name, never your code.
- **Links in the UI**, such as the author's GitHub in Settings → About, open in your browser only when you click them.

## One thing to know

If WebView2 is not installed, the Windows installer downloads it from Microsoft (`webviewInstallMode: embedBootstrapper`). Windows 10 and 11 normally already have it.

## Building on Windows

Requirements: [Rust](https://rustup.rs), [Bun](https://bun.sh), and the Visual Studio C++ Build Tools.

```powershell
bun install
bun run tauri build
```

The installer is created in `src-tauri\target\release\bundle\nsis\`.

To update, pull the upstream changes into the fork, resolve any conflicts in the files listed above, and rebuild.
