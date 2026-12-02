import { Label } from "@/components/ui/label"
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group"
import type { Theme } from "@/lib/ipc"
import { cn } from "@/lib/utils"

const THEMES: { value: Theme; label: string }[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
]

/**
 * Settings, General, Theme: three preview cards (System, Light, Dark) as one radio group. The
 * previews are `public/system.png`, `light.png` and `dark.png`. Each card is a `Label` around a
 * visually hidden `RadioGroupItem`, so a click anywhere on the card selects it and the arrow keys
 * move between cards. `theme` is `null` until the settings load.
 */
export function ThemePicker({
  labelledBy,
  theme,
  onThemeChange,
}: {
  labelledBy: string
  theme: Theme | null
  onThemeChange: (theme: Theme) => void
}) {
  return (
    <RadioGroup
      value={theme}
      onValueChange={(value) => onThemeChange(value as Theme)}
      aria-labelledby={labelledBy}
      // Fixed-size thumbnails like the macOS appearance picker; `minmax(0, …)` lets them shrink.
      className="w-auto grid-cols-[repeat(3,minmax(0,4.8rem))] gap-2"
    >
      {THEMES.map((item) => (
        <Label key={item.value} className="group/theme flex-col gap-2 font-normal">
          {/* `absolute` too: RadioGroupItem's own `relative` beats `sr-only`'s position. */}
          <RadioGroupItem value={item.value} aria-label={item.label} className="sr-only absolute" />
          <div
            className={cn(
              "relative aspect-[16/10] w-full overflow-hidden rounded-sm shadow-sm group-has-data-checked/theme:shadow-none",
              "outline-3 outline-offset-2 outline-transparent group-has-data-checked/theme:outline-primary",
              "group-has-focus-visible/theme:ring-3 group-has-focus-visible/theme:ring-ring/50",
            )}
          >
            <img src={`./${item.value}.png`} alt="" draggable={false} className="size-full object-cover" />
          </div>
          <span className="text-[0.6875rem] text-muted-foreground group-has-data-checked/theme:font-medium group-has-data-checked/theme:text-foreground">
            {item.label}
          </span>
        </Label>
      ))}
    </RadioGroup>
  )
}
