# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/).

## v0.1.0

First Rust release of GimFerro: a Tauri 2 rewrite of GimDeks that keeps the same SQLite schema and the same Koleksi_Game.xlsx import and export layout.

## New features

- **Rust workspace.** Core rules, the SQLite data layer and Excel/CSV handling live in separate crates that can be tested on their own.
- **Schema parity.** The database uses the same 12 migrations as GimDeks, so an old `gimdeks.db` restores without losing data, with a backup before any upgrade.
- **Excel import.** Reads the Koleksi_Game.xlsx layout by content patterns, with a preview of storages, games, skipped sheets, warnings and Ringkasan verification.
- **Excel export.** Writes the same sheets back: per-storage sheets with live formulas, Ringkasan, Dikecualikan and Game Dieliminasi, with cached results so the file is readable before Excel recalculates.
- **CSV import and export.** Semicolon-separated UTF-8 CSV with a BOM, including storage names and tags.
- **Capacity rules.** Only downloaded or planned games count toward a drive, remaining space follows the limit (or capacity), and a drive is over its limit only when strictly above it.
- **Collection manager.** Search, filter, sort, bulk move, bulk status, bulk delete, tags, favorites, rating, priority, weekly target, duplicate detection and version split.
- **Launcher and sessions.** A game starts from its stored `.exe`, the session closes when the process exits, and per-game totals and history update.
- **Executable scan.** Finds `.exe` files under a folder and suggests matches for games without a launch path, read-only and never starting a program.
- **Backup manager.** Creates, lists, prunes and restores database snapshots; a restore always backs up the current state first.
- **Activity log.** Edits are recorded with before and after snapshots, and any entry can be undone.
- **Health report and statistics.** Finds over-limit storages, missing paths, zero-size games, duplicates and stale backups, and shows collection totals and play time.
- **Five-section interface.** Beranda, Koleksi, Storage, Data and Pengaturan, with a Ctrl+K command palette, dark theme by default and one lime accent.
- **Bilingual UI.** Bahasa Indonesia and English, remembered between sessions.
- **Tray and single instance.** Optional minimize to tray with open, backup and quit actions, and a second launch focuses the existing window.
- **Mini player.** An always-on-top compact window shows running sessions with elapsed time, a random pick and a quick launch.
- **Duplicate merge.** A duplicate group merges into a chosen keeper, combining tags, sessions, notes and play time.
- **HDD packing suggestion.** Not-downloaded games are packed into free HDD space, biggest first, without breaking a drive limit.
- **Weekly goal.** The home page tracks this week's play time against the configured target.
- **First-run guide.** A short welcome shows the next steps and stays dismissed once closed.
- **Portable mode.** A `data` folder next to the executable keeps the database, backups and settings together.
