import { FeedbackApp } from "@/components/feedback/feedback-app"
import { HomeApp } from "@/components/home/home-app"
import { SettingsApp } from "@/components/settings/settings-app"
import { useRoute } from "@/hooks/use-route"
import { isMac } from "@/lib/platform"

// Gates the macOS-only titlebar insets in index.css.
if (isMac) document.documentElement.dataset.platform = "mac"

// Three windows load this renderer: the main window at `#/`, the Settings window
// (src-tauri/src/settings.rs) at `#/settings/<section>`, and Send Feedback (src-tauri/src/feedback.rs)
// at `#/feedback`.
export default function App() {
  const [screen, section] = useRoute()
  if (screen === "settings") return <SettingsApp section={section} />
  return screen === "feedback" ? <FeedbackApp /> : <HomeApp />
}
