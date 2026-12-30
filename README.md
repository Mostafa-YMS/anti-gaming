# Anti Gaming

A personal app that limits games to one hour a day on a computer with Windows and Ubuntu.

## Folders

| Folder      | What it is                                                          | Made with              |
| ----------- | ------------------------------------------------------------------- | ---------------------- |
| `service`   | The background program that owns the clock and closes games         | Rust                   |
| `app`       | The window and the popups. The Rust side is in `src-tauri`          | Tauri, React, Tailwind |
| `extension` | Tells the app which site is in front, in Chrome and Firefox         | WXT, TypeScript        |
| `rules`     | The time rules. It never reads the clock or any file itself         | Rust                   |
| `storage`   | Saves the history, and the signed file both systems share           | Rust, SQLite           |
| `shared`    | Rust code that both the service and the app use                     | Rust                   |
| `spikes`    | Small tests from before the build. Nothing in the app depends on it | Mixed                  |

## Setting up a computer

1. Install [Node.js](https://nodejs.org) 22.12 or newer, and [Rust](https://rustup.rs).
2. Install what Tauri needs:
   - **Ubuntu:** `sudo apt install build-essential libwebkit2gtk-4.1-dev librsvg2-dev`
   - **Windows:** the "Desktop development with C++" part of the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
3. Run `npm install` in this folder. The first Rust command also downloads the right Rust version.

## Commands

Run these from this folder.

| Command                            | What it does                                                                      |
| ---------------------------------- | --------------------------------------------------------------------------------- |
| `npm run app`                      | Opens the app and updates it as you edit                                          |
| `npm run extension`                | Opens a browser with the extension loaded                                         |
| `cargo run -p anti-gaming-service` | Runs the service                                                                  |
| `npm run format`                   | Formats all the code                                                              |
| `npm run check`                    | Checks formatting, lint rules and types in TypeScript                             |
| `npm run check:rust`               | The same for Rust. Run `npm run build:web -w app` once first                      |
| `npm test`                         | Tests the screens with Vitest                                                     |
| `npm run test:rust`                | Tests the Rust code                                                               |
| `npm run test:browser`             | Loads the extension in Chromium. Run `npx playwright install chromium` once first |

GitHub runs the same checks on every pull request, with the Rust ones on both Windows and Ubuntu.
