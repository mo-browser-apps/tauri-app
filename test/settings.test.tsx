import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { mockIPC } from "@tauri-apps/api/mocks"
import { expect, test } from "vitest"

import { GeneralSettings } from "@/components/settings/general-settings"
import type { Settings } from "@/lib/ipc"

test("a theme picked in Settings is saved", async () => {
  // The Rust side as the renderer sees it: settings.rs's commands.
  let settings: Settings = { theme: "system", checkForUpdatesAutomatically: true, updatesEnabled: false, feedbackEnabled: false }
  mockIPC((command, args) => {
    if (command === "get_settings") return settings
    if (command === "set_theme") {
      settings = { ...settings, theme: (args as { theme: Settings["theme"] }).theme }
      return settings
    }
  })
  render(<GeneralSettings />)
  const radio = (name: string) => screen.getByRole("radio", { name })
  await waitFor(() => expect(radio("System").getAttribute("aria-checked")).toBe("true"))

  // The cards are labels around visually hidden radios: clicking the caption selects it.
  await userEvent.click(screen.getByText("Dark"))

  await waitFor(() => expect(radio("Dark").getAttribute("aria-checked")).toBe("true"))
  expect(settings.theme).toBe("dark")
})
