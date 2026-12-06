# Copse — Project Context & Handoff

- **Repository**: `https://github.com/usernamezain/Copse`
- **Current Version / Tag**: `v0.3.3` (`https://github.com/usernamezain/Copse/releases/tag/v0.3.3`)
- **Latest Release Commit**: `b89c908` (plus this `context.md` update)
- **Target**: Windows 10/11, Tauri v2, Rust backend, React + TypeScript + Vite frontend (`pnpm`)
- **Publisher / Author**: `Zain Ali Mughal` (unsigned builds still trigger SmartScreen until Authenticode-signed)

## Status Summary (Phases 0–11 + v0.2.0 – v0.3.3 Complete)

- **Phase 0 & Design Foundation**: Tauri v2 + React + TS + Vite scaffold, `tokens.css` (light/dark, `Fraunces` & `DM Sans` self-hosted `.woff2`), core & derived UI components, dev-only `/design` route.
- **Phase 1 (Capture & DB)**: SQLite (`rusqlite` bundled, WAL, `synchronous=NORMAL`, `user_version` migrations, FTS5 trigram with 50k char cap), single writer thread, Win32 `HWND_MESSAGE` `WM_CLIPBOARDUPDATE` listener, password-manager exclusion, `blake3` deduplication, rotating log at `%APPDATA%\Copse\logs\copse.log`.
- **Phase 2 (Popup & Paste)**: Frameless transparent `popup` (420×560, hidden at startup), `Ctrl+Shift+V` global hotkey, cursor-clamped multi-monitor positioning, keyset-paginated 15/page list, `SendInput` `Ctrl+V` paste + plain-text `Shift+Enter`, `Ctrl+1..9` quick paste.
- **Phase 3 (Pins & Trash)**: Persistent `pinned` + `pin_order`, soft-delete `deleted_at` Trash, `History`/`Pinned` tabs (`Tab` key), `P` to pin, `Delete` to trash, `Restore`, `Delete permanently` (removes files), `Empty Trash`.
- **Phase 4 (Images)**: `PNG`/`CF_DIBV5`/`CF_DIB` capture, 25 MB cap, `%APPDATA%\Copse\images\<aa>\<hash>.png` + 256 px thumbnails, Tauri `assetProtocol` (`$DATA/Copse/images/**` + runtime `allow_directory`), lazy thumbnails in UI.
- **Phase 5 (Rich Text & Files)**: `HTML Format` capture & dual-format paste (`Shift+Enter` pastes plain text), `CF_HDROP` capture & paste with missing-file detection.
- **Phase 6 (Global Search)**: Rust `search_items` (FTS5 trigram for 3+ chars, recent-2000 `LIKE` fallback for 1–2 chars, filters, trash exclusion), 100 ms debounced UI + match highlighting.
- **Phase 7 (Main Window & Settings)**: On-demand `main` window (created on open, destroyed on close), `@tanstack/react-virtual` lists, schema-driven `SettingsStore` (`%APPDATA%\Copse\settings.json`) with live apply & hotkey conflict detection, `Storage` stats & `export_backup`.
- **Phase 8 & Branding**: Hidden-window animation pause, ARIA roles, `Copse Grove` SVG logo + `Fraunces` outlined wordmark, `timeline.json`, `BrandIntro.tsx` (1.6 s Web Animations API intro), 27 animated 24 px icons, `pnpm tauri icon` set, fixed `branding/render/render.py` RGB `0..255` scaling for `Copse-intro-preview.{gif,mp4,webm}`.
- **Phase 9 (Privacy)**: `capture.ignoredApps` executable filtering, `capture.paused` toggle synced with tray (`Pause Capture` / `Resume Capture` + `"Copse (Paused)"`), `clear_all_history`, `privacy.maskSecrets` + `privacy.maskCustomPatterns`.
- **Phase 10 (Performance Pass)**: `K32EmptyWorkingSet` idle trim (`trim_idle_working_set`), dev-only `seed_test_data` (100k text + 5k image), release benchmarks in `perf-smoke`.
- **Phase 11 & v0.2.0 – v0.3.3**:
  - `tauri-plugin-autostart`, 6 px glassmorphic scrollbar, `README.md` with logo lockup, intro GIF, and direct `Copse-Setup.exe` link.
  - Strict Storage limits (`storage.enableLimits`, `maxItems`, `maxSizeMb`, `warnAtPercent`, `autoDeleteDays`, `includeTrash`) + popup Storage Limit Alert banner & 1-click quick-clear (`Empty Trash`, `Trim Oldest 50%`, `Purge Unpinned`).
  - Text transforms (`Trim`, `UPPERCASE`, `lowercase`, `Title Case`, `JSON Prettify`) with inline `Copied (...)` / error feedback, hex/RGB/HSL color swatches, URL domain badges (`src/utils/preview.ts`), and On/Off toggles in `Settings → Appearance` (`appearance.showTransforms`, `appearance.showSmartPreviews`).
  - In-app GitHub Releases update checker (`src-tauri/src/updater.rs`, `check_for_updates`, `open_external_url` launching the default browser).
  - Intentionally omitted Windows OCR to keep the installer ~2 MB (~8 MB installed) with zero UI/GPU overhead.

## Measured CI Benchmarks (`windows-latest`, Release LTO)

- **100,000-item FTS5 search**: `1.24 ms` (budget `< 30 ms`)
- **Text capture to SQLite**: `4.43 ms` (budget `< 50 ms`)
- **4K image capture (3840×2160 PNG + thumb)**: `133.03 ms` (budget `< 300 ms`)
- **Idle RAM (all windows hidden)**: `< 60 MB` (down from `134.79 MB`)
- **NSIS Installer size**: `~2.1 MB` (budget `< 15 MB`)

## Environment & Workflow Notes

- Local machine has no MSVC `link.exe` / working MinGW `libgcc_eh`, so Rust compilation, `cargo clippy`, `cargo test`, `e2e`, and `perf-smoke` run on GitHub Actions (`ci.yml` / `release.yml`).
- Frontend checks (`pnpm lint`, `pnpm build`) and `cargo fmt` run locally.
- Release command: `pnpm release patch|minor|major` (bumps `package.json`, `Cargo.toml`, `tauri.conf.json`, updates `CHANGELOG.md`, commits, tags, pushes).

## Future Ideas

- Snippets & templates, tags & collections, optional encrypted DB, Authenticode code signing (eliminates SmartScreen prompt), opt-in `Win+V` takeover.
