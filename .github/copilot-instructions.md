# Palworld Mod Manager: notes for Copilot

## Repository context
- This is a Tauri 2 application with a React 19 frontend and a Rust backend.
- Use pnpm for frontend package management and Rust tooling for backend checks.

## Preferred implementation approach
- Keep frontend changes in the existing feature-oriented structure under [src/features](../src/features).
- Prefer small, typed interfaces between the frontend and Rust commands.
- Preserve the current Zustand-based state approach unless the change clearly requires a different pattern.
- Never delete or overwrite a user's mods, `mods.txt`, saves or game files without a backup or a
  confirmation, only write inside the Palworld install folder or the app's own data folders, and
  never run anything that came inside a downloaded mod.

## Verification expectations
- After frontend changes, verify with `pnpm build` when possible.
- After Rust changes, verify with `cargo check` in [src-tauri](../src-tauri).
- When changing cross-cutting behavior, check the relevant Tauri command flow and update both sides of the contract if needed.

## Creating issues

When you create an issue for this repo, always:

1. **Title it as a Conventional Commit**, the same form as a PR title (see below):
   `type(optional-scope): short summary in lower case`
   - Use `fix` for something broken, `feat` for something new, and `docs`, `ci`, `build`,
     `refactor`, `perf`, `test` or `chore` when one of those fits better.
   - Add a scope when one area is involved: `library`, `installer`, `nexus`, `nxm`, `settings`,
     `ui`, `backend`, `ci`.
   - Lead with the words that say what's wrong or wanted. The `claude-fix` workflow names its branch
     `claude/issue-N-<first five words of the title>`, and the PR that fixes the issue reuses the
     title, so it ends up in `CHANGELOG.md`.
   - Keep it under about 70 characters, with no full stop.
2. **Add one type label**: `bug` for `fix`, `enhancement` for `feat`, `documentation` for `docs`.
   Leave other types unlabelled. Don't add `claude-fix`; the owner adds it to hand the issue to
   Claude.
3. **Write the body** with: what happens now, what should happen, steps to reproduce (for bugs),
   and the files or screens involved if known. Never include personal data such as names, emails,
   Nexus usernames, API keys, tokens or paths with a real user name in them; use placeholders like
   `C:\Users\<user>\...` and `<nexus-api-key>`.

Good issue titles:
- `fix(installer): mods.txt loses entries on install`
- `feat(library): show each mod's installed version`
- `fix(nxm): download link ignored while the app is closed`
- `ci: stop duplicate claude-fix runs on one label`

Not: `Mods bug`, `Fix the installer`, `Make the mod list show the version of each mod`.

## PR titles and commit messages

This repo squash-merges every PR, so the PR title becomes the single commit on `main`.
release-please reads those commits to pick the next version and write `CHANGELOG.md`,
and the `PR title` check fails any PR whose title doesn't follow this form:

```
type(optional-scope): short summary in lower case
```

- `feat`: something new a user can see (minor bump, 0.1.0 → 0.2.0)
- `fix`: a bug fix (patch bump, 0.1.0 → 0.1.1)
- `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`, `revert`: no release on their own
- Add `!` after the type for a breaking change (`feat!: ...`), which bumps the major version.
- Useful scopes: `library`, `installer`, `nexus`, `nxm`, `settings`, `ui`, `backend`, `ci`.

When a PR fixes an issue whose title is already in this form, use the issue title as the PR title
and put `Closes #N` in the description.

Examples: `fix(installer): keep existing mods.txt entries on install`,
`feat(nexus): check installed mods for updates`, `ci: name claude-fix branches after the issue`.

If a PR is opened with a plain title anyway, the `PR title` workflow fixes it, so the check still
passes:
1. Free: it finds the issue the PR closes (`Closes #N`, an `Issue #N: …` title, or a
   `claude/issue-N-…` branch). If that issue's title is already in this form, the PR takes it;
   otherwise the issue's `bug`, `enhancement` or `documentation` label sets the type.
2. Only if that finds nothing, Claude suggests a title from the diff (this uses Claude usage).

So a well-titled, labelled issue plus `Closes #N` in the PR is all it takes.
