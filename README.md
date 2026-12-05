<p align="center">
  <img src="branding/logo-lockup.svg" alt="Copse" width="320" />
</p>

<p align="center">
  <strong>A fast, low-memory Windows 10/11 clipboard manager built with Tauri v2, Rust, and React.</strong>
</p>

<p align="center">
  <a href="https://github.com/usernamezain/Copse/releases/latest"><img src="https://img.shields.io/github/v/release/usernamezain/Copse" alt="Latest Release" /></a>
  <a href="https://github.com/usernamezain/Copse/releases"><img src="https://img.shields.io/github/downloads/usernamezain/Copse/total" alt="Total Downloads" /></a>
  <a href="https://github.com/usernamezain/Copse/actions/workflows/release.yml"><img src="https://github.com/usernamezain/Copse/actions/workflows/release.yml/badge.svg" alt="Release Build" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2b4a1f.svg" alt="License: MIT" /></a>
  <a href="https://github.com/usernamezain/Copse/releases/latest"><img src="https://img.shields.io/badge/Platform-Windows%2010%2F11-6f9a4a.svg" alt="Platform: Windows 10/11" /></a>
</p>

<p align="center">
  <img src="branding/Copse-intro-preview.gif" alt="Copse brand intro preview" width="420" />
</p>

## Download

> **[Download Copse-Setup.exe (Windows Installer)](https://github.com/usernamezain/Copse/releases/latest/download/Copse-Setup.exe)** — one-click Windows 10/11 installer (`~2.1 MB`, always points to the latest release).

| Package | Link | Notes |
| --- | --- | --- |
| Windows Installer (NSIS) | [Copse-Setup.exe](https://github.com/usernamezain/Copse/releases/latest/download/Copse-Setup.exe) | Recommended for most users |
| Windows Installer (MSI) | [Copse-x64.msi](https://github.com/usernamezain/Copse/releases/latest/download/Copse-x64.msi) | Enterprise / per-machine deployment |
| Portable Archive | [Copse-Portable.zip](https://github.com/usernamezain/Copse/releases/latest/download/Copse-Portable.zip) | Extract and run `copse.exe` |
| SHA256 Checksums | [checksums.txt](https://github.com/usernamezain/Copse/releases/latest/download/checksums.txt) | Verify download integrity |

- [All Releases](https://github.com/usernamezain/Copse/releases)
- [Latest Release Notes](https://github.com/usernamezain/Copse/releases/latest)

## Install

### Installer (`Copse-Setup.exe` / `Copse-x64.msi`)
1. Download `Copse-Setup.exe` (or `Copse-x64.msi`).
2. Run the installer and follow the prompts.
3. Launch **Copse** from the Start Menu (it also lives in the system tray).

### Portable (`Copse-Portable.zip`)
1. Extract `Copse-Portable.zip` to any folder.
2. Run `copse.exe`.
3. Note: Even in portable mode, your database and settings are stored in `%APPDATA%\Copse`.

### Unsigned Build & SmartScreen
Copse releases are currently unsigned. Windows SmartScreen may display *"Windows protected your PC"*:
1. Click **More info**.
2. Click **Run anyway**.

### Verify Download Checksum
Compare the SHA256 hash of your download against `checksums.txt`:

```powershell
Get-FileHash -Algorithm SHA256 .\Copse-Setup.exe
```

## Features

- **Win32 Clipboard Listener**: Event-driven capture (`WM_CLIPBOARDUPDATE`) with zero polling.
- **Rich History**: Stores plain text, rich text (HTML), images (PNG + thumbnails), and copied files.
- **Persistent Pins & Safe Trash**: Pin important items across reboots; soft-delete to Trash before permanent removal.
- **Fast Global Search**: SQLite FTS5 trigram search across your entire history.
- **Two-Window Architecture**: Lean popup on hotkey (`Ctrl+Shift+V`) and an on-demand main window destroyed on close.
- **Windows Acrylic**: Native glassmorphic UI with light/dark themes and a toggle to disable Acrylic.
- **Quick Paste & Text Transforms**: Paste any of the top 9 items with `Ctrl+1`–`9`, or transform text (`Trim`, `UPPERCASE`, `lowercase`, `Title Case`, `JSON Prettify`) before pasting.

### Default Hotkey & Keyboard Shortcuts

Default global hotkey: **`Ctrl+Shift+V`** (`Win+V` is reserved by Windows).

| Key | Action |
| --- | --- |
| `Ctrl+Shift+V` | Toggle popup |
| `Up` / `Down` | Select item |
| `Left` / `Right` or `PageUp` / `PageDown` | Change page |
| `Enter` | Paste selected item |
| `Ctrl+1` – `Ctrl+9` | Quick paste item 1–9 on current page |
| `Shift+Enter` | Paste as plain text |
| `Tab` | Switch between History and Pinned |
| `P` | Pin / unpin item |
| `Delete` | Move item to Trash |
| `Esc` | Close popup |

### Settings Overview
Settings are schema-driven and cover: **General** (start with Windows, tray, language), **Hotkeys** (rebindable), **Popup** (items per page, position, close on paste), **Appearance** (theme, Acrylic on/off, animation level, font size), **Capture** (types, max size, ignored apps, pause), **Search**, **Storage**, **Privacy**, and **Data** (export, import, backup, reset).

## Performance

Measured on Windows (`windows-latest` CI, release LTO build):

| Metric | Measured | Budget |
| --- | --- | --- |
| Search across 100,000 items | **1.24 ms** | < 30 ms |
| Text capture to SQLite | **4.43 ms** | < 50 ms |
| 4K image capture (3840×2160 PNG + thumb) | **133.03 ms** | < 300 ms |
| Idle RAM (all windows hidden) | **< 60 MB** | < 60 MB |
| NSIS Installer size | **< 15 MB** | < 15 MB |

## Privacy

- **100% Local**: Copse makes no network requests at runtime and bundles all fonts locally.
- **No Content Logging**: Clipboard content is never logged, even in debug builds.
- **Password Manager Protection**: Respects `ExcludeClipboardContentFromMonitorProcessing` and `CanIncludeInClipboardHistory`.
- **Data Location**: All data is stored under `%APPDATA%\Copse`. To delete all data, quit Copse and remove `%APPDATA%\Copse`.

## Build from Source

### Prerequisites
- [Rust](https://rustup.rs/) (stable)
- [Node.js 20+](https://nodejs.org/)
- [pnpm](https://pnpm.io/) (`npm install -g pnpm`)
- Microsoft Edge WebView2 Runtime (pre-installed on Windows 10/11)

### Commands

```powershell
pnpm install
pnpm tauri dev
```

To build the release installer:

```powershell
pnpm tauri build --bundles nsis,msi
```

## Project Structure

- `src/` — React + TypeScript + Vite frontend, design tokens (`src/styles/tokens.css`), and UI components
- `src-tauri/` — Rust backend, Win32 clipboard listener, SQLite storage, and Tauri configuration
- `scripts/` — Release automation and README link verification scripts
- `.github/` — CI/CD workflows and release templates

## Contributing

1. Fork the repository and create a feature branch.
2. Run `pnpm lint`, `pnpm build`, `cargo fmt --check`, and `cargo clippy -- -D warnings`.
3. Open a pull request.

## License

Licensed under the [MIT License](LICENSE).

## Third-Party Notices

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for bundled font (Fraunces, DM Sans) and dependency licenses.
