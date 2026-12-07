import * as React from "react"

import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select"
import { Spinner } from "@/components/ui/spinner"
import { Textarea } from "@/components/ui/textarea"
import { ipc, type FeedbackCategory } from "@/lib/ipc"

const MAX_TEXT = 5000

const CATEGORIES: { value: FeedbackCategory; label: string }[] = [
  { value: "bug", label: "Bug" },
  { value: "feature", label: "Feature request" },
  { value: "question", label: "Question" },
  { value: "other", label: "Other" },
]

/**
 * Send Feedback (the menu, and Settings, About): a message with an optional category and email,
 * sent by the Rust side (src-tauri/src/feedback.rs). The draft survives closing until it is sent.
 */
export function FeedbackDialog({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const [category, setCategory] = React.useState<FeedbackCategory | "">("")
  const [text, setText] = React.useState("")
  const [email, setEmail] = React.useState("")
  const [state, setState] = React.useState<"editing" | "sending" | "sent">("editing")
  const [error, setError] = React.useState<string | null>(null)

  function send(event: React.FormEvent) {
    event.preventDefault()
    setState("sending")
    setError(null)
    ipc.feedback.send({ text, category: category || undefined, email: email || undefined }).then(
      () => setState("sent"),
      (reason: unknown) => {
        setError(String(reason))
        setState("editing")
      },
    )
  }

  // Once the thanks has closed, the next Send Feedback starts a new message.
  function clearSent(isOpen: boolean) {
    if (isOpen || state !== "sent") return
    setCategory("")
    setText("")
    setEmail("")
    setState("editing")
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange} onOpenChangeComplete={clearSent}>
      <DialogContent showCloseButton={false} className="max-h-[calc(100%-2rem)] overflow-y-auto">
        {state === "sent" ? (
          <>
            <DialogHeader>
              <DialogTitle>Thanks for your feedback</DialogTitle>
              <DialogDescription>Your message was sent.</DialogDescription>
            </DialogHeader>
            <DialogFooter>
              <DialogClose render={<Button />}>Done</DialogClose>
            </DialogFooter>
          </>
        ) : (
          <form onSubmit={send} className="contents">
            <DialogHeader>
              <DialogTitle>Send Feedback</DialogTitle>
            </DialogHeader>
            <FieldGroup className="gap-4">
              <Field>
                <FieldLabel htmlFor="feedback-category">Category</FieldLabel>
                <NativeSelect
                  id="feedback-category"
                  className="w-full"
                  value={category}
                  onChange={(event) => setCategory(event.target.value as FeedbackCategory | "")}
                >
                  <NativeSelectOption value="">None</NativeSelectOption>
                  {CATEGORIES.map((option) => (
                    <NativeSelectOption key={option.value} value={option.value}>
                      {option.label}
                    </NativeSelectOption>
                  ))}
                </NativeSelect>
              </Field>
              <Field>
                <FieldLabel htmlFor="feedback-text">Message</FieldLabel>
                <Textarea
                  id="feedback-text"
                  required
                  maxLength={MAX_TEXT}
                  className="max-h-48"
                  value={text}
                  onChange={(event) => setText(event.target.value)}
                />
                <FieldDescription className="text-right tabular-nums">
                  {text.length.toLocaleString()} / {MAX_TEXT.toLocaleString()}
                </FieldDescription>
              </Field>
              <Field>
                <FieldLabel htmlFor="feedback-email">Email (optional)</FieldLabel>
                <Input
                  id="feedback-email"
                  type="email"
                  autoComplete="email"
                  maxLength={254}
                  value={email}
                  onChange={(event) => setEmail(event.target.value)}
                />
                <FieldDescription>Used only to reply to you.</FieldDescription>
              </Field>
              {error && <FieldError>{error}</FieldError>}
            </FieldGroup>
            <DialogFooter>
              <DialogClose render={<Button variant="outline" />}>Cancel</DialogClose>
              <Button type="submit" disabled={state === "sending" || !text.trim()}>
                {state === "sending" && <Spinner data-icon="inline-start" />}
                {error ? "Try Again" : "Send"}
              </Button>
            </DialogFooter>
          </form>
        )}
      </DialogContent>
    </Dialog>
  )
}
