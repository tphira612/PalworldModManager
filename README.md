<p align="center">
  <img src="docs/images/banner.svg" alt="Palworld Mod Manager" width="100%">
</p>

<p align="center">
  <a href="https://tauri.app/"><img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white"></a>
  <a href="https://react.dev/"><img alt="React 19" src="https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black"></a>
  <a href="https://www.typescriptlang.org/"><img alt="TypeScript" src="https://img.shields.io/badge/TypeScript-5-3178C6?logo=typescript&logoColor=white"></a>
  <a href="https://www.rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/Rust-backend-B7410E?logo=rust&logoColor=white"></a>
  <img alt="Platform: Windows" src="https://img.shields.io/badge/platform-Windows-0078D6?logo=windows&logoColor=white">
  <img alt="Status: work in progress" src="https://img.shields.io/badge/status-work%20in%20progress-F59E0B">
</p>

<p align="center">
  A desktop app for installing, tracking and updating Palworld mods.<br>
  Sign in to Nexus Mods, point it at your Palworld folder, and manage your whole mod library in one place.
</p>

<p align="center">
  <img width="900" alt="Palworld Mod Manager showing the installed mods dashboard" src="https://github.com/user-attachments/assets/1273c8d7-1ad8-48b8-b617-a1365e32270c" />
</p>

---

## Features

| | |
|---|---|
| **Mod library** | Point it at your Palworld install and see every mod in it, with Nexus thumbnails and enabled state. |
| **Nexus Mods sign-in** | Sign in with Nexus SSO, or paste a personal API key instead. |
| **One-click installs** | Click **Mod Manager Download** on Nexus and the `nxm://` link opens straight in the app. |
| **Knows where mods go** | Sorts `.pak` mods, LogicMods and UE4SS script mods into the right folders and keeps `mods.txt` up to date. |

## How an install works

```mermaid
flowchart LR
    A["Nexus Mods page<br/>Mod Manager Download"] -->|nxm:// link| B["Palworld Mod Manager"]
    B -->|Nexus API| C["Download the mod archive"]
    C --> D{"Classify each file"}
    D -->|.pak| E["Pal/Content/Paks/~mods"]
    D -->|LogicMods .pak| F["Pal/Content/Paks/LogicMods"]
    D -->|UE4SS .lua / .dll| G["Pal/Binaries/Win64/ue4ss/Mods"]
    G --> H["mods.txt updated"]
```

| Mod type | Installed to |
|---|---|
| Standard `.pak` mods | `Pal/Content/Paks/~mods` |
| Blueprint (LogicMods) `.pak` mods | `Pal/Content/Paks/LogicMods` |
| UE4SS Lua and DLL mods | `Pal/Binaries/Win64/ue4ss/Mods/<mod name>` |

## Getting started

1. Open the app and choose your Palworld install folder (the one that contains `Pal/`).
2. Sign in to Nexus Mods, or paste your API key from your Nexus account settings.
3. On any Palworld mod page on Nexus, click **Mod Manager Download**. The mod installs and shows up in your library.

Your API key is stored locally by the app and is never written to the repository.

## Building from source

**Requirements:** [Node.js](https://nodejs.org/), [pnpm](https://pnpm.io/) and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) (Rust and, on Windows, WebView2).

```sh
pnpm install       # install frontend dependencies
pnpm tauri dev     # run the app with hot reload
pnpm tauri build   # build an installer
```

To check the Rust backend on its own, run `cargo check` in `src-tauri/`.

### Project layout

```text
src/                 React + TypeScript frontend
  features/          library, auth, nxm links, settings
  components/        shared UI
src-tauri/src/       Rust backend
  installer/         classify and deploy mod files
  api/               Nexus Mods API client
  utils/             paths, scanning, manifest, mods.txt
```

## Contributing

Found a bug or a mod that installs to the wrong place?
[Open an issue](https://github.com/tphira612/PalworldModManager/issues/new) with the mod's Nexus link and what you expected to happen.

Pull requests are squash-merged, so PR titles follow [Conventional Commits](https://www.conventionalcommits.org/)
(for example `fix(installer): keep mods.txt entries on install`). Releases and the changelog are generated from those titles.

## Disclaimer

Palworld Mod Manager is a fan-made tool. It is not affiliated with or endorsed by Pocketpair or Nexus Mods.
Back up your game folder before installing mods.
