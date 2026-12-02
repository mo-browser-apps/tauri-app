import { render, screen } from "@testing-library/react"
import { expect, test } from "vitest"

import App from "@/App"

test("the main window says hello and how to open Settings", () => {
  render(<App />)
  expect(screen.getByText("Hello, world!")).toBeTruthy()
  // The shortcut differs by platform (⌘, or Ctrl+,), so only the action is checked.
  expect(screen.getByText(/to open Settings$/)).toBeTruthy()
})
