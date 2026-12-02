import { HomeApp } from "@/components/home/home-app"
import { SettingsApp } from "@/components/settings/settings-app"
import { useRoute } from "@/hooks/use-route"

// Two windows load this renderer: the main window at `#/`, and the Settings window
// (src-tauri/src/settings.rs) at `#/settings/<section>`.
export default function App() {
  const [screen, section] = useRoute()
  return screen === "settings" ? <SettingsApp section={section} /> : <HomeApp />
}
