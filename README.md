# App

A desktop app for macOS, Windows and Linux, built with Tauri 2, React and TypeScript.

## Run

You need Node.js 24, Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
npm install
npm run tauri dev
```

## Test

```sh
npm test
```

## Package

```sh
npm run tauri build
```

The installers land in `src-tauri/target/release/bundle/`.

## Releases

Drover builds, signs and publishes each release, and serves the app's updates.
