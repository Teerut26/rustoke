import { Minus, Plus } from 'lucide-react'
import type { ReactNode } from 'react'

interface Props {
  label: string
  value: string
  onStep: (step: -1 | 1) => void
  disabled?: boolean
  minus?: ReactNode
  plus?: ReactNode
}

export function Stepper({ label, value, onStep, disabled, minus, plus }: Props) {
  return (
    <div className="stepper">
      <span className="stepper-label">{label}</span>
      <button type="button" className="btn ghost" aria-label={minus ? undefined : `ลด${label}`} disabled={disabled} onClick={() => onStep(-1)}>
        {minus ?? <Minus size={20} aria-hidden />}
      </button>
      <span className="stepper-value">{value}</span>
      <button type="button" className="btn ghost" aria-label={plus ? undefined : `เพิ่ม${label}`} disabled={disabled} onClick={() => onStep(1)}>
        {plus ?? <Plus size={20} aria-hidden />}
      </button>
    </div>
  )
}
