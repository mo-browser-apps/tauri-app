import * as React from "react"

function subscribe(listener: () => void) {
  window.addEventListener("hashchange", listener)
  return () => window.removeEventListener("hashchange", listener)
}

/** The hash route's segments: `#/settings/about` is `["settings", "about"]`. */
export function useRoute(): string[] {
  const hash = React.useSyncExternalStore(subscribe, () => window.location.hash)
  return hash.replace(/^#\/?/, "").split("/").filter(Boolean)
}
