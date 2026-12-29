import { Radio } from 'lucide-react'

/** Makes a radio from the song of a row. */
export function RadioButton({ enabled, onClick }: { enabled: boolean; onClick: () => void }) {
  return (
    <button type="button" className="icon-btn" aria-label="สร้างเรดิโอจากเพลงนี้" title="สร้างเรดิโอจากเพลงนี้" disabled={!enabled} onClick={onClick}>
      <Radio size={18} aria-hidden />
    </button>
  )
}
