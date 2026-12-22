# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 89 files · ~60,455 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1663 nodes · 4314 edges · 85 communities (66 shown, 19 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 335 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d7bfbaf8`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- player_bar.rs
- config.rs
- queue.rs
- server.rs
- Rustoke 🎤
- installer/mod.rs
- push-tag.sh
- media.rs
- align
- rustoke
- theme.rs
- asyncbufreadext
- bufreader
- devicetrait
- fromsample
- src/lyrics.rs
- hosttrait
- layout
- margin
- options
- consumer.rs
- path
- pathbuf
- download.rs
- row
- process.rs
- super
- sizedsample
- streamtrait
- stroke
- vec2
- youtube_auth/mod.rs
- video.rs
- EngineState
- .youtube_download_audio
- install
- paths.rs
- .open_video_streams
- widgets.rs
- youtube/mod.rs
- Song
- RustokeApp
- install_runtime
- decode.rs
- EngineHandle
- text
- demucs.rs
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- QrPanel
- install_card
- queue_row
- install
- spawn_reader
- YuvPicture
- Limiter
- view.rs
- window.rs
- .drop
- App.tsx
- .update
- text.rs
- devDependencies
- AddDialog
- compilerOptions
- browser.rs
- String
- Reactions
- Model
- state/mod.rs
- build.rs
- .new
- History
- lyrics_sync.rs
- Lyrics
- rustoke-remote
- main.rs
- Producer
- TempDir

## God Nodes (most connected - your core abstractions)
1. `Shared` - 53 edges
2. `text()` - 52 edges
3. `Song` - 41 edges
4. `EngineHandle` - 35 edges
5. `SnapshotShared` - 29 edges
6. `AddDialog` - 29 edges
7. `InstallError` - 28 edges
8. `Lyrics` - 28 edges
9. `heading()` - 27 edges
10. `EngineState` - 25 edges

## Surprising Connections (you probably didn't know these)
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs
- `device_poll_and_refresh_against_mock()` --calls--> `post()`  [INFERRED]
  src/youtube_auth/mod.rs → web/wasm/src/browser.rs
- `env()` --references--> `String`  [EXTRACTED]
  build.rs → src/installer/mod.rs
- `RustokeApp` --implements--> `App`  [EXTRACTED]
  src/gui/mod.rs → web/wasm/src/remote.rs
- `NowPlaying` --references--> `String`  [EXTRACTED]
  web/wasm/src/api.rs → src/installer/mod.rs

## Import Cycles
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (85 total, 19 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.13
Nodes (21): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+13 more)

### Community 1 - "Shared"
Cohesion: 0.08
Nodes (10): AsyncMutex, Handle, Notify, AtomicUsize, Client, Mutex, OnceLock, Semaphore (+2 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.25
Nodes (19): Slider, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R (+11 more)

### Community 3 - "config.rs"
Cohesion: 0.06
Nodes (58): I, clamp_parallel_separations(), Config, defaults_are_sane(), env_value(), help_text(), load_demucs_model_from(), load_parallel_separations_from() (+50 more)

### Community 4 - "queue.rs"
Cohesion: 0.06
Nodes (54): AsRef, P, PlayMode, acquire(), check_cancelled(), fetch_lyrics(), fmt_dur(), fmt_size() (+46 more)

### Community 5 - "server.rs"
Cohesion: 0.14
Nodes (39): ApiError, Html, Query, api_control(), api_install_cancel(), api_install_retry(), api_playlist(), api_queue() (+31 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.10
Nodes (19): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+11 more)

### Community 7 - "installer/mod.rs"
Cohesion: 0.21
Nodes (19): cancel(), finish_failed(), finish_success(), install_missing(), install_tool(), InstallDto, InstallState, InstallStatus (+11 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "media.rs"
Cohesion: 0.08
Nodes (34): check_dependencies(), CmdError, Deps, move_file(), CancellationToken, Duration, Option, Path (+26 more)

### Community 12 - "theme.rs"
Cohesion: 0.15
Nodes (20): egui, FontDefinitions, FontFamily, FontId, paint(), Context, Rect, handle_fullscreen() (+12 more)

### Community 17 - "src/lyrics.rs"
Cohesion: 0.09
Nodes (41): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+33 more)

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (14): ordering, AudioChunk, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Receiver, Self, StereoFrame, Vec (+6 more)

### Community 25 - "download.rs"
Cohesion: 0.09
Nodes (46): get, HeaderMap, RequestBuilder, router, backoff(), check_cancelled(), convert_to_wav(), create_error() (+38 more)

### Community 26 - "row"
Cohesion: 0.36
Nodes (7): HistoryPanel, row(), HistoryEntry, Option, Ui, View, artist_or_default()

### Community 27 - "process.rs"
Cohesion: 0.14
Nodes (30): Display, E, ExitStatus, IntoIterator, Range, InstallError, clean_line(), Download (+22 more)

### Community 28 - "super"
Cohesion: 0.11
Nodes (15): AtomicU32, AudioConsumer, Option, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool (+7 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (56): AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code() (+48 more)

### Community 34 - "video.rs"
Cohesion: 0.07
Nodes (37): Child, FrameWaker, Read, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks() (+29 more)

### Community 35 - "EngineState"
Cohesion: 0.16
Nodes (14): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), realtime_stretcher_starts_and_finishes() (+6 more)

### Community 36 - ".youtube_download_audio"
Cohesion: 0.21
Nodes (15): karaoke_query(), live_refused_sessions_are_replaced(), Arc, CancellationToken, Innertube, Instant, Option, Path (+7 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.18
Nodes (30): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), file_ready(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python() (+22 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.16
Nodes (17): SongVideo, director_loop(), NotStarted, Arc, FnOnce, From, Future, Option (+9 more)

### Community 40 - "widgets.rs"
Cohesion: 0.12
Nodes (41): Button, RichText, Ui, candidate_row(), Ui, alpha(), Color32, badge() (+33 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (28): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+20 more)

### Community 42 - "Song"
Cohesion: 0.12
Nodes (7): Arc, Instant, PathBuf, sing_ms(), Song, SongStatus, synced_line_timing()

### Community 43 - "RustokeApp"
Cohesion: 0.18
Nodes (14): CreationContext, repaint_delay(), Arc, Context, Duration, Frame, Option, Self (+6 more)

### Community 44 - "install_runtime"
Cohesion: 0.30
Nodes (13): ensure_sherpa_ready(), install_model(), install_runtime(), place_model(), Arc, CancellationToken, Path, Shared (+5 more)

### Community 45 - "decode.rs"
Cohesion: 0.21
Nodes (15): decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence(), Error (+7 more)

### Community 46 - "EngineHandle"
Cohesion: 0.23
Nodes (3): EngineHandle, FnOnce, Path

### Community 47 - "text"
Cohesion: 0.30
Nodes (16): cheers_section(), login_code_card(), parallel_section(), queue_limit_section(), Option, Self, Ui, View (+8 more)

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (15): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+7 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.22
Nodes (17): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, TextureHandle (+9 more)

### Community 54 - "QrPanel"
Cohesion: 0.10
Nodes (28): serialize, Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option (+20 more)

### Community 55 - "install_card"
Cohesion: 0.20
Nodes (20): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+12 more)

### Community 56 - "queue_row"
Cohesion: 0.27
Nodes (14): Requests, empty_queue(), queue_row(), Color32, Option, Ui, View, show() (+6 more)

### Community 57 - "install"
Cohesion: 0.60
Nodes (5): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared

### Community 58 - "spawn_reader"
Cohesion: 0.33
Nodes (6): AsyncRead, Option, Send, UnboundedSender, spawn_reader(), Unpin

### Community 59 - "YuvPicture"
Cohesion: 0.19
Nodes (15): BindGroup, RenderPipeline, Sampler, converts_bt709_colours(), first_pixel(), render_state(), Drop, Option (+7 more)

### Community 60 - "Limiter"
Cohesion: 0.18
Nodes (11): SemaphorePermit, limit_can_change_while_permits_are_held(), Limiter, Permit, AcquireError, Drop, Mutex, Option (+3 more)

### Community 61 - "view.rs"
Cohesion: 0.30
Nodes (16): dep_warning(), FailedView, HistoryView, install(), InstallView, NameDialog, NowView, PlaylistView (+8 more)

### Community 62 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 63 - ".drop"
Cohesion: 0.21
Nodes (4): Control, Self, Shared, shift()

### Community 64 - "App.tsx"
Cohesion: 0.09
Nodes (27): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+19 more)

### Community 65 - ".update"
Cohesion: 0.11
Nodes (15): Cell, deserialize, Function, Rc, RefCell, App, Refresh, Remote (+7 more)

### Community 66 - "text.rs"
Cohesion: 0.17
Nodes (19): added_message(), fmt_time(), key_text(), link_kind(), LinkKind, looks_like_url(), mode_hint(), mode_label() (+11 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.17
Nodes (17): Action, AddDialog, Msg, Arc, Context, Future, HashSet, Into (+9 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), every(), get(), is_visible(), load(), new_client_id() (+10 more)

### Community 71 - "String"
Cohesion: 0.13
Nodes (24): Install, From, Self, String, tail_text(), Option, Shared, strip_ansi() (+16 more)

### Community 72 - "Reactions"
Cohesion: 0.17
Nodes (10): clean_name(), cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec (+2 more)

### Community 73 - "Model"
Cohesion: 0.18
Nodes (11): Model, PlaylistInfo, Default, HashSet, Into, Option, SearchResult, Self (+3 more)

### Community 74 - "state/mod.rs"
Cohesion: 0.18
Nodes (10): detect_local_ip(), CancellationToken, Default, Deps, HashMap, HistoryEntry, Innertube, Option (+2 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (10): env(), main(), modified(), npm(), Command, Option, Path, run() (+2 more)

### Community 76 - ".new"
Cohesion: 0.43
Nodes (3): Arc, Self, UnboundedSender

### Community 77 - "History"
Cohesion: 0.21
Nodes (7): History, HistoryEntry, Option, PathBuf, SearchResult, Self, Vec

### Community 78 - "lyrics_sync.rs"
Cohesion: 0.18
Nodes (15): arc, Iterator, best_shift(), estimate_offset_ms(), finds_a_late_or_early_vocal(), frame_db(), lyrics(), Error (+7 more)

### Community 79 - "Lyrics"
Cohesion: 0.26
Nodes (6): Lyrics, Playlist, Option, Self, Vec, SearchResult

### Community 82 - "main.rs"
Cohesion: 0.27
Nodes (12): exit, mpsc, bind_port(), main(), print_headless_info(), Arc, Shared, TcpListener (+4 more)

### Community 83 - "Producer"
Cohesion: 0.27
Nodes (9): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex (+1 more)

### Community 84 - "TempDir"
Cohesion: 0.38
Nodes (4): Drop, PathBuf, Self, TempDir

## Knowledge Gaps
- **62 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+57 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `queue.rs`, `server.rs`, `installer/mod.rs`, `media.rs`, `src/lyrics.rs`, `download.rs`, `process.rs`, `super`, `youtube_auth/mod.rs`, `video.rs`, `EngineState`, `.youtube_download_audio`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `Song`, `install_runtime`, `decode.rs`, `EngineHandle`, `text`, `demucs.rs`, `stage.rs`, `QrPanel`, `install_card`, `queue_row`, `spawn_reader`, `view.rs`, `window.rs`, `.drop`, `.update`, `text.rs`, `AddDialog`, `browser.rs`, `Reactions`, `Model`, `state/mod.rs`, `build.rs`, `.new`, `History`, `Lyrics`, `main.rs`?**
  _High betweenness centrality (0.567) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `super` to `output.rs`, `Producer`, `EngineHandle`, `String`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Why does `RustokeApp` connect `RustokeApp` to `output.rs`, `.update`, `AddDialog`, `text`, `src/lyrics.rs`, `stage.rs`, `QrPanel`, `row`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **Are the 37 inferred relationships involving `text()` (e.g. with `.contents()` and `.key_selector()`) actually correct?**
  _`text()` has 37 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _62 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.08307692307692308 - nodes in this community are weakly interconnected._