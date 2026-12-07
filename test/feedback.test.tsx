import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks"
import { expect, test } from "vitest"

import { FeedbackApp } from "@/components/feedback/feedback-app"
import type { Feedback } from "@/lib/ipc"

test("Send Feedback checks the email, retries a failed send and closes after the thanks", async () => {
  // The Rust side as the renderer sees it: feedback.rs's command, failing once.
  const sent: Feedback[] = []
  let closed = false
  mockWindows("feedback")
  mockIPC((command, args) => {
    if (command === "plugin:window|close") closed = true
    if (command !== "send_feedback") return
    sent.push((args as { feedback: Feedback }).feedback)
    if (sent.length === 1) throw "Couldn't send your feedback. Check your connection and try again."
  })
  render(<FeedbackApp />)

  await userEvent.click(screen.getByLabelText("Category"))
  await userEvent.click(await screen.findByRole("option", { name: "Bug" }))
  await userEvent.type(screen.getByLabelText("Message"), "It crashes")
  await userEvent.type(screen.getByLabelText("Email (optional)"), "me@localhost")
  await userEvent.click(screen.getByRole("button", { name: "Send" }))
  expect(screen.getByText("Enter a valid email address, or leave it empty.")).toBeTruthy()

  await userEvent.type(screen.getByLabelText("Email (optional)"), ".com ")
  await userEvent.click(screen.getByRole("button", { name: "Send" }))
  await userEvent.click(await screen.findByRole("button", { name: "Try Again" }))
  await userEvent.click(await screen.findByRole("button", { name: "Close" }))

  expect(sent).toEqual([
    { text: "It crashes", category: "bug", email: "me@localhost.com" },
    { text: "It crashes", category: "bug", email: "me@localhost.com" },
  ])
  await waitFor(() => expect(closed).toBe(true))
})
