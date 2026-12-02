import { Kbd } from "@/components/ui/kbd"
import { MOD } from "@/lib/platform"

/**
 * The main window (`#/`): "Hello, world!" in the middle, with a hint for opening Settings.
 * Replace the content with the app.
 */
export function HomeApp() {
  return (
    <main className="flex h-svh flex-col items-center justify-center gap-2 overflow-y-auto p-6 text-center">
      <p className="text-sm">Hello, world!</p>
      {/* The application menu binds the shortcut (src-tauri/src/menu.rs). */}
      <p className="text-xs text-muted-foreground">
        Press <Kbd>{MOD},</Kbd> to open Settings
      </p>
    </main>
  )
}
