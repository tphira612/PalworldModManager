# AGENTS.md

## Project overview
This repository is a desktop app built with Tauri 2, React 19, TypeScript, and a Rust backend. The frontend lives under [src](src) and the backend lives under [src-tauri/src](src-tauri/src).

## Working conventions
- Keep changes scoped and consistent with the existing structure.
- Frontend features should stay under [src/features](src/features) or nearby shared folders such as [src/components](src/components) and [src/utils](src/utils).
- Shared app state is currently handled with Zustand in [src/state.ts](src/state.ts). Prefer extending that pattern rather than introducing a new state layer for small features.
- When the UI needs backend functionality, use Tauri’s invoke bridge from TypeScript and expose the Rust command from the appropriate module in [src-tauri/src](src-tauri/src).
- For Rust changes, keep the module layout aligned with the existing domain split under [src-tauri/src](src-tauri/src), especially [src-tauri/src/installer](src-tauri/src/installer), [src-tauri/src/api](src-tauri/src/api), and [src-tauri/src/utils](src-tauri/src/utils).

## Common commands
- Install frontend dependencies: `pnpm install`
- Run the app in development: `pnpm tauri dev`
- Build the frontend bundle: `pnpm build`
- Check the Rust backend: `cargo check` from [src-tauri](src-tauri)

## Project-specific notes
- The repository uses pnpm rather than npm.
- The frontend and backend are intentionally separated; prefer a small, typed contract between them instead of bypassing the Tauri bridge.
- This project does not currently appear to have a dedicated automated test suite, so verification with the relevant build checks is especially important.

## References
- [README.md](README.md)
- [package.json](package.json)
- [src-tauri/Cargo.toml](src-tauri/Cargo.toml)
