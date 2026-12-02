# Palworld Mod Manager

WIP Mod Manager for Palworld to track, update, and manage mods


<img width="3062" height="2034" alt="Screenshot 2026-08-04 081429" src="https://github.com/user-attachments/assets/1273c8d7-1ad8-48b8-b617-a1365e32270c" />

## Features

- Pick your Palworld install folder and see the mods installed there
- Sign in to Nexus Mods (SSO) or paste an API key
- Install mods from Nexus "Mod Manager Download" (`nxm://`) links

## Built with

[Tauri 2](https://tauri.app/), React 19, TypeScript and Rust.

## Development

You need [Node.js](https://nodejs.org/), [pnpm](https://pnpm.io/) and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) (Rust and, on Windows, WebView2).

```sh
pnpm install       # install frontend dependencies
pnpm tauri dev     # run the app with hot reload
pnpm tauri build   # build an installer
```

To check the Rust backend on its own, run `cargo check` in `src-tauri/`.
