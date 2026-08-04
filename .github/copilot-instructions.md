# Copilot instructions

## Repository context
- This is a Tauri 2 application with a React 19 frontend and a Rust backend.
- Use pnpm for frontend package management and Rust tooling for backend checks.

## Preferred implementation approach
- Keep frontend changes in the existing feature-oriented structure under [src/features](src/features).
- Prefer small, typed interfaces between the frontend and Rust commands.
- Preserve the current Zustand-based state approach unless the change clearly requires a different pattern.

## Verification expectations
- After frontend changes, verify with `pnpm build` when possible.
- After Rust changes, verify with `cargo check` in [src-tauri](src-tauri).
- When changing cross-cutting behavior, check the relevant Tauri command flow and update both sides of the contract if needed.
