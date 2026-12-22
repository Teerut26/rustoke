import { useState, type FormEvent } from 'react'
import { remote } from '../store'
import type { View } from '../types'

export function NameDialog({ dialog }: { dialog: NonNullable<View['name_dialog']> }) {
  const [name, setName] = useState(dialog.initial)

  const save = (event: FormEvent) => {
    event.preventDefault()
    remote.save_name(name)
  }

  return (
    <div className="modal" role="dialog" aria-modal="true" aria-labelledby="name-title">
      <form className="modal-card" onSubmit={save}>
        <h2 id="name-title">{dialog.title}</h2>
        <p>ชื่อนี้จะแสดงให้คนอื่นเห็นว่าใครเพิ่มเพลงในคิว</p>
        <input
          className="field"
          maxLength={20}
          placeholder="ชื่อเล่นของคุณ"
          autoComplete="nickname"
          autoFocus
          value={name}
          onChange={(e) => setName(e.target.value)}
        />
        <div className="error-text" role="alert">
          {dialog.error}
        </div>
        <div className="row">
          {dialog.can_cancel && (
            <button type="button" className="btn ghost" onClick={() => remote.close_name()}>
              ยกเลิก
            </button>
          )}
          <button type="submit" className="btn primary grow">
            {dialog.can_cancel ? 'บันทึก' : 'เริ่มใช้งาน'}
          </button>
        </div>
      </form>
    </div>
  )
}
