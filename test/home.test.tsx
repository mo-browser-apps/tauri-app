import { render, screen } from "@testing-library/react"
import { mockIPC } from "@tauri-apps/api/mocks"
import { expect, test } from "vitest"

import App from "@/App"

test("the main window says hello and how to open Settings", () => {
  // It listens for the menu's commands.
  mockIPC(() => undefined, { shouldMockEvents: true })
  render(<App />)
  expect(screen.getByText("Hello, world!")).toBeTruthy()
  // The shortcut differs by platform (⌘, or Ctrl+,), so only the action is checked.
  expect(screen.getByText(/to open Settings$/)).toBeTruthy()
})
