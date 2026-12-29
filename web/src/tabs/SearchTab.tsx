import { ArrowLeft, Check, Link, ListPlus, LoaderCircle, Search as SearchIcon, Shuffle } from 'lucide-react'
import { type FormEvent, Fragment, useEffect, useRef } from 'react'
import { Cover } from '../components/Cover'
import { Meta } from '../components/Meta'
import { RadioButton } from '../components/RadioButton'
import { Stepper } from '../components/Stepper'
import { remote } from '../store'
import type { Kind, Mode, Recommend, Result, Search } from '../types'

const MODES: [Mode, string][] = [
  ['karaoke', 'คาราโอเกะ'],
  ['video', 'วิดีโอ'],
  ['video_karaoke', 'วิดีโอ + ตัดเสียงร้อง'],
]

// Offered only when the host has a MIDI library.
const MODES_WITH_MIDI: [Mode, string][] = [...MODES, ['midi', 'MIDI']]

const KINDS: [Kind, string][] = [
  ['songs', 'เพลง'],
  ['albums', 'อัลบั้ม'],
  ['artists', 'ศิลปิน'],
  ['playlists', 'เพลย์ลิสต์'],
]

const RESULT_BUTTONS = {
  add: { label: 'เข้าคิว', Icon: ListPlus },
  added: { label: 'เพิ่มอีก', Icon: Check },
  full: { label: 'คิวเต็ม', Icon: null },
  adding: { label: 'กำลังเพิ่ม...', Icon: null },
}

/** Close the phone keyboard so the results are visible. */
const closeKeyboard = () => (document.activeElement as HTMLElement | null)?.blur()

export function SearchTab({ search, canStartRadio }: { search: Search; canStartRadio: boolean }) {
  const submit = (event: FormEvent) => {
    event.preventDefault()
    closeKeyboard()
    remote.submit()
  }
  const pick = (words: string) => {
    closeKeyboard()
    remote.pick_suggestion(words)
  }
  const SubmitIcon = search.busy ? LoaderCircle : search.is_url ? Link : SearchIcon

  const modes = search.has_midi ? MODES_WITH_MIDI : MODES
  const midi = search.mode === 'midi'

  return (
    <>
      <section className="card">
        <form className="search" onSubmit={submit} autoComplete="off">
          <div
            className="search-box"
            onBlur={(e) => {
              if (!e.currentTarget.contains(e.relatedTarget)) remote.close_suggestions()
            }}
          >
            <input
              className="field"
              type="search"
              enterKeyHint="search"
              maxLength={300}
              placeholder={midi ? 'ค้นหาชื่อเพลง ศิลปิน หรือรหัสเพลง' : 'ค้นหาชื่อเพลง หรือวางลิงก์ YouTube'}
              aria-label={midi ? 'ค้นหาชื่อเพลง ศิลปิน หรือรหัสเพลง' : 'ค้นหาชื่อเพลงหรือลิงก์ YouTube'}
              value={search.query}
              onChange={(e) => remote.set_query(e.target.value)}
              onKeyDown={(e) => e.key === 'Escape' && remote.close_suggestions()}
            />
            {search.suggestions.length > 0 && (
              // Keeps the focus in the input, or the list would close before it is tapped.
              <ul className="suggestions" aria-label="คำค้นหาแนะนำ" onMouseDown={(e) => e.preventDefault()}>
                {search.suggestions.map((words) => (
                  <li key={words}>
                    <button type="button" onClick={() => pick(words)}>
                      <SearchIcon size={16} aria-hidden />
                      <span>{words}</span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
          <button type="submit" className="btn primary wide" disabled={search.busy}>
            <SubmitIcon size={18} className={search.busy ? 'spin' : undefined} aria-hidden />
            {search.submit_label}
          </button>
        </form>

        <div className={search.has_midi ? 'modes four' : 'modes'} role="radiogroup" aria-label="โหมดการเล่น">
          {modes.map(([mode, label]) => (
            <label key={mode}>
              <input type="radio" name="mode" checked={search.mode === mode} onChange={() => remote.set_mode(mode)} />
              <span>{label}</span>
            </label>
          ))}
        </div>
        <p className="hint">{search.mode_hint}</p>
        {search.mode === 'karaoke' && (
          <div className="modes kinds" role="radiogroup" aria-label="สิ่งที่ค้นหา">
            {KINDS.map(([kind, label]) => (
              <label key={kind}>
                <input type="radio" name="kind" checked={search.kind === kind} onChange={() => remote.set_kind(kind)} />
                <span>{label}</span>
              </label>
            ))}
          </div>
        )}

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
      {search.spelling?.applied && (
        <p className="status-line ok">แสดงผลการค้นหาของ “{search.spelling.query}”</p>
      )}
      {search.spelling && !search.spelling.applied && (
        <button type="button" className="btn soft wide" disabled={search.busy} onClick={() => remote.accept_spelling()}>
          คุณหมายถึง “{search.spelling.query}” หรือเปล่า?
        </button>
      )}
      {search.can_go_home && (
        <button type="button" className="btn soft" disabled={search.busy} onClick={() => remote.close_search()}>
          <ArrowLeft size={16} aria-hidden />
          กลับไปเพลงแนะนำ
        </button>
      )}
      {search.recommend && <Recommended recommend={search.recommend} canStartRadio={canStartRadio} />}
      {(search.results.length > 0 || search.collections.length > 0) && (
        <section className="card list">
          {search.playlist && (
            <div className="item">
              {search.playlist.can_go_back && (
                <button
                  type="button"
                  className="icon-btn"
                  aria-label="กลับไปผลการค้นหา"
                  disabled={search.busy}
                  onClick={() => remote.close_collection()}
                >
                  <ArrowLeft size={18} aria-hidden />
                </button>
              )}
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
            <ResultRow
              key={result.video_id}
              result={result}
              onAdd={() => remote.add_result(result.video_id)}
              // A radio is sung, so it is offered with the songs of that mode.
              radio={search.mode === 'karaoke' ? canStartRadio : null}
            />
          ))}
          {search.collections.map((found, index) => (
            <div className="item" key={index}>
              <div className="item-main">
                <div className="item-title">{found.title}</div>
                <Meta parts={[found.subtitle]} />
              </div>
              <button
                type="button"
                className="btn soft"
                disabled={search.busy}
                onClick={() => remote.open_collection(index)}
              >
                ดูเพลง
              </button>
            </div>
          ))}
          {search.more && <NextPage state={search.more} />}
        </section>
      )}
    </>
  )
}

/** What to sing, for those who have nothing in mind to search for. */
function Recommended({ recommend, canStartRadio }: { recommend: Recommend; canStartRadio: boolean }) {
  return (
    <>
      {recommend.sections.map((section, index) => (
        <Fragment key={section.title}>
          <h2>
            {section.title}
            {index === 0 && recommend.can_shuffle && (
              <button type="button" className="btn soft" onClick={() => remote.shuffle_recommend()}>
                <Shuffle size={16} aria-hidden />
                สุ่มใหม่
              </button>
            )}
          </h2>
          {index === 0 && <p className="hint">กด “เข้าคิว” แล้วเพลงจะเข้าคิวทันทีในโหมดคาราโอเกะ</p>}
          <section className="card list">
            {section.songs.map((song) => (
              <ResultRow
                key={song.video_id}
                result={song}
                onAdd={() => remote.add_recommended(song.video_id)}
                radio={canStartRadio}
              />
            ))}
          </section>
        </Fragment>
      ))}
    </>
  )
}

/** The end of the results: loads the next page when it scrolls into view. */
function NextPage({ state }: { state: 'idle' | 'loading' | 'failed' }) {
  const end = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (state !== 'idle' || !end.current) return
    // Observed anew after every page, so a short page loads the one after it too.
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) remote.load_more(false)
      },
      { rootMargin: '200px' },
    )
    observer.observe(end.current)
    return () => observer.disconnect()
  }, [state])
  return (
    <div className="item more" ref={end}>
      {state === 'failed' ? (
        <button type="button" className="btn soft" onClick={() => remote.load_more(true)}>
          โหลดเพิ่มไม่สำเร็จ — ลองอีกครั้ง
        </button>
      ) : (
        <span className="hint">กำลังโหลดเพิ่ม...</span>
      )}
    </div>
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

/** `radio`: whether one can be made now, or null where none is offered. */
function ResultRow({ result, onAdd, radio }: { result: Result; onAdd: () => void; radio: boolean | null }) {
  const { label, Icon } = RESULT_BUTTONS[result.button]
  return (
    <div className="item">
      <Cover url={result.cover} size={48} />
      <div className="item-main">
        <div className="item-title">{result.title}</div>
        <Meta parts={result.meta} />
      </div>
      {radio !== null && <RadioButton enabled={radio} onClick={() => remote.radio_from_result(result.video_id)} />}
      <button
        type="button"
        className="btn soft"
        disabled={result.button !== 'add' && result.button !== 'added'}
        onClick={onAdd}
      >
        {Icon && <Icon size={16} aria-hidden />}
        {label}
      </button>
    </div>
  )
}
