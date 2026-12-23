# GimFerro

## Project

| Key | Value |
|-----|-------|
| PROJECT_NAME | GimFerro |
| REPO | nekonaru/gimferro |
| AUTHOR_NAME | Nicolas Dwi Dharma |
| AUTHOR_GITHUB | nekonaru |
| PROJECT_KIND | app |
| STACK | Rust (Tauri 2, Svelte 5, TypeScript, SQLite) |
| PLATFORMS | Windows |
| MIN_OS | Windows 10 (version 1809 or later) and Windows 11, x64 |
| DEFAULT_BRANCH | main |
| LICENSE | MIT |
| UI_LANGUAGES | Bahasa Indonesia, English |
| VERIFICATION | local-and-ci |
| PIPELINE | pr |

Notes:

- Offline, single-user desktop app for managing a game collection across drives.
- This is the Rust rewrite of GimDeks. The old C# app stays available until the new one reaches parity.
- English is the source for code, comments, commits and docs; Indonesian is the translation.
- The personal `Koleksi Game.xlsx` stays local and is never committed.
- The SQLite schema must stay compatible with GimDeks (append migrations, never edit them).
