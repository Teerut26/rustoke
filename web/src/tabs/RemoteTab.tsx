import { Music, Pause, Play, Radio, RotateCcw, SkipForward } from 'lucide-react'
import { Cover } from '../components/Cover'
import { Meta } from '../components/Meta'
import { Stepper } from '../components/Stepper'
import { remote } from '../store'
import type { NowPlaying, RemoteControls } from '../types'

/** Kinds accepted by the server; the emoji is what pops up on the stage. */
const CHEERS = [
  ['clap', '👏', 'ปรบมือ'],
  ['heart', '❤️', 'ส่งหัวใจ'],
  ['fire', '🔥', 'สุดยอด'],
  ['laugh', '😂', 'ฮา'],
  ['party', '🎉', 'ฉลอง'],
]

export function RemoteTab({ now, cheers, canStartRadio }: { now: NowPlaying | null; cheers: boolean; canStartRadio: boolean }) {
  if (!now) {
    return (
      <section className="card empty">
        <Music size={32} aria-hidden />
        ยังไม่มีเพลงที่กำลังเล่น
      </section>
    )
  }
  return (
    <>
      <section className="card">
        <div className="badges">
          <span className={now.paused ? 'badge' : 'badge accent live'}>{now.paused ? 'หยุดชั่วคราว' : 'กำลังเล่น'}</span>
          {now.is_mine && <span className="badge accent">ของฉัน</span>}
          {now.mode && <span className="badge">{now.mode}</span>}
        </div>
        <div className="now">
          <Cover url={now.cover} size={88} eager />
          <div className="item-main">
            <h1 className="now-title">{now.title}</h1>
            <Meta parts={now.meta} />
            {now.duration && <div className="meta">ความยาว {now.duration}</div>}
          </div>
        </div>
        <button type="button" className="btn soft" disabled={!canStartRadio} onClick={() => remote.radio_from_now()}>
          <Radio size={16} aria-hidden />
          สร้างเรดิโอจากเพลงนี้
        </button>
      </section>

      {now.remote ? (
        <Controls controls={now.remote} paused={now.paused} />
      ) : (
        <p className="status-line">ควบคุมได้เฉพาะตอนเพลงของคุณกำลังเล่น</p>
      )}

      {cheers && (
        <section className="cheers" aria-label="ส่งเชียร์">
          {CHEERS.map(([kind, emoji, label]) => (
            <button key={kind} type="button" className="btn ghost" aria-label={label} onClick={() => remote.cheer(kind)}>
              {emoji}
            </button>
          ))}
        </section>
      )}
    </>
  )
}

function Controls({ controls, paused }: { controls: RemoteControls; paused: boolean }) {
  const off = !controls.ready
  const step = (action: string) => (by: number) => remote.control(action, by)
  return (
    <section className="card">
      <div className="transport">
        <button type="button" className="btn ghost" disabled={off} onClick={() => remote.control('restart', 0)}>
          <RotateCcw size={22} aria-hidden />
          เริ่มใหม่
        </button>
        <button type="button" className="btn primary" disabled={off} onClick={() => remote.control(paused ? 'play' : 'pause', 0)}>
          {paused ? <Play size={28} aria-hidden /> : <Pause size={28} aria-hidden />}
          {paused ? 'เล่นต่อ' : 'หยุด'}
        </button>
        <button type="button" className="btn ghost" onClick={() => remote.control('skip', 0)}>
          <SkipForward size={22} aria-hidden />
          ข้าม
        </button>
      </div>
      <Stepper label="คีย์" value={controls.key} onStep={step('key')} disabled={off} />
      <Stepper label="ความเร็ว" value={controls.speed} onStep={step('speed')} disabled={off} />
      {controls.vocal !== null && (
        <Stepper label={controls.vocal_label} value={controls.vocal} onStep={step('vocal')} disabled={off} />
      )}
      {controls.lyrics !== null && (
        <Stepper
          label="จังหวะเนื้อเพลง"
          value={controls.lyrics}
          onStep={step('lyrics')}
          disabled={off}
          minus="เร็วขึ้น"
          plus="ช้าลง"
        />
      )}
    </section>
  )
}
