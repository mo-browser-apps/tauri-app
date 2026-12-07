# Working in This App

A Tauri 2 desktop app: a React 19, TypeScript and Vite renderer over a Rust backend. Drover builds, signs, hosts and updates its releases.

## Commands

- `npm run tauri dev` runs the app.
- `npm test` runs the renderer tests (Vitest, jsdom, Tauri API mocks). They must pass headless on macOS, Windows and Linux.
- `npm run build` typechecks and builds the renderer.
- `npm run tauri build` packages the app into `src-tauri/target/release/bundle/`.
- `npx shadcn@latest add <component>` adds a UI component to `src/components/ui/`.
- `npm run tauri icon <png>` regenerates `src-tauri/icons/`.

## Layout

- `src/components/home/home-app.tsx` is the main window.
- `src/components/settings/` is the Settings window, routed by `#/settings/<section>`.
- `src/components/feedback/feedback-app.tsx` is the Send Feedback window, at `#/feedback`.
- `src/components/ui/` holds shadcn components (style `base-nova`). Add and update them with the shadcn CLI.
- `src/lib/ipc.ts` is the only module that talks to Rust: commands through `invoke`, events through `listen`.
- `src-tauri/src/lib.rs` holds the commands and startup; `settings.rs`, `updates.rs`, `feedback.rs`, `menu.rs` and `navigation.rs` hold the rest.
- `src-tauri/tauri.conf.json` holds the name, version, windows and updater config.
- `test/` holds the tests.

## Rules

- The app's name lives only in `tauri.conf.json`: `productName`, `identifier` and the main window's `title`. Code reads it at runtime.
- To add a command, write a `#[tauri::command]`, register it in `generate_handler!` and expose it in `ipc.ts` in camelCase.
- The app's own commands need no capability. Capabilities are per window label: `src-tauri/capabilities/default.json` covers the main and Settings windows, `feedback.json` the Send Feedback window. Add a plugin permission only to the capability of the window that calls that plugin.
- Links open in the default browser (`navigation.rs`). App windows never leave the app.
- Create windows from async commands or spawned tasks. A synchronous command that creates a window can deadlock on Windows.
- The theme is set with `AppHandle::set_theme`. CSS follows `prefers-color-scheme`.
- On macOS the main and Settings windows overlay the titlebar on a 48px toolbar. Empty toolbar space carries `data-tauri-drag-region`. Send Feedback keeps the native titlebar.

## Releases and Updates

- Drover adds its release workflow and release script when it creates the app. Don't edit them.
- A release runs `npm ci`, `npm test`, then `npx tauri build --target <target> --config <file>`.
- `bundle.targets` lists only what Drover ships: the macOS app and dmg, the NSIS installer and the AppImage. Don't add `msi`: WiX fails on non-Latin names.
- That config sets `version`, `bundle.createUpdaterArtifacts` and `plugins.updater.endpoints`. Keep `version` in `tauri.conf.json` a plain `x.y.z`.
- Updates turn on only when `plugins.updater.pubkey` and `plugins.updater.endpoints` are both set; until then Check for Updates and the automatic-check setting stay hidden. Drover writes the public key when it creates the app.
- Send Feedback turns on only in a build made with `DROVER_FEEDBACK_URL` and `DROVER_FEEDBACK_KEY` set; until then its menu item and About button stay hidden. Drover's release workflow sets both when the app takes feedback.
- The release build gets the private key in `TAURI_SIGNING_PRIVATE_KEY`. Never commit a key.
