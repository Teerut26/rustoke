import { Moon, Sun, SunMoon } from 'lucide-react'
import { useState } from 'react'

type Theme = 'dark' | 'light' | 'system'

declare global {
  interface Window {
    /** Set up in index.html; assigning `choice` applies and remembers it. */
    theme: { choice: Theme }
  }
}

const THEMES: [Theme, string][] = [
  ['dark', 'มืด'],
  ['light', 'สว่าง'],
  ['system', 'ตามระบบ'],
]

const ICONS = { dark: Moon, light: Sun, system: SunMoon }

export function ThemePicker() {
  const [choice, setChoice] = useState(window.theme.choice)
  const Icon = ICONS[choice]

  const choose = (next: Theme) => {
    window.theme.choice = next
    setChoice(next)
  }

  return (
    <div className="theme">
      <select aria-label="ธีม" title="ธีม" value={choice} onChange={(e) => choose(e.target.value as Theme)}>
        {THEMES.map(([value, label]) => (
          <option key={value} value={value}>
            {label}
          </option>
        ))}
      </select>
      <span>
        <Icon size={18} aria-hidden />
      </span>
    </div>
  )
}
