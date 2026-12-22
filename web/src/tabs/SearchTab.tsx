import { Check, Link, ListPlus, LoaderCircle, Search as SearchIcon } from 'lucide-react'
import type { FormEvent } from 'react'
import { Meta } from '../components/Meta'
import { Stepper } from '../components/Stepper'
import { remote } from '../store'
import type { Mode, Result, Search } from '../types'

const MODES: [Mode, string][] = [
  ['karaoke', 'คาราโอเกะ'],
  ['video', 'วิดีโอ'],
  ['video_karaoke', 'วิดีโอ + ตัดเสียงร้อง'],
]

const RESULT_BUTTONS = {
  add: { label: 'เข้าคิว', Icon: ListPlus },
  added: { label: 'เพิ่มอีก', Icon: Check },
  full: { label: 'คิวเต็ม', Icon: null },
  adding: { label: 'กำลังเพิ่ม...', Icon: null },
}

export function SearchTab({ search }: { search: Search }) {
  const submit = (event: FormEvent) => {
    event.preventDefault()
    // Close the phone keyboard so the results are visible.
    ;(document.activeElement as HTMLElement | null)?.blur()
    remote.submit()
  }
  const SubmitIcon = search.busy ? LoaderCircle : search.is_url ? Link : SearchIcon

  return (
    <>
      <section className="card">
        <form className="search" onSubmit={submit} autoComplete="off">
          <input
            className="field"
            type="search"
            enterKeyHint="search"
            maxLength={300}
            placeholder="ค้นหาชื่อเพลง หรือวางลิงก์ YouTube"
            aria-label="ค้นหาชื่อเพลงหรือลิงก์ YouTube"
            value={search.query}
            onChange={(e) => remote.set_query(e.target.value)}
          />
          <button type="submit" className="btn primary wide" disabled={search.busy}>
            <SubmitIcon size={18} className={search.busy ? 'spin' : undefined} aria-hidden />
            {search.submit_label}
          </button>
        </form>

        <div className="modes" role="radiogroup" aria-label="โหมดการเล่น">
          {MODES.map(([mode, label]) => (
            <label key={mode}>
              <input type="radio" name="mode" checked={search.mode === mode} onChange={() => remote.set_mode(mode)} />
              <span>{label}</span>
            </label>
          ))}
        </div>
        <p className="hint">{search.mode_hint}</p>

        <Stepper label="คีย์ของเพลงที่จะเพิ่ม" value={search.key} onStep={(step) => remote.step_add_key(step)} />
        <p className="hint">
          <Quota left={search.quota_left} limit={search.quota_limit} />
        </p>
      </section>

      {search.link_choice && (
        <section className="card">
          <p className="hint">ลิงก์นี้เป็นเพลงที่อยู่ใน playlist จะเพิ่มแบบไหน?</p>
          <button type="button" className="btn primary wide" disabled={search.busy} onClick={() => remote.choose_link(false)}>
            <Link size={16} aria-hidden />
            เพิ่มเฉพาะเพลงนี้
          </button>
          <button type="button" className="btn soft wide" disabled={search.busy} onClick={() => remote.choose_link(true)}>
            <ListPlus size={16} aria-hidden />
            ดูทั้ง playlist
          </button>
        </section>
      )}

      {search.status && (
        <p className={`status-line ${search.status_tone}`} role="status">
          {search.status}
        </p>
      )}
      {search.results.length > 0 && (
        <section className="card list">
          {search.playlist && (
            <div className="item">
              <div className="item-main">
                <div className="item-title">{search.playlist.title}</div>
                <Meta
                  parts={[
                    `${search.playlist.count} เพลง`,
                    ...(search.playlist.truncated ? ['แสดงได้บางส่วน'] : []),
                  ]}
                />
              </div>
              <button
                type="button"
                className="btn primary"
                disabled={search.busy || search.playlist.remaining === 0}
                onClick={() => remote.add_all()}
              >
                <ListPlus size={16} aria-hidden />
                เพิ่มทั้งหมด
              </button>
            </div>
          )}
          {search.results.map((result) => (
            <ResultRow key={result.video_id} result={result} />
          ))}
        </section>
      )}
    </>
  )
}

function Quota({ left, limit }: { left: number | null; limit: number | null }) {
  if (limit === 0) {
    return <>เพิ่มเพลงได้ไม่จำกัด · คิวจะสลับรอบละ 1 เพลงต่อคน</>
  }
  if (left === 0) {
    return (
      <>
        คุณเพิ่มเพลงครบ <b>{limit}</b> เพลงแล้ว — รอเพลงในคิวเล่นก่อนนะ
      </>
    )
  }
  return (
    <>
      เพิ่มได้อีก <b>{left === null ? '–' : `${left} / ${limit}`}</b> เพลง · คิวจะสลับรอบละ 1 เพลงต่อคน
    </>
  )
}

function ResultRow({ result }: { result: Result }) {
  const { label, Icon } = RESULT_BUTTONS[result.button]
  return (
    <div className="item">
      <div className="item-main">
        <div className="item-title">{result.title}</div>
        <Meta parts={result.meta} />
      </div>
      <button
        type="button"
        className="btn soft"
        disabled={result.button !== 'add' && result.button !== 'added'}
        onClick={() => remote.add_result(result.video_id)}
      >
        {Icon && <Icon size={16} aria-hidden />}
        {label}
      </button>
    </div>
  )
}
