import { ChevronDown, ChevronUp, LoaderCircle, Repeat, TriangleAlert, X } from 'lucide-react'
import { Cover } from '../components/Cover'
import { Meta } from '../components/Meta'
import { RadioButton } from '../components/RadioButton'
import { RadioCard } from '../components/RadioCard'
import { remote } from '../store'
import type { QueueSong, View } from '../types'

export function QueueTab({ view }: { view: View }) {
  const { queue, failed, history } = view
  return (
    <>
      {failed.length > 0 && (
        <section className="card list failed">
          {failed.map((song) => (
            <div key={song.id} className="item">
              <TriangleAlert size={18} aria-hidden />
              <div className="item-main">
                <div className="item-title">{song.title}</div>
                <div className="error-text">{song.error}</div>
              </div>
              <RemoveButton id={song.id} busy={song.removing} label="ลบรายการที่ล้มเหลว" />
            </div>
          ))}
        </section>
      )}

      {view.radio && <RadioCard radio={view.radio} />}

      <h2>
        คิวถัดไป <span className="pill">{queue.length}</span>
      </h2>
      <section className="card list">
        {queue.length === 0 && <div className="empty">ยังไม่มีเพลงในคิว — เพิ่มเพลงแรกได้เลย!</div>}
        {queue.map((song, index) => (
          <QueueRow key={song.id} song={song} number={index + 1} canStartRadio={view.can_start_radio} />
        ))}
      </section>

      {history.length > 0 && (
        <>
          <h2>
            ร้องแล้ว <span className="pill">{history.length}</span>
          </h2>
          <section className="card list">
            {history.map((song, index) => (
              <div key={index} className="item">
                <Cover url={song.cover} size={48} />
                <div className="item-main">
                  <div className="item-title">{song.title}</div>
                  <Meta parts={song.meta} />
                </div>
                <RadioButton enabled={view.can_start_radio} onClick={() => remote.radio_from_history(index)} />
                <button type="button" className="btn soft" disabled={view.search.busy} onClick={() => remote.sing_again(index)}>
                  <Repeat size={16} aria-hidden />
                  ร้องอีก
                </button>
              </div>
            ))}
          </section>
        </>
      )}
    </>
  )
}

function QueueRow({ song, number, canStartRadio }: { song: QueueSong; number: number; canStartRadio: boolean }) {
  const radio = <RadioButton enabled={canStartRadio} onClick={() => remote.radio_from_queue(song.id)} />
  return (
    <div className={song.is_mine ? 'item mine' : 'item'}>
      <span className="number">{number}</span>
      <Cover url={song.cover} size={48} />
      <div className="item-main">
        <div className="item-title">{song.title}</div>
        <Meta parts={song.meta} />
        <span className={`badge ${song.status_tone === 'queued' ? '' : 'accent'}`}>
          {song.working && <LoaderCircle size={12} className="spin" aria-hidden />}
          {song.status}
        </span>
        {song.progress !== null && (
          <div className="bar">
            <div style={{ width: `${song.progress}%` }} />
          </div>
        )}
        {song.is_mine && (
          <div className="item-actions">
            {radio}
            {song.movable && (
              <>
                <button type="button" className="icon-btn" aria-label="เลื่อนเพลงของฉันขึ้น" disabled={!song.can_up} onClick={() => remote.move_song(song.id, true)}>
                  <ChevronUp size={20} aria-hidden />
                </button>
                <button type="button" className="icon-btn" aria-label="เลื่อนเพลงของฉันลง" disabled={!song.can_down} onClick={() => remote.move_song(song.id, false)}>
                  <ChevronDown size={20} aria-hidden />
                </button>
              </>
            )}
            <RemoveButton id={song.id} busy={song.removing} label="ลบเพลงนี้" />
          </div>
        )}
      </div>
      {!song.is_mine && radio}
    </div>
  )
}

function RemoveButton({ id, busy, label }: { id: string; busy: boolean; label: string }) {
  return (
    <button type="button" className="icon-btn danger" aria-label={label} title={label} disabled={busy} onClick={() => remote.remove(id)}>
      <X size={20} aria-hidden />
    </button>
  )
}
