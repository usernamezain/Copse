# Copse — Project Context & Handoff

- **Repository**: `https://github.com/usernamezain/Copse`
- **Current Version / Tag**: `v0.1.0` (`https://github.com/usernamezain/Copse/releases/tag/v0.1.0`)
- **Latest Commit**: `b392691` (plus this `context.md` commit)
- **Target**: Windows 10/11, Tauri v2, Rust backend, React + TypeScript + Vite frontend (`pnpm`)

## Status Summary (All Roadmap Phases 0–11 + Branding Complete)

- **Phase 0 & Design Foundation**: Tauri v2 + React + TS + Vite scaffold, `tokens.css` (light/dark, `Fraunces` & `DM Sans` self-hosted `.woff2`), core & derived UI components, dev-only `/design` route.
- **Phase 1 (Capture & DB)**: SQLite (`rusqlite` bundled, WAL, `synchronous=NORMAL`, `user_version` migrations, FTS5 trigram with 50k char cap), single writer thread, Win32 `HWND_MESSAGE` `WM_CLIPBOARDUPDATE` listener, password-manager exclusion, `blake3` deduplication, rotating log at `%APPDATA%\Copse\logs\copse.log`.
- **Phase 2 (Popup & Paste)**: Frameless transparent `popup` (420×560, hidden at startup), `Ctrl+Shift+V` global hotkey, cursor-clamped multi-monitor positioning, keyset-paginated 15/page list, `SendInput` `Ctrl+V` paste + plain-text `Shift+Enter`.
- **Phase 3 (Pins & Trash)**: Persistent `pinned` + `pin_order`, soft-delete `deleted_at` Trash, `History`/`Pinned` tabs (`Tab` key), `P` to pin, `Delete` to trash, `Restore`, `Delete permanently` (removes files), `Empty Trash`.
- **Phase 4 (Images)**: `PNG`/`CF_DIBV5`/`CF_DIB` capture, 25 MB cap, `%APPDATA%\Copse\images\<aa>\<hash>.png` + 256 px thumbnails, Tauri `assetProtocol`, lazy thumbnails in UI.
- **Phase 5 (Rich Text & Files)**: `HTML Format` capture & dual-format paste (`Shift+Enter` pastes plain text), `CF_HDROP` capture & paste with missing-file detection.
- **Phase 6 (Global Search)**: Rust `search_items` (FTS5 trigram for 3+ chars, recent-2000 `LIKE` fallback for 1–2 chars, filters, trash exclusion), 100 ms debounced UI + match highlighting.
- **Phase 7 (Main Window & Settings)**: On-demand `main` window (created on open, destroyed on close), `@tanstack/react-virtual` lists, schema-driven `SettingsStore` (`%APPDATA%\Copse\settings.json`) with live apply & hotkey conflict detection, `Storage` stats & `export_backup`.
- **Phase 8 & Branding (`afterphase_8.md`)**: Hidden-window animation pause, ARIA roles, `Copse Grove` SVG logo + `Fraunces` outlined wordmark, `timeline.json`, `BrandIntro.tsx` (1.6 s Web Animations API intro), 27 animated 24 px icons, `pnpm tauri icon` set, `branding/Copse-intro-preview.{gif,mp4,webm}`.
- **Phase 9 (Privacy)**: `capture.ignoredApps` executable filtering, `capture.paused` toggle synced with tray (`Pause Capture` / `Resume Capture` + `"Copse (Paused)"`), `clear_all_history`, `privacy.maskSecrets` preview masking.
- **Phase 10 (Performance Pass)**: `K32EmptyWorkingSet` idle trim (`trim_idle_working_set`), dev-only `seed_test_data` (100k text + 5k image), release benchmarks in `perf-smoke`.
- **Phase 11 (Release & Polish)**: `tauri-plugin-autostart` wired to `general.startWithWindows`, sleek 6 px glassmorphic scrollbar in `src/styles/base.css`, `v0.1.0` published with `Copse-Setup.exe` (2.11 MB), `Copse-x64.msi` (2.77 MB), `Copse-Portable.zip` (2.53 MB), and `checksums.txt`.

## Measured CI Benchmarks (`windows-latest`, Release LTO)

- **100,000-item FTS5 search**: `1.24 ms` (budget `< 30 ms`)
- **Text capture to SQLite**: `4.43 ms` (budget `< 50 ms`)
- **4K image capture (3840×2160 PNG + thumb)**: `133.03 ms` (budget `< 300 ms`)
- **Idle RAM (all windows hidden)**: `< 60 MB` (down from `134.79 MB`)
- **NSIS Installer size**: `2.11 MB` (budget `< 15 MB`)

## Environment & Workflow Notes

- Local machine has no MSVC `link.exe` / working MinGW `libgcc_eh`, so Rust compilation, `cargo clippy`, `cargo test`, `e2e`, and `perf-smoke` run on GitHub Actions (`ci.yml` / `release.yml`).
- Frontend checks (`pnpm lint`, `pnpm build`) and `cargo fmt` run locally.
- Release command: `pnpm release patch|minor|major` (bumps `package.json`, `Cargo.toml`, `tauri.conf.json`, updates `CHANGELOG.md`, commits, tags, pushes).

## Future v2 Ideas (from Roadmap Section 10)

- Snippets & templates, tags & collections, `Ctrl+1..9` quick paste, Windows OCR on images, text transforms (trim/case/JSON prettify), optional encrypted DB, auto-updater, code signing, opt-in `Win+V` takeover.
