import type * as React from "react"
import { InfoIcon, SettingsIcon, type LucideIcon } from "lucide-react"

import { AboutSettings } from "@/components/settings/about-settings"
import { GeneralSettings } from "@/components/settings/general-settings"
import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
} from "@/components/ui/sidebar"

const SECTIONS: { id: string; label: string; icon: LucideIcon; render: () => React.ReactNode }[] = [
  { id: "general", label: "General", icon: SettingsIcon, render: () => <GeneralSettings /> },
  { id: "about", label: "About", icon: InfoIcon, render: () => <AboutSettings /> },
]

/**
 * The Settings window (opened by src-tauri/src/settings.rs at `#/settings/<section>`): a sidebar of
 * sections on the left and the section on the right. The sidebar is `collapsible="none"`: the
 * window is narrower than the breakpoint where an offcanvas sidebar turns into a sheet.
 */
export function SettingsApp({ section }: { section?: string }) {
  const current = SECTIONS.find((candidate) => candidate.id === section) ?? SECTIONS[0]

  return (
    <SidebarProvider className="h-svh min-h-0 overflow-hidden">
      <Sidebar collapsible="none" className="w-40 border-r">
        <SidebarContent>
          <SidebarGroup>
            <SidebarMenu className="gap-0.5">
              {SECTIONS.map((item) => (
                <SidebarMenuItem key={item.id}>
                  <SidebarMenuButton
                    isActive={item.id === current.id}
                    aria-current={item.id === current.id ? "page" : undefined}
                    // The selected item gets the stronger selection tint; --sidebar-accent is the hover.
                    className="data-active:bg-sidebar-selection data-active:text-sidebar-selection-foreground"
                    render={<a href={`#/settings/${item.id}`} />}
                  >
                    <item.icon />
                    <span>{item.label}</span>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroup>
        </SidebarContent>
      </Sidebar>
      <main className="flex h-full min-w-0 flex-1 flex-col bg-background">
        <header className="flex h-12 shrink-0 items-center border-b px-4">
          <h1 className="truncate font-heading text-xl font-semibold tracking-tight">{current.label}</h1>
        </header>
        <div className="min-h-0 flex-1 overflow-y-auto">{current.render()}</div>
      </main>
    </SidebarProvider>
  )
}
