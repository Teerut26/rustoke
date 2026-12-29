import { LoaderCircle, X } from 'lucide-react'
import { remote } from '../store'
import type { Radio } from '../types'
import { Cover } from './Cover'
import { Meta } from './Meta'

/** The song the auto queue follows. Only the one who chose it can change that here. */
export function RadioCard({ radio }: { radio: Radio }) {
  return (
    <>
      <h2>คิวอัตโนมัติ · เติมตามเพลงนี้</h2>
      <section className="card">
        <div className="now">
          <Cover url={radio.cover} size={48} />
          <div className="item-main">
            <div className="item-title">{radio.title}</div>
            <Meta parts={radio.meta} />
          </div>
          {radio.is_mine && (
            <button type="button" className="btn soft" title="กลับไปเติมตามเพลงในคิว" onClick={() => remote.stop_radio()}>
              <X size={16} aria-hidden />
              ยกเลิก
            </button>
          )}
        </div>
        {radio.is_mine && radio.styles.length > 1 && (
          <div className="styles" role="group" aria-label="แนวเพลงที่เติม">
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
