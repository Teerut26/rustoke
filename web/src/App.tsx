import { ListMusic, Mic, Pencil, Search, SlidersHorizontal } from 'lucide-react'
import { useState } from 'react'
import { Banners } from './components/Banners'
import { NameDialog } from './components/NameDialog'
import { NowBar } from './components/NowBar'
import { ThemePicker } from './components/ThemePicker'
import { remote, useView } from './store'
import { QueueTab } from './tabs/QueueTab'
import { RemoteTab } from './tabs/RemoteTab'
import { SearchTab } from './tabs/SearchTab'

const TABS = [
  { id: 'search', label: 'ค้นหา', Icon: Search },
  { id: 'remote', label: 'รีโมท', Icon: SlidersHorizontal },
  { id: 'queue', label: 'คิว', Icon: ListMusic },
] as const

type Tab = (typeof TABS)[number]['id']

export function App() {
  const view = useView()
  const [tab, setTab] = useState<Tab>('search')

  const open = (next: Tab) => {
    setTab(next)
    window.scrollTo(0, 0)
  }

  return (
    <>
      <header className="top">
        <span className="logo">
          <Mic size={18} aria-hidden />
          RUSTOKE
        </span>
        <div className="top-actions">
          <ThemePicker />
          <button type="button" className="chip" title="เปลี่ยนชื่อเล่น" onClick={() => remote.open_name()}>
            <span>{view.user_name || 'ตั้งชื่อเล่น'}</span>
            <Pencil size={14} aria-hidden />
          </button>
        </div>
      </header>

      <main>
        <Banners view={view} />
        {tab === 'search' && <SearchTab search={view.search} canStartRadio={view.can_start_radio} />}
        {tab === 'remote' && <RemoteTab now={view.now} cheers={view.cheers} canStartRadio={view.can_start_radio} />}
        {tab === 'queue' && <QueueTab view={view} />}
      </main>

      <div className="dock">
        {view.toast && (
          <div key={view.toast.id} className={view.toast.error ? 'toast error' : 'toast'} role="status">
            {view.toast.message}
          </div>
        )}
        {view.now && tab !== 'remote' && <NowBar now={view.now} onOpen={() => open('remote')} />}
        <nav className="tabs">
          {TABS.map(({ id, label, Icon }) => (
            <button key={id} type="button" aria-current={tab === id ? 'page' : undefined} onClick={() => open(id)}>
              <span className="tab-icon">
                <Icon size={22} aria-hidden />
                {id === 'queue' && view.queue.length > 0 && <span className="count">{view.queue.length}</span>}
                {id === 'queue' && view.failed.length > 0 && <span className="alert-dot" />}
              </span>
              {label}
            </button>
          ))}
        </nav>
      </div>

      {view.name_dialog && <NameDialog dialog={view.name_dialog} />}
    </>
  )
}
