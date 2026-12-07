import { invoke } from "@tauri-apps/api/core"
import { listen, type UnlistenFn } from "@tauri-apps/api/event"
import { getCurrentWindow } from "@tauri-apps/api/window"

/**
 * The renderer's calls into the Rust side (src-tauri/src): one function per Tauri command, plus the
 * menu's command events. Commands take and return these types as JSON.
 */

/** The app's identity: `productName`, `version` and `bundle.copyright` in tauri.conf.json. */
export type AppInfo = {
  name: string
  version: string
  copyright: string
  /** "Apple Silicon", "Intel", "64-bit" or "ARM64"; empty when unknown. */
  architecture: string
}

export type SettingsSection = "general" | "about"

export type Theme = "system" | "light" | "dark"

/** App-level settings, owned by the Rust side because it needs them before any window loads. */
export type Settings = {
  checkForUpdatesAutomatically: boolean
  /** Whether the app has an update key and server; without them Settings hides the update controls. */
  updatesEnabled: boolean
  /** Whether the build has a feedback endpoint; without one the app hides Send Feedback. */
  feedbackEnabled: boolean
  theme: Theme
}

export type FeedbackCategory = "bug" | "feature" | "question" | "other"

/** What the user typed in Send Feedback; the Rust side adds the app version, OS and architecture. */
export type Feedback = {
  /** Up to 5,000 characters. */
  text: string
  category?: FeedbackCategory
  /** Only to reply to the user. */
  email?: string
}

/** How sending went: `refused` when Drover answered but didn't take it, `offline` without an answer. */
export type FeedbackResult = "sent" | "refused" | "offline"

/** A menu item's id that the renderer runs; add one string per command the menu sends. */
export type Command = never

export type MenuCommand = { command: Command }

/** What the renderer shows, so the menu can enable its commands. */
export type MenuState = {
  /** The main screen has loaded and can run commands. */
  ready: boolean
  /** A dialog is open; no command runs behind it. */
  modal: boolean
}

export const ipc = {
  app: {
    getAppInfo: () => invoke<AppInfo>("get_app_info"),
    /** Opens the Settings window on `section`, or brings it forward and switches to it. */
    openSettings: (section: SettingsSection) => invoke<void>("open_settings", { section }),
    /** Opens the Send Feedback window, or brings the open one forward with its draft. */
    openFeedback: () => invoke<void>("open_feedback"),
  },
  settings: {
    getSettings: () => invoke<Settings>("get_settings"),
    setCheckForUpdatesAutomatically: (enabled: boolean) =>
      invoke<Settings>("set_check_for_updates_automatically", { enabled }),
    /** Applies to every window at once, as `prefers-color-scheme`. */
    setTheme: (theme: Theme) => invoke<Settings>("set_theme", { theme }),
    /** Checks now and reports the outcome in native dialogs; resolves when they're closed. */
    checkForUpdates: () => invoke<void>("check_for_updates"),
  },
  feedback: {
    send: (feedback: Feedback) => invoke<FeedbackResult>("send_feedback", { feedback }),
  },
  window: {
    /** Closes the calling window; its capability needs `core:window:allow-close`. */
    close: () => getCurrentWindow().close(),
  },
  menu: {
    /** Runs `handler` for each command chosen from the menu; the main window only. */
    onCommand: (handler: (command: MenuCommand) => void): Promise<UnlistenFn> =>
      listen<MenuCommand>("menu-command", (event) => handler(event.payload)),
    setState: (state: MenuState) => invoke<void>("set_menu_state", { state }),
    /** Runs a command in the main window as if chosen from the menu, and brings that window forward. */
    dispatch: (command: MenuCommand) => invoke<void>("dispatch_menu_command", { command }),
  },
}
