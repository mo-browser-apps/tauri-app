import * as React from "react"

import { FeedbackDialog } from "@/components/feedback/feedback-dialog"
import { Kbd } from "@/components/ui/kbd"
import { ipc } from "@/lib/ipc"
import { isMac, MOD } from "@/lib/platform"

/**
 * The main window (`#/`): an empty 48px toolbar on the traffic lights' baseline, and
 * "Hello, world!" in the middle, with a hint for opening Settings. Replace the content with the
 * app; keep the toolbar's drag region and the menu's Send Feedback.
 */
export function HomeApp() {
  const [feedbackOpen, setFeedbackOpen] = React.useState(false)

  React.useEffect(() => {
    const unlisten = ipc.menu.onCommand(({ command }) => {
      if (command === "send-feedback") setFeedbackOpen(true)
    })
    return () => void unlisten.then((stop) => stop())
  }, [])

  return (
    <div className="flex h-svh flex-col bg-background">
      {/* Flush to the top, under the macOS traffic lights; the empty bar drags the window. Put
          toolbar controls here, right of --titlebar-traffic-width. */}
      <header
        data-tauri-drag-region={isMac || undefined}
        className="flex h-12 shrink-0 items-center gap-2 px-2 pl-[max(0.5rem,calc(var(--titlebar-traffic-width)+0.5rem))]"
      />

      <main className="flex min-h-0 flex-1 flex-col items-center justify-center gap-2 overflow-y-auto p-6 text-center">
        <p className="text-sm">Hello, world!</p>
        {/* The application menu binds the shortcut (src-tauri/src/menu.rs). */}
        <p className="text-xs text-muted-foreground">
          Press <Kbd>{MOD},</Kbd> to open Settings
        </p>
      </main>

      <FeedbackDialog open={feedbackOpen} onOpenChange={setFeedbackOpen} />
    </div>
  )
}
