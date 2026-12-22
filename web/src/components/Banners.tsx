import { LoaderCircle, TriangleAlert, WifiOff } from 'lucide-react'
import { remote } from '../store'
import type { View } from '../types'

export function Banners({ view }: { view: View }) {
  const { install } = view
  return (
    <>
      {view.offline && (
        <div className="banner error" role="alert">
          <WifiOff size={16} aria-hidden />
          การเชื่อมต่อขาดหาย กำลังลองเชื่อมต่อใหม่...
        </div>
      )}
      {view.dep_warning && (
        <div className="banner">
          <TriangleAlert size={16} aria-hidden />
          {view.dep_warning}
        </div>
      )}
      {install && (
        <section className="card">
          <div className="install-head">
            {install.installing ? (
              <LoaderCircle size={16} className="spin" aria-hidden />
            ) : (
              <TriangleAlert size={16} aria-hidden />
            )}
            <span>{install.message}</span>
            {install.installing && <span className="install-pct">{install.progress}%</span>}
          </div>
          {install.installing && (
            <div className="bar">
              <div style={{ width: `${install.progress}%` }} />
            </div>
          )}
          {install.installing && install.detail && <div className="install-detail">{install.detail}</div>}
          {!install.installing && install.error && <div className="error-text">{install.error}</div>}
          <button
            type="button"
            className={install.installing ? 'btn ghost wide' : 'btn primary wide'}
            disabled={install.busy}
            onClick={() => (install.installing ? remote.install_cancel() : remote.install_retry())}
          >
            {install.installing ? 'ยกเลิกการติดตั้ง' : 'ลองติดตั้งอีกครั้ง'}
          </button>
        </section>
      )}
    </>
  )
}
