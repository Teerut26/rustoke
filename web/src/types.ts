// Mirrors `View` in wasm/src/view.rs.

export type Mode = 'karaoke' | 'video' | 'video_karaoke' | 'midi'

export interface Install {
  installing: boolean
  message: string
  progress: number
  error: string
  busy: boolean
}

export interface Result {
  video_id: string
  cover: string | null
  title: string
  meta: string[]
  button: 'add' | 'added' | 'full' | 'adding'
}

export interface Recommend {
  sections: { title: string; songs: Result[] }[]
  can_shuffle: boolean
}

export type Kind = 'songs' | 'albums' | 'artists' | 'playlists'

export interface Search {
  query: string
  submit_label: string
  busy: boolean
  is_url: boolean
  mode: Mode
  mode_hint: string
  has_midi: boolean
  key: string
  quota_left: number | null
  quota_limit: number | null
  status: string | null
  status_tone: 'info' | 'ok' | 'error'
  link_choice: boolean
  playlist: { title: string; count: number; truncated: boolean; can_go_back: boolean; remaining: number } | null
  results: Result[]
  kind: Kind
  collections: { title: string; subtitle: string }[]
  more: 'idle' | 'loading' | 'failed' | null
  spelling: { query: string; applied: boolean } | null
  suggestions: string[]
  recommend: Recommend | null
  can_go_home: boolean
}

export interface RemoteControls {
  ready: boolean
  key: string
  speed: string
  vocal: string | null
  vocal_label: string
  lyrics: string | null
}

export interface NowPlaying {
  id: string
  cover: string | null
  title: string
  meta: string[]
  is_mine: boolean
  mode: string
  duration: string
  paused: boolean
  remote: RemoteControls | null
}

export interface Radio {
  cover: string | null
  title: string
  meta: string[]
  hint: string
  is_mine: boolean
  styles: { title: string; selected: boolean; loading: boolean }[]
}

export interface QueueSong {
  id: string
  cover: string | null
  title: string
  meta: string[]
  status: string
  status_tone: 'ready' | 'queued' | 'working'
  working: boolean
  progress: number | null
  is_mine: boolean
  movable: boolean
  can_up: boolean
  can_down: boolean
  removing: boolean
}

export interface View {
  user_name: string
  offline: boolean
  dep_warning: string | null
  install: Install | null
  search: Search
  now: NowPlaying | null
  cheers: boolean
  radio: Radio | null
  can_start_radio: boolean
  queue: QueueSong[]
  failed: { id: string; title: string; error: string; removing: boolean }[]
  history: { cover: string | null; title: string; meta: string[] }[]
  name_dialog: { title: string; initial: string; error: string; can_cancel: boolean } | null
  toast: { id: number; message: string; error: boolean } | null
}
