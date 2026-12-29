import { ChevronUp, Pause } from 'lucide-react'
import type { NowPlaying } from '../types'
import { Cover } from './Cover'

/** The playing song, kept in reach on the other tabs. */
export function NowBar({ now, onOpen }: { now: NowPlaying; onOpen: () => void }) {
  return (
    <button type="button" className="now-bar" onClick={onOpen}>
      <Cover url={now.cover} size={38} eager />
      {now.paused && <Pause size={18} className="accent" aria-label="หยุดชั่วคราว" />}
      <span className="now-bar-title">{now.title}</span>
      {now.is_mine && <span className="badge accent">ของฉัน</span>}
      <ChevronUp size={18} aria-hidden />
    </button>
  )
}
