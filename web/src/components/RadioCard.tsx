import { LoaderCircle, Square } from 'lucide-react'
import { remote } from '../store'
import type { Radio } from '../types'
import { Cover } from './Cover'
import { Meta } from './Meta'

/** The radio that is on. Only the one who made it can change or stop it here. */
export function RadioCard({ radio }: { radio: Radio }) {
  return (
    <>
      <h2>เรดิโอ</h2>
      <section className="card">
        <div className="now">
          <Cover url={radio.cover} size={48} />
          <div className="item-main">
            <div className="item-title">{radio.title}</div>
            <Meta parts={radio.meta} />
          </div>
          {radio.is_mine && (
            <button type="button" className="btn soft" onClick={() => remote.stop_radio()}>
              <Square size={16} aria-hidden />
              หยุด
            </button>
          )}
        </div>
        {radio.is_mine && radio.styles.length > 1 && (
          <div className="styles" role="group" aria-label="แนวเพลงของเรดิโอ">
            {radio.styles.map((style, index) => (
              <button
                key={index}
                type="button"
                aria-pressed={style.selected}
                disabled={style.loading}
                onClick={() => remote.pick_radio_style(index)}
              >
                {style.loading && <LoaderCircle size={14} className="spin" aria-hidden />}
                {style.title}
              </button>
            ))}
          </div>
        )}
        <p className="hint">{radio.hint}</p>
      </section>
    </>
  )
}
