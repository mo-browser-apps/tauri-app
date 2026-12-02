export const isMac = navigator.userAgent.includes("Mac")

/** The shortcut modifier as shown in hints: ⌘ on macOS, Ctrl+ elsewhere. */
export const MOD = isMac ? "⌘" : "Ctrl+"
