<div align="center">
  <img src="assets/brand/gimferro-mark.png" width="120" alt="GimFerro logo" />
  <h1>GimFerro: Offline Game Collection Manager</h1>
  <p><b>Track a game collection across every drive with automatic capacity totals, storage limits, play sessions,<br/>
  and one-click Excel import and export. Fully offline.</b></p>

  <a href="https://github.com/nekonaru/gimferro/releases"><img src="https://img.shields.io/github/v/release/nekonaru/gimferro?style=flat-square&color=blue" alt="Release" /></a>
  <a href="https://github.com/nekonaru/gimferro/actions/workflows/ci.yml"><img src="https://github.com/nekonaru/gimferro/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri" />
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Platform" />
  <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="License" />
  <img src="https://img.shields.io/badge/Status-Active-brightgreen?style=flat-square" alt="Status" />
</div>

<br />

**English** | [Bahasa Indonesia](README.id.md)

> [!NOTE]
> GimFerro is fully offline. Your collection stays in a local SQLite file, and the only files it reads are the ones you pick yourself: Koleksi_Game.xlsx, a database backup, or a game executable.

---

## Table of Contents

- [About](#about)
- [Features](#features)
- [Requirements](#requirements)
- [Installation](#installation)
- [Usage](#usage)
- [Display Language](#display-language)
- [Data Sources](#data-sources)
- [Project Structure](#project-structure)
- [Development](#development)
- [Testing](#testing)
- [Security](#security)
- [Continuous Integration](#continuous-integration)
- [FAQ](#faq)
- [Author](#author)
- [License](#license)

---

## About

**GimFerro** manages a game collection spread across external HDDs, laptop drives and SSDs, and recalculates every total automatically. The Koleksi_Game.xlsx workbook imports in one click with a full preview, and exports back out in the same layout with live formulas. It is the Rust rewrite of the C# GimDeks app and keeps the same SQLite schema, so an existing GimDeks database can be restored without losing data.

> _"Your game shelf, without the spreadsheet."_

---

## Features

### Importing and exporting

| Feature | Description |
|---------|-------------|
| **One-click Excel import** | Reads the Koleksi_Game.xlsx layout (all sheets, dot or comma decimals) with a preview before anything is stored. |
| **Import preview** | Shows detected storages, games, skipped sheets and warnings first. |
| **Two import modes** | `Gabung` merges and skips duplicates; `Ganti Semua` replaces everything after an automatic backup. |
| **Ringkasan verification** | Per-storage counts and GB totals are compared against the Ringkasan sheet when it carries cached values. |
| **Excel export** | Writes the same layout back: one sheet per storage with live summary formulas, plus Ringkasan, Dikecualikan and Game Dieliminasi. |
| **CSV import and export** | Semicolon-separated UTF-8 CSV with a BOM, including storage name and tags. |
| **Roundtrip tested** | Export then re-import yields the same collection; covered by an automated test. |
| **Decompression guard** | Rejects oversized workbooks (50 MB file, 256 MB expanded) before unzipping them. |

### Managing the collection

| Feature | Description |
|---------|-------------|
| **Dashboard** | One card per storage: counted games, GB used, remaining space, progress bar and an over-limit badge. |
| **HDD packing suggestion** | Packs not-downloaded games into free HDD space, biggest first, without breaking a drive limit. |
| **Game list** | Searchable, filterable (status, storage, size) and sortable table with bulk selection. |
| **Bulk actions** | Move between storages, change status or delete many games at once. |
| **Game editor** | Name, version, size, status, storage, notes, reason, origin, rating, priority, weekly target, favorite and completed flags. |
| **Tags** | Comma-separated tags per game, with colors managed from the Tag tab. |
| **Duplicate detection and merge** | Finds near-identical games (case, punctuation and version tokens ignored) and merges a group into a chosen keeper, combining tags, sessions, notes and play time. |
| **Version split** | One action moves a trailing version like `v1.7` from the name into the Versi column. |
| **Excluded and eliminated** | Dedicated statuses for online, mobile or free games and for removed games; neither counts toward capacity. |
| **Favorites and rating** | Mark favorites, rate 0 to 5, set priority, and sort or filter by them. |

### Playing and tracking

| Feature | Description |
|---------|-------------|
| **Local launcher** | Stores a game's `.exe` and launches it from the list or the editor. |
| **Play sessions** | A launch starts a tracked session; it closes automatically when the process exits and the per-game totals update. |
| **Active sessions** | Running games are listed on the home page with a stop button. |
| **Mini player** | Always-on-top compact window with running sessions, a random pick and a quick launch. |
| **Weekly goal** | The home page tracks minutes played this week against your configured target. |
| **Session history** | Duration per session and total play time appear in the game editor. |
| **Installed game scan** | Scans a folder for `.exe` files and suggests matches for games without a launch path. It only reads files and never starts them. |

### Data safety and maintenance

| Feature | Description |
|---------|-------------|
| **Backup manager** | Creates, lists, prunes and restores database snapshots; a restore always backs up the current state first. |
| **Automatic backups** | Every Excel or CSV import and every restore takes a backup before touching data. |
| **Activity log** | Every edit is recorded, and any entry with a snapshot can be undone. |
| **Health report** | Finds over-limit storages, missing executables or folders, zero-size games, duplicates and stale backups, and can ignore known findings. |
| **Statistics** | Collection totals, average size, per-status counts, biggest games, and total and weekly play time. |
| **Old database support** | The schema is the same 12 migrations as GimDeks, so an existing `gimdeks.db` restores into GimFerro. |
| **Portable mode** | Put a `data` folder next to the executable and the database, backups and settings travel with it. |

### Appearance and language

| Feature | Description |
|---------|-------------|
| **Five-section navigation** | Beranda, Koleksi, Storage, Data and Pengaturan, with duplicates, tags, health and activity as tabs inside them. |
| **Command palette** | `Ctrl+K` searches commands and games; `Ctrl+1` to `Ctrl+5` switches sections. |
| **Dark and light theme** | Dark by default, flat surfaces and one lime accent, switchable in Settings. |
| **Bilingual UI** | Bahasa Indonesia (default) and English, remembered between sessions. |
| **First-run guide** | A short welcome with the next steps, dismissible and remembered. |
| **System tray** | Optional minimize to tray, with a tray menu to open the app, back up the database or quit. |

---

## Requirements

### To run (prebuilt)

| Dependency | Minimum Version | Notes |
|------------|-----------------|-------|
| **Windows** | 10 version 1809 or later, or Windows 11 | x64 |
| **WebView2 Runtime** | Evergreen | Usually already installed on Windows 10 and 11 |
| **Koleksi_Game.xlsx** | Any file in the original layout | Only needed when importing |

> [!TIP]
> If you only want to use the app, you do not need Rust or Node.js. Download the installer from the [Releases](https://github.com/nekonaru/gimferro/releases) page once a release is published.

### Never used a terminal? Start here

<details>
<summary><b>How to open a terminal on Windows</b></summary>

1. Press the **Windows** key, type `PowerShell`, then press **Enter**
2. A blue window opens. That is where you type commands
3. Every `cargo ...`, `npm ...` or `git ...` command in this guide is typed there, followed by **Enter**

</details>

### To build from source

| Dependency | Minimum Version | Notes |
|------------|-----------------|-------|
| **Windows** | 10/11 | Required to build and run |
| **Rust** | 1.85 | The workspace uses edition 2024 |
| **Node.js** | 22 | Builds the Svelte interface |
| **Git** | 2.x | To clone the repo |

---

## Installation

### Option A: Download the installer (easiest)

1. Open the [Releases](https://github.com/nekonaru/gimferro/releases) page
2. Download the Windows installer from the latest release
3. Run it and follow the prompts
4. Your data lives in `%LOCALAPPDATA%\GimFerro`

> [!IMPORTANT]
> No release has been published yet. Until the first one exists, use Option B. The installer will be unsigned, so Windows SmartScreen may warn about it; the source is public and you can build it yourself.

### Option B: Build from source (for development / to read or change the code)

#### 1. Get the project code

<details>
<summary><b>I have Git installed</b></summary>

```bash
git clone https://github.com/nekonaru/gimferro.git
cd gimferro
```

</details>

<details>
<summary><b>I don't have Git</b></summary>

1. Open https://github.com/nekonaru/gimferro in your browser
2. Click the green **`Code`** button, choose **`Download ZIP`**
3. Extract the ZIP and open the folder in a terminal

</details>

#### 2. Install dependencies and verify

```bash
npm --prefix ui install
cargo test
```

> [!IMPORTANT]
> `cargo test` must pass with zero failures before you build.

#### 3. Build and run

```bash
npm --prefix ui run build
cargo run -p gimferro
```

For live-reload development, run the Tauri CLI from the UI package:

```bash
npm --prefix ui exec tauri -- dev
```

To build the Windows installer:

```bash
npm --prefix ui exec tauri -- build
```

The optimized build ends up at `target/release/gimferro.exe`, and the installer at `target/release/bundle/nsis/`.

---

## Usage

### First launch

1. Run GimFerro. The home page starts empty.
2. Open **Data**, then the **Import** tab.
3. Click **Pilih file...** and choose your `Koleksi_Game.xlsx`.
4. Check the preview: storages, games, skipped sheets and the Ringkasan comparison rows.
5. Pick **Gabung** (keep existing games, skip duplicates) or **Ganti semua** (replace the collection).
6. Click **Import sekarang**. A backup is made automatically first.
7. Go back to **Beranda** to see every storage and its capacity.

> [!NOTE]
> Importing never edits your Excel file. Export writes a new file wherever you choose to save it.

### Everyday use

- **Beranda**: capacity per drive, collection totals, active sessions and a random pick.
- **Koleksi**: search, filter, sort, add, edit, bulk move or delete. Double-click a row to edit it.
- **Storage**: add drives, set capacity and limit, and see used and remaining space.
- **Data**: import, export, backups, the activity log and the health report.
- **Pengaturan**: language, theme, tray behavior, backup retention and font scale.
- Press `Ctrl+K` anywhere to search games or commands.

---

## Display Language

The UI is available in **Bahasa Indonesia** (default) and **English**.

1. Open **Pengaturan**
2. Under **Bahasa**, pick **Bahasa Indonesia** or **English**
3. The choice is remembered between sessions

---

## Data Sources

| Purpose | Source |
|---------|--------|
| Game collection data | Your `Koleksi_Game.xlsx` (local file, imported by you) |
| App state | SQLite database at `%LOCALAPPDATA%\GimFerro\gimferro.db` |
| Backups | `%LOCALAPPDATA%\GimFerro\backups\` |
| Settings | `%LOCALAPPDATA%\GimFerro\settings.json` |

> [!NOTE]
> GimFerro makes no network requests: no account, no telemetry, no cover downloads. In portable mode the same files live in the `data` folder next to the executable.

---

## Project Structure

```
gimferro/
├── crates/
│   ├── core/                     # models and shared rules (capacity, names, numbers)
│   ├── data/                     # SQLite schema, repositories, backups, settings
│   └── excel/                    # Excel and CSV import and export
├── src-tauri/
│   ├── icons/                    # app icons generated from the brand mark
│   ├── capabilities/             # Tauri permissions
│   ├── src/
│   │   ├── commands/             # games, storage, import/export, launcher
│   │   ├── state.rs              # shared app state
│   │   └── lib.rs                # setup, tray, window behavior
│   └── tauri.conf.json
├── ui/
│   ├── src/
│   │   ├── lib/
│   │   │   ├── components/       # modal, editor, palette, icons
│   │   │   ├── pages/            # Beranda, Koleksi, Storage, Data, Pengaturan
│   │   │   ├── api.ts            # typed command wrappers
│   │   │   ├── i18n.ts           # Indonesian and English strings
│   │   │   └── types.ts          # shared shapes
│   │   ├── app.css               # design tokens
│   │   └── App.svelte
│   └── package.json
├── assets/brand/                 # logo master and README mark
├── .github/workflows/            # CI and release
├── Cargo.toml
├── CHANGELOG.md
├── README.md                     # main documentation (English)
└── README.id.md                  # documentation (Bahasa Indonesia)
```

---

## Development

### Adding a user-facing string

1. Add the key to both dictionaries in `ui/src/lib/i18n.ts`
2. Use it as `{$t('your.key')}` in a Svelte component
3. Run `npm --prefix ui run check`

### Changing the database schema

1. Append a new migration to `crates/data/src/migrations.rs`; never edit an existing one
2. `PRAGMA user_version` is bumped automatically when the migration runs
3. Add a test in the affected repository

### Changing the Excel layout

1. Keep the read-by-pattern rule: the importer detects columns by header text, not position
2. Run the roundtrip test in `crates/excel/tests/roundtrip.rs`
3. Compare against the real workbook with `cargo run -p gimferro-excel --example inspect -- "Koleksi Game.xlsx"`

> [!WARNING]
> `target/`, `ui/dist/` and `ui/node_modules/` are generated. Never edit or commit them.

---

## Testing

Verification before every push, all must be clean:

```bash
cargo test
npm --prefix ui run check
npm --prefix ui run build
```

| Check | Requirement |
|-------|-------------|
| `cargo test` | The full workspace suite passes |
| `cargo clippy` | Zero warnings |
| `npm --prefix ui run check` | Zero TypeScript or Svelte errors |
| `npm --prefix ui run build` | Builds without errors |

Rust formatting is enforced with `cargo fmt --check`. The UI has no linter of its own; `svelte-check` is the gate.

---

## Security

GimFerro is offline by default: it makes no network requests and has no account or telemetry. The collection lives in a single SQLite file under `%LOCALAPPDATA%\GimFerro`, every import and restore is preceded by an automatic backup, and the launcher only starts an executable path you set yourself after checking that the file exists. Excel imports are bounded by a 50 MB file limit and a 256 MB decompression budget, so a malicious workbook cannot expand without limit. Dependencies come only from crates.io and npm and are pinned by `Cargo.lock` and `package-lock.json`. The installer is unsigned; verify the download source or build from source with Option B.

> [!NOTE]
> To report a vulnerability privately, use the route in [`SECURITY.md`](SECURITY.md).

---

## Continuous Integration

| Workflow | Purpose |
|----------|---------|
| `.github/workflows/ci.yml` | Format check, Clippy, workspace tests, UI type check and UI build on every push and pull request |
| `.github/workflows/release.yml` | On `v*` tags: build the Windows installer and attach it to the GitHub release |

---

## FAQ

<details><summary><b>Where is my data stored?</b></summary>

```
%LOCALAPPDATA%\GimFerro\gimferro.db
%LOCALAPPDATA%\GimFerro\settings.json
%LOCALAPPDATA%\GimFerro\backups\
```

Copy the whole folder to move everything to another PC.

</details>

<details><summary><b>Will it mess up my Excel file?</b></summary>

No. Import only reads the file, and export writes a new file wherever you choose. Your original is never edited.

</details>

<details><summary><b>Can I import my existing Koleksi_Game.xlsx?</b></summary>

Yes. Use the original layout. The importer detects sheets by content and lists anything it skipped in the preview.

</details>

<details><summary><b>Can I move my old GimDeks data?</b></summary>

Yes. GimFerro uses the same database schema. Open **Data**, then **Backup**, and restore your old `gimdeks.db`; the current database is backed up first.

</details>

<details><summary><b>Numbers show as 32,2 on screen but 32.2 in the file. Is that a bug?</b></summary>

No. The screen follows the active UI language, while the database and exported files stay invariant. The importer reads both decimal styles.

</details>

<details><summary><b>Does it need internet?</b></summary>

No. GimFerro works fully offline and makes no network requests.

</details>

<details><summary><b>Is this a full replacement for GimDeks?</b></summary>

Not yet. The collection, capacity, Excel and CSV, launcher, sessions, backups, health and activity features are here. Extras such as cover art, automation rules and the mod manager are still being ported, and the C# app stays available meanwhile.

</details>

<details><summary><b>Is GimFerro on the Windows Store?</b></summary>

No. Download the installer from GitHub Releases instead.

</details>

---

## Author

<div align="center">

| [![Nicolas Dwi Dharma](https://github.com/nekonaru.png?size=100)](https://github.com/nekonaru) |
|:---:|
| **Nicolas Dwi Dharma** |
| [github.com/nekonaru](https://github.com/nekonaru) |

</div>

---

## License

Distributed under the **MIT License**. See [`LICENSE`](LICENSE) for more information.
