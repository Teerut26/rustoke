import { createRoot } from 'react-dom/client'
import { App } from './App'
import { startRemote } from './store'
import './styles.css'

const root = document.getElementById('root')!

startRemote().then(
  () => createRoot(root).render(<App />),
  () => {
    root.textContent = 'เปิดรีโมทไม่สำเร็จ ลองรีเฟรชหน้า หรืออัปเดตเบราว์เซอร์'
  },
)
