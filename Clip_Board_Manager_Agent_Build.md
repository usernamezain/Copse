Clipboard Manager: Agent Build Roadmap
Working name: TBD. Use one APP_NAME constant everywhere so renaming is a single change. Target: Windows 10/11, Tauri v2. Give this document to the AI agent as the full brief, then run it one phase at a time.
1. Role
You are a senior Rust and Windows systems engineer who also writes production React UI. You are building a fast, low-memory clipboard manager. You trust measurements over assumptions, and you finish each phase completely before starting the next.
2. Context
Product: a custom Windows clipboard manager replacing the default Windows clipboard history, which is heavy on memory and limited.
Product decisions (final):
• History never auto-expires. Items stay until the user deletes them or marks them for deletion.
• Pins are supported and persist across app restarts and Windows reboots.
• History stores text, rich text (HTML), images, and copied files.
• Global search across the entire history.
• The popup shows 15 items per page and paginates beyond that.
• A full application window exposes extensive settings. The user has full control.
• GitHub Actions builds the Windows installer (.exe).
• Trash model (assumption, confirm with the user): 'mark for deletion' moves an item to Trash and it stays recoverable. 'Delete permanently' and 'Empty trash' remove it for real.
Stack: Tauri v2, Rust backend, React + TypeScript + Vite frontend, SQLite via rusqlite (bundled, FTS5), pnpm.
Two windows:
1.  Popup: small, frameless, always on top. Created at startup and hidden, shown on hotkey. Must stay lean.
2.  Main app window: created on demand (tray or popup button) and destroyed on close, so its memory is released.
3. Rules
1.  Work in the phase order below. Finish a phase, verify every 'Done when' item by running the app, commit, and report before moving on.
2.  Rust owns all state, storage, and clipboard logic. The frontend only renders and calls commands. It never touches the database or files directly.
3.  No polling for the clipboard. Use the Win32 clipboard listener only.
4.  No timers or intervals in the popup while it is hidden.
5.  Never log clipboard content, including in debug builds.
6.  Store all data under %APPDATA%/APP_NAME only.
7.  No automatic deletion of any kind unless the user enables it in settings (default off).
8.  No unwrap or expect in the capture path. If another app has the clipboard open, retry up to 5 times with 20 ms spacing, then skip that event.
9.  Ignore clipboard changes caused by the app itself (compare GetClipboardSequenceNumber around own writes).
10.  Add a dependency only if it is on the approved list, or justify it in one sentence in the phase report.
11.  Every setting is defined once in a schema, and the settings UI is generated from that schema.
12.  After each phase report: what was built, how it was verified, measured RAM and CPU, and anything deferred.
4. Constraints
Performance budgets. Measure and report them. A phase fails if its budget is exceeded.
• Idle RAM with all windows hidden: under 60 MB total across app processes
• Idle CPU: 0% (no wakeups without a clipboard or user event)
• Popup visible after hotkey: under 100 ms
• Search across 100,000 items: under 30 ms to first results
• Capture to stored: under 50 ms for text, under 300 ms for a 4K screenshot
• CI installer size: under 15 MB
Technical constraints:
• Windows only. Use the windows crate for Win32 calls.
• SQLite in WAL mode, synchronous=NORMAL, one writer thread, prepared statements.
• Pagination is keyset-based (cursor is last_used_at plus id). Never use OFFSET.
• Images are files on disk, never blobs in SQLite, and list views load thumbnails only.
• Release profile: lto = true, codegen-units = 1, opt-level = 's', strip = true, panic = 'abort'.
• Fonts are bundled locally. No network requests at runtime.
• Respect prefers-reduced-motion.
Approved dependencies: tauri v2, tauri-plugin-global-shortcut, tauri-plugin-single-instance, tauri-plugin-autostart, rusqlite (bundled), windows, blake3, image (png, jpeg), serde, serde_json, window-vibrancy, react, react-dom, vite, typescript, @tanstack/react-virtual, zustand. No animation library in the popup.
5. Design system
Source: contact-glass-ideas.html (the user's theme file).
:root{
  --cream:#eef0e6; --forest:#2b4a1f; --moss:#6f9a4a; --sage:#cfe0b8; --ink:#1d2a17;
  --glass:rgba(255,255,255,.38); --glass-edge:rgba(255,255,255,.55);
  --serif:'Fraunces',Georgia,serif; --sans:'DM Sans',system-ui,sans-serif;
}
Dark mode: base rgba(29,42,23,.55) over the acrylic window, text #e8efe0, edge rgba(255,255,255,.18), accent moss.
Rules:
• Real glass comes from Windows Acrylic or Mica applied to the window (window-vibrancy). Do not use CSS backdrop-filter on large areas.
• Background is a static gradient (cream to sage in light mode, forest to ink in dark mode). No animated blurred blobs.
• Keep these effects because they only run on hover: the specular border highlight, the pointer spotlight, the sheen on the primary button.
• Style: pill chips for filters, a segmented control with a sliding thumb for mode switches, forest primary buttons.
• Fraunces for headings, DM Sans for body, both bundled as woff2.
• Acrylic can lag while dragging or resizing on some Windows builds. The popup has a fixed size and is not draggable.
6. Architecture
Rust modules: clipboard (listener, readers, writers), db (schema, migrations, queries), search, paste (focus restore and SendInput), windows (popup, main, tray), settings, images (encode, thumbnails, paths), commands (IPC).
Data model:
CREATE TABLE items (
  id INTEGER PRIMARY KEY,
  kind TEXT NOT NULL CHECK(kind IN ('text','html','image','files')),
  hash BLOB NOT NULL UNIQUE,
  text_content TEXT,
  html_content TEXT,
  image_path TEXT, thumb_path TEXT, width INTEGER, height INTEGER,
  files_json TEXT,
  byte_size INTEGER NOT NULL,
  source_app TEXT,
  pinned INTEGER NOT NULL DEFAULT 0,
  pin_order INTEGER,
  deleted_at INTEGER,
  created_at INTEGER NOT NULL,
  last_used_at INTEGER NOT NULL,
  use_count INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_items_recent ON items(deleted_at, last_used_at DESC, id DESC);
CREATE INDEX idx_items_pinned ON items(pin_order) WHERE pinned = 1;
CREATE VIRTUAL TABLE items_fts USING fts5(
  text_content, source_app,
  content='items', content_rowid='id', tokenize='trigram'
);
Keep the FTS table in sync with triggers. Index at most the first 50,000 characters of text per item. Duplicate rule: if the hash already exists, clear deleted_at, bump last_used_at and use_count, and do not insert a second row.
IPC commands (all in Rust, all async-safe, none blocking the UI):
• list_items(tab, cursor, limit) returns items and next_cursor
• search(query, filters, cursor, limit) returns items and next_cursor
• paste_item(id, plain_text)
• toggle_pin(id), reorder_pin(id, new_order)
• trash_item(id), restore_item(id), delete_permanently(id), empty_trash()
• get_settings(), set_setting(key, value)
• get_storage_stats()
• open_main_window()
Settings schema example (the UI is generated from entries like this):
{ key: 'popup.itemsPerPage', type: 'number', default: 15, min: 5, max: 50,
  label: 'Items per page', category: 'Popup' }
Settings categories: General (start with Windows, tray, language), Hotkeys (all rebindable), Popup (items per page, position, close on paste), Appearance (theme, accent, acrylic on or off, animation level, font size), Capture (types stored, max size per item, ignored apps, pause), Search (match mode, searched fields), Storage (meter, optional limits OFF by default, image options, database location), Privacy, Data (export, import, backup, reset).
7. Roadmap
Phase 0: Scaffold
Goal: an empty app that builds locally and in CI.
• Create the Tauri v2 + React + TypeScript + Vite project with pnpm.
• Create the Rust module folders from section 6 with empty stubs.
• Add the release profile, the single-instance plugin, and a tray icon with Open and Quit.
• Add rustfmt, clippy, ESLint, and Prettier.
• Add the CI workflow from section 8.
Done when: pnpm tauri dev runs, the tray works, a second launch focuses the first instance, and CI builds an installer from a test tag.
Phase 1: Capture text and database
Goal: text copied anywhere ends up in SQLite, with near-zero idle cost.
• Initialize the database with migrations tracked by user_version.
• Run a message-only window on its own thread, registered with AddClipboardFormatListener. Handle WM_CLIPBOARDUPDATE.
• Read CF_UNICODETEXT with the retry rule from section 3.
• Skip content when the clipboard carries the registered formats ExcludeClipboardContentFromMonitorProcessing or CanIncludeInClipboardHistory set to 0. Password managers set these.
• Record the source app executable name (GetClipboardOwner, then process name).
• Hash with blake3, apply the duplicate rule, skip empty or whitespace-only text, ignore own writes.
Done when: 200 copies including 20 duplicates give the correct row count, a password manager copy is not stored, idle CPU is 0%, and RAM is under 25 MB.
Phase 2: Popup, hotkey, paste
Goal: open the popup, pick an item, and it pastes into the previous app.
• Popup window: frameless, transparent, always on top, hidden from the taskbar, about 420 x 560, created hidden at startup.
• Global shortcut, default Ctrl+Shift+V. Win+V is reserved by Windows, so do not use it.
• Before showing the popup, store the foreground window handle. Position the popup near the cursor, clamped to the monitor work area, DPI-aware and multi-monitor-aware.
• List 15 items per page with keyset pagination and a page indicator such as 2 / 14.
• Keys: Up and Down select, Left and Right (or PageUp and PageDown) change page, Enter pastes, Shift+Enter pastes as plain text, Esc closes. The popup also closes on blur.
• Paste flow: write the item to the clipboard (mark it as a self write), hide the popup, SetForegroundWindow on the stored handle, release held modifier keys, then SendInput Ctrl+V.
• Previews show up to 3 lines with a character count.
Done when: pasting works in Notepad, VS Code, Chrome, Word, and Discord, and hotkey-to-first-paint is under 100 ms.
Phase 3: Pins and Trash
Goal: pin items and delete safely.
• Pin and unpin. The popup has two tabs, History and Pinned, switched with Tab. Pinned order is set by pin_order.
• Trash is a soft delete using deleted_at. Trashed items disappear from History and search. Keys in the popup: P pins, Delete moves to Trash.
• Restore, Delete permanently (removes the row and any image files), Empty trash with a confirmation.
• No expiry logic anywhere.
Done when: pins survive an app restart and a Windows reboot, trashed items are hidden everywhere, and permanent delete removes the files from disk.
Phase 4: Images
Goal: copied images are stored and pasteable, without memory growth.
• Read CF_DIBV5 or CF_DIB, and the registered PNG format when present.
• Hash the pixel data with blake3. Save the original as PNG under %APPDATA%/APP_NAME/images/aa/hash.png and a 256 px thumbnail next to it.
• The database stores only the paths, dimensions, and byte size.
• Maximum image size defaults to 25 MB (a setting). Larger images are skipped.
• Paste back by loading the file and setting the clipboard formats.
• The popup loads thumbnails lazily through a custom protocol or the asset protocol. Full images are never loaded for list views.
Done when: a screenshot appears in History and pastes into Paint and Discord, and RAM stays flat after 200 images are stored.
Phase 5: Rich text and files
Goal: keep formatting and copied files.
• Rich text: read the 'HTML Format' clipboard format, store html_content and the plain text. Paste restores both formats. Shift+Enter pastes plain text only.
• Files: read CF_HDROP, store the paths as JSON, paste by restoring CF_HDROP. Do not copy file contents. Mark entries whose files no longer exist.
Done when: formatted text from Word or a web page pastes with formatting, and copied files paste into Explorer.
Phase 6: Global search
Goal: fast search over the entire history.
• FTS5 with the trigram tokenizer for substring matching. Trigram needs at least 3 characters, so for 1 or 2 characters fall back to a prefix match on the most recent 2,000 items.
• Search runs in Rust, is debounced by about 100 ms in the UI, and returns keyset-paginated results (15 per page in the popup).
• Highlight matches. Filters: type, pinned, source app, date range.
• Trashed items are excluded unless the Trash view is open.
Done when: searching a 100,000-item seeded database returns first results in under 30 ms, and mid-word searches work.
Phase 7: Main window and settings
Goal: the full app window with full control.
• Created on demand and destroyed on close. Opens from the tray, the popup, or a hotkey.
• Views: History (virtualized list with @tanstack/react-virtual, not pages), Pinned, Trash, Settings, Storage.
• Settings UI generated from the schema in section 6. Settings persist in AppData, apply live without restart, and each has a reset-to-default.
• Rebindable hotkeys with conflict detection.
• Storage view: total size, item count, image size, and optional limits (off by default).
• Export, import, and backup of the database and images.
Done when: changing items per page, hotkey, theme, and ignored apps takes effect immediately, and RAM returns to the idle budget after the window closes.
Phase 8: Theme and polish
Goal: apply the design system from section 5.
• Apply Acrylic or Mica through window-vibrancy with a setting to turn it off.
• Light and dark themes with tokens. Bundled fonts. Static gradient background.
• Hover effects only (specular border, spotlight, sheen). Respect prefers-reduced-motion.
• Empty states, keyboard focus styles, and accessible labels.
Done when: the popup and main window match the theme file, idle GPU usage is negligible, and nothing animates while hidden.
Phase 9: Privacy controls
Goal: safe by default, controllable by the user.
• Ignored apps list (by executable name) in settings.
• Pause capture toggle, shown in the tray icon state.
• Clear all history with confirmation.
• Optional 'mask preview' for items that look like secrets (default off). Detection only masks the preview. It never deletes anything.
Done when: copies from an ignored app are not stored, paused capture stores nothing, and the tray shows the paused state.
Phase 10: Performance pass
Goal: prove the budgets.
• Add a dev-only seed command that creates 100,000 text items and 5,000 images.
• Measure and report: idle RAM, idle CPU, popup open latency, search latency, capture latency, installer size.
• Fix anything over budget. Report before and after numbers.
Done when: every budget in section 4 is met and the numbers are in the report.
Phase 11: Release
Goal: a shippable installer.
• Autostart plugin wired to the General setting.
• App icon, installer metadata, version bump, README with install and usage.
• Tag a release so CI publishes the NSIS installer as a draft GitHub Release.
• Note in the README that unsigned builds show a SmartScreen warning. Code signing is a later step.
Done when: a clean Windows machine installs it, runs it, and it starts with Windows.
8. GitHub Actions
Builds a Windows NSIS installer when a version tag is pushed. Verify current action versions when creating the file.
name: release
on:
  push:
    tags: ['v*']
jobs:
  build:
    runs-on: windows-latest
    permissions:
      contents: write
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
        with:
          version: 9
      - uses: actions/setup-node@v4
        with:
          node-version: 20
          cache: pnpm
      - uses: dtolnay/rust-toolchain@stable
      - uses: swatinem/rust-cache@v2
        with:
          workspaces: './src-tauri -> target'
      - run: pnpm install --frozen-lockfile
      - uses: tauri-apps/tauri-action@v0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          tagName: ${{ github.ref_name }}
          releaseName: 'v__VERSION__'
          releaseDraft: true
          args: --bundles nsis
Also add a second workflow that runs on every push: cargo clippy, cargo test, and pnpm build.
9. Examples
Good command: list_items(tab: 'history', cursor: { last_used_at: 1766000000, id: 4821 }, limit: 15) returns 15 rows older than the cursor, using the idx_items_recent index.
Bad command: loading all rows and slicing in JavaScript, or using LIMIT 15 OFFSET 300.
Good capture handling: on WM_CLIPBOARDUPDATE, read, hash, upsert, and return. No timers and no allocations beyond the item.
Bad capture handling: a 500 ms timer that reads the clipboard and compares strings.
Phase report format:
Phase 2 complete
Built: popup window, hotkey, paged list, paste flow
Verified: pasted into Notepad, VS Code, Chrome, Word, Discord
Measured: idle RAM 41 MB, idle CPU 0%, hotkey to paint 64 ms
Deferred: none
Commit message style: feat(popup): keyset-paginated list with page indicator.
10. Later (not in v1)
Snippets and templates, tags and collections, quick paste with Ctrl+1 to 9, OCR on images using the built-in Windows OCR engine, text transforms (trim, case, JSON prettify), optional encrypted database, auto-updater, code signing, opt-in Win+V takeover.