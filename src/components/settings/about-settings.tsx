import * as React from "react"

import icon from "../../../src-tauri/icons/128x128@2x.png"
import { FeedbackDialog } from "@/components/feedback/feedback-dialog"
import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"
import { Spinner } from "@/components/ui/spinner"
import { ipc, type AppInfo } from "@/lib/ipc"

/**
 * Settings, About: the app icon (one of `bundle.icon`, so it is always the bundled one), name and
 * version, Check for Updates when the app has updates and Send Feedback when it takes feedback.
 */
export function AboutSettings() {
  const [info, setInfo] = React.useState<AppInfo | null>(null)
  const [updatesEnabled, setUpdatesEnabled] = React.useState(false)
  const [checking, setChecking] = React.useState(false)
  const [feedbackEnabled, setFeedbackEnabled] = React.useState(false)
  const [feedbackOpen, setFeedbackOpen] = React.useState(false)

  React.useEffect(() => {
    ipc.app.getAppInfo().then(setInfo, (error: unknown) => console.warn("Couldn't read the app info:", error))
    ipc.settings
      .getSettings()
      .then(
        (settings) => {
          setUpdatesEnabled(settings.updatesEnabled)
          setFeedbackEnabled(settings.feedbackEnabled)
        },
        (error: unknown) => console.warn("Couldn't load the settings:", error),
      )
  }, [])

  function checkForUpdates() {
    setChecking(true)
    // The Rust side reports the outcome (up to date, update available, error) in dialogs.
    ipc.settings
      .checkForUpdates()
      .catch((error: unknown) => console.warn("Couldn't check for updates:", error))
      .finally(() => setChecking(false))
  }

  return (
    <div className="flex min-h-full flex-col items-center px-4 py-5 text-center">
      <div className="flex flex-1 flex-col items-center justify-center gap-4">
        <img src={icon} alt="" className="size-20 select-none" draggable={false} />
        {info ? (
          <div className="flex flex-col items-center gap-1">
            <h2 className="font-heading text-2xl font-semibold tracking-tight">{info.name}</h2>
            <p className="text-xs text-muted-foreground">
              Version {info.version}
              {info.architecture && ` (${info.architecture})`}
            </p>
          </div>
        ) : (
          <div className="flex flex-col items-center gap-2">
            <Skeleton className="h-7 w-32" />
            <Skeleton className="h-3 w-28" />
          </div>
        )}
        {(updatesEnabled || feedbackEnabled) && (
          <div className="flex flex-wrap justify-center gap-2">
            {updatesEnabled && (
              <Button variant="secondary" size="sm" disabled={checking} onClick={checkForUpdates}>
                {checking && <Spinner data-icon="inline-start" />}
                Check for Updates…
              </Button>
            )}
            {feedbackEnabled && (
              <Button variant="secondary" size="sm" onClick={() => setFeedbackOpen(true)}>
                Send Feedback…
              </Button>
            )}
          </div>
        )}
        <FeedbackDialog open={feedbackOpen} onOpenChange={setFeedbackOpen} />
      </div>
      {info?.copyright && <p className="text-xs text-muted-foreground">{info.copyright}</p>}
    </div>
  )
}
