import { ChevronUp, Music, Pause } from 'lucide-react'
import type { NowPlaying } from '../types'

/** The playing song, kept in reach on the other tabs. */
export function NowBar({ now, onOpen }: { now: NowPlaying; onOpen: () => void }) {
  const Icon = now.paused ? Pause : Music
  return (
    <button type="button" className="now-bar" onClick={onOpen}>
      <Icon size={18} className="accent" aria-label={now.paused ? 'หยุดชั่วคราว' : 'กำลังเล่น'} />
      <span className="now-bar-title">{now.title}</span>
      {now.is_mine && <span className="badge accent">ของฉัน</span>}
      <ChevronUp size={18} aria-hidden />
    </button>
  )
}
