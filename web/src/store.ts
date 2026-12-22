import { useSyncExternalStore } from 'react'
import type { View } from './types'
import init, { Remote } from './wasm-pkg/remote'

let view: View
const listeners = new Set<() => void>()

/** The Rust side of the page; every button calls into it. */
export let remote: Remote

export async function startRemote() {
  await init()
  remote = new Remote((json: string) => {
    view = JSON.parse(json) as View
    listeners.forEach((notify) => notify())
  })
  remote.start()
  const poll = () => remote.poll()
  document.addEventListener('visibilitychange', poll)
  window.addEventListener('online', poll)
}

function subscribe(notify: () => void) {
  listeners.add(notify)
  return () => listeners.delete(notify)
}

export const useView = () => useSyncExternalStore(subscribe, () => view)
