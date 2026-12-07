import { act, render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { emit } from "@tauri-apps/api/event"
import { mockIPC } from "@tauri-apps/api/mocks"
import { expect, test } from "vitest"

import { HomeApp } from "@/components/home/home-app"
import type { Feedback } from "@/lib/ipc"

test("Send Feedback from the menu sends the message, with a retry when sending fails", async () => {
  // The Rust side as the renderer sees it: feedback.rs's command, failing once.
  const sent: Feedback[] = []
  mockIPC(
    (command, args) => {
      if (command !== "send_feedback") return
      sent.push((args as { feedback: Feedback }).feedback)
      if (sent.length === 1) throw "Couldn't send your feedback. Check your connection and try again."
    },
    { shouldMockEvents: true },
  )
  render(<HomeApp />)

  await act(() => emit("menu-command", { command: "send-feedback" }))
  await userEvent.selectOptions(screen.getByLabelText("Category"), "Bug")
  await userEvent.type(screen.getByLabelText("Message"), "It crashes")
  await userEvent.type(screen.getByLabelText("Email (optional)"), "me@example.com")
  await userEvent.click(screen.getByRole("button", { name: "Send" }))

  await userEvent.click(await screen.findByRole("button", { name: "Try Again" }))

  await waitFor(() => expect(screen.getByText("Thanks for your feedback")).toBeTruthy())
  expect(sent).toEqual([
    { text: "It crashes", category: "bug", email: "me@example.com" },
    { text: "It crashes", category: "bug", email: "me@example.com" },
  ])
})
