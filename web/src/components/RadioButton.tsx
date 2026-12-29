import { Radio } from 'lucide-react'

/** Has the auto queue follow the song of a row. */
export function RadioButton({ enabled, onClick }: { enabled: boolean; onClick: () => void }) {
  return (
    <button type="button" className="icon-btn" aria-label="เติมคิวตามเพลงนี้" title="เติมคิวตามเพลงนี้" disabled={!enabled} onClick={onClick}>
      <Radio size={18} aria-hidden />
    </button>
  )
}
