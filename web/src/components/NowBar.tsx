import { Pause, Play, SkipForward } from 'lucide-react'
import { remote } from '../store'
import type { NowPlaying } from '../types'
import { Cover } from './Cover'

/** The playing song, kept in reach on the other tabs. Tapping it opens the remote. */
export function NowBar({ now, onOpen }: { now: NowPlaying; onOpen: () => void }) {
  const PlayIcon = now.paused ? Play : Pause
  return (
    <div className="now-bar">
      <button type="button" className="now-bar-song" onClick={onOpen}>
        <Cover url={now.cover} size={38} eager />
        <span className="now-bar-title">{now.title}</span>
        {now.is_mine && <span className="badge accent">ของฉัน</span>}
      </button>
      <button
        type="button"
        className="now-bar-btn"
        aria-label={now.paused ? 'เล่นต่อ' : 'หยุด'}
        disabled={!now.ready}
        onClick={() => remote.control(now.paused ? 'play' : 'pause', 0)}
      >
        <PlayIcon size={22} aria-hidden />
      </button>
      <button type="button" className="now-bar-btn" aria-label="ข้าม" onClick={() => remote.control('skip', 0)}>
        <SkipForward size={22} aria-hidden />
      </button>
    </div>
  )
}
