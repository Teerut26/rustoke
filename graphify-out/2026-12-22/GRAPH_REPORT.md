# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 89 files · ~59,380 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1652 nodes · 4266 edges · 84 communities (65 shown, 19 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 332 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5c82d062`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- player_bar.rs
- config.rs
- Song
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
- String
- row
- process.rs
- SnapshotShared
- sizedsample
- streamtrait
- stroke
- vec2
- youtube_auth/mod.rs
- video.rs
- EngineState
- VideoQuality
- install
- paths.rs
- .open_video_streams
- widgets.rs
- LyricsDialog
- text
- RustokeApp
- install_runtime
- decode.rs
- EngineHandle
- heading
- demucs.rs
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- queue.rs
- install_card
- queue_row
- install
- spawn_reader
- YuvPicture
- Limiter
- view.rs
- window.rs
- super
- App.tsx
- .update
- text.rs
- devDependencies
- AddDialog
- compilerOptions
- browser.rs
- api.rs
- Reactions
- Model
- state/mod.rs
- build.rs
- .new
- History
- tests.rs
- tunnel.rs
- rustoke-remote
- util.rs
- deps.rs

## God Nodes (most connected - your core abstractions)
1. `Shared` - 53 edges
2. `text()` - 52 edges
3. `Song` - 40 edges
4. `EngineHandle` - 35 edges
5. `SnapshotShared` - 29 edges
6. `AddDialog` - 29 edges
7. `InstallError` - 28 edges
8. `Lyrics` - 28 edges
9. `heading()` - 27 edges
10. `EngineState` - 25 edges

## Surprising Connections (you probably didn't know these)
- `NowPlaying` --references--> `String`  [EXTRACTED]
  web/wasm/src/api.rs → src/installer/mod.rs
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs
- `env()` --references--> `String`  [EXTRACTED]
  build.rs → src/installer/mod.rs
- `RustokeApp` --implements--> `App`  [EXTRACTED]
  src/gui/mod.rs → web/wasm/src/remote.rs
- `FailedItem` --references--> `String`  [EXTRACTED]
  web/wasm/src/api.rs → src/installer/mod.rs

## Import Cycles
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (84 total, 19 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.14
Nodes (20): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+12 more)

### Community 1 - "Shared"
Cohesion: 0.09
Nodes (10): AsyncMutex, Handle, Notify, AtomicUsize, Client, Mutex, OnceLock, Semaphore (+2 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.29
Nodes (17): column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R, Rect (+9 more)

### Community 3 - "config.rs"
Cohesion: 0.10
Nodes (40): I, clamp_parallel_separations(), defaults_are_sane(), env_value(), help_text(), load_demucs_model_from(), load_parallel_separations_from(), load_queue_limit_from() (+32 more)

### Community 4 - "Song"
Cohesion: 0.05
Nodes (50): arc, AsRef, Iterator, P, best_shift(), estimate_offset_ms(), finds_a_late_or_early_vocal(), frame_db() (+42 more)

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
Cohesion: 0.23
Nodes (15): check_dependencies(), CmdError, Deps, move_file(), CancellationToken, Duration, Option, Path (+7 more)

### Community 12 - "theme.rs"
Cohesion: 0.15
Nodes (20): egui, FontDefinitions, FontFamily, FontId, paint(), Context, Rect, handle_fullscreen() (+12 more)

### Community 17 - "src/lyrics.rs"
Cohesion: 0.16
Nodes (25): best_from_items(), candidates_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title(), fetch_lyrics() (+17 more)

### Community 22 - "consumer.rs"
Cohesion: 0.14
Nodes (16): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+8 more)

### Community 25 - "String"
Cohesion: 0.06
Nodes (80): get, HeaderMap, InnertubeError, RequestBuilder, router, Config, Default, From (+72 more)

### Community 26 - "row"
Cohesion: 0.36
Nodes (7): HistoryPanel, row(), HistoryEntry, Option, Ui, View, artist_or_default()

### Community 27 - "process.rs"
Cohesion: 0.10
Nodes (35): Display, E, ExitStatus, IntoIterator, Range, InstallError, Self, clean_line() (+27 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.13
Nodes (11): AtomicU32, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex (+3 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (55): AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, live_request_device_code(), load_initial_state() (+47 more)

### Community 34 - "video.rs"
Cohesion: 0.07
Nodes (38): Child, FrameWaker, Read, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks() (+30 more)

### Community 35 - "EngineState"
Cohesion: 0.15
Nodes (15): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), realtime_stretcher_starts_and_finishes() (+7 more)

### Community 36 - "VideoQuality"
Cohesion: 0.10
Nodes (28): karaoke_query(), Arc, CancellationToken, Innertube, Instant, Option, Path, PathBuf (+20 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.22
Nodes (23): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python(), managed_ffmpeg_path() (+15 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.11
Nodes (27): exit, mpsc, SongVideo, bind_port(), main(), print_headless_info(), Arc, Shared (+19 more)

### Community 40 - "widgets.rs"
Cohesion: 0.16
Nodes (28): RichText, Slider, centered_block(), centered_label(), centered_row(), fixed_label(), level_slider(), modal() (+20 more)

### Community 41 - "LyricsDialog"
Cohesion: 0.21
Nodes (15): Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future, Into (+7 more)

### Community 42 - "text"
Cohesion: 0.19
Nodes (19): Button, Option, Ui, Action, candidate_row(), Ui, alpha(), Color32 (+11 more)

### Community 43 - "RustokeApp"
Cohesion: 0.18
Nodes (14): CreationContext, repaint_delay(), Arc, Context, Duration, Frame, Option, Self (+6 more)

### Community 44 - "install_runtime"
Cohesion: 0.22
Nodes (18): SherpaModel, file_ready(), sherpa_available(), sherpa_model_ready(), sherpa_ready_for(), spleeter_accompaniment_path(), spleeter_model_dir(), spleeter_vocals_path() (+10 more)

### Community 45 - "decode.rs"
Cohesion: 0.21
Nodes (15): decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence(), Error (+7 more)

### Community 46 - "EngineHandle"
Cohesion: 0.13
Nodes (12): ChunkSender, EngineHandle, Producer, producer_loop(), Arc, AtomicBool, Drop, FnOnce (+4 more)

### Community 47 - "heading"
Cohesion: 0.35
Nodes (13): cheers_section(), login_code_card(), parallel_section(), queue_limit_section(), Option, Self, Ui, View (+5 more)

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (15): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+7 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.22
Nodes (17): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, TextureHandle (+9 more)

### Community 54 - "queue.rs"
Cohesion: 0.05
Nodes (51): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+43 more)

### Community 55 - "install_card"
Cohesion: 0.19
Nodes (21): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+13 more)

### Community 56 - "queue_row"
Cohesion: 0.31
Nodes (12): Requests, empty_queue(), queue_row(), Color32, Option, Ui, View, show() (+4 more)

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
Cohesion: 0.27
Nodes (17): serialize, dep_warning(), FailedView, HistoryView, install(), InstallView, NameDialog, NowView (+9 more)

### Community 62 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 63 - "super"
Cohesion: 0.19
Nodes (5): Control, Self, Shared, shift(), super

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
Nodes (16): Action, AddDialog, Msg, Arc, Context, Future, HashSet, Into (+8 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "browser.rs"
Cohesion: 0.18
Nodes (19): RequestInit, device_poll_and_refresh_against_mock(), after(), confirm(), every(), get(), is_visible(), load() (+11 more)

### Community 71 - "api.rs"
Cohesion: 0.18
Nodes (17): Install, Deps, FailedItem, HistoryEntry, Install, Me, NowPlaying, Playlist (+9 more)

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
Cohesion: 0.31
Nodes (3): Arc, Self, UnboundedSender

### Community 77 - "History"
Cohesion: 0.21
Nodes (7): History, HistoryEntry, Option, PathBuf, SearchResult, Self, Vec

### Community 78 - "tests.rs"
Cohesion: 0.24
Nodes (9): preparation_follows_playing_order(), song(), a_full_quota_disables_results(), download_status_shows_progress_and_time(), missing_tools_are_reported(), model(), only_the_owner_gets_the_remote(), render() (+1 more)

### Community 79 - "tunnel.rs"
Cohesion: 0.32
Nodes (10): extract_cloudflare_url(), is_error_line(), publish(), Arc, Option, Shared, run_tunnel(), supervise() (+2 more)

### Community 82 - "util.rs"
Cohesion: 0.20
Nodes (7): tail_text(), find_file(), Option, Path, PathBuf, strip_ansi(), truncate_chars()

### Community 83 - "deps.rs"
Cohesion: 0.43
Nodes (7): check_and_publish(), dependency_check_task(), refresh_dependencies(), Arc, Deps, Option, Shared

## Knowledge Gaps
- **62 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+57 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `Song`, `server.rs`, `installer/mod.rs`, `media.rs`, `src/lyrics.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `EngineState`, `VideoQuality`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `LyricsDialog`, `text`, `install_runtime`, `decode.rs`, `EngineHandle`, `heading`, `demucs.rs`, `stage.rs`, `queue.rs`, `install_card`, `queue_row`, `spawn_reader`, `view.rs`, `window.rs`, `super`, `.update`, `text.rs`, `AddDialog`, `browser.rs`, `api.rs`, `Reactions`, `Model`, `state/mod.rs`, `build.rs`, `.new`, `History`, `tunnel.rs`, `util.rs`?**
  _High betweenness centrality (0.560) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `EngineHandle`, `output.rs`, `consumer.rs`, `String`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `output.rs`, `video.rs`, `VideoQuality`, `installer/mod.rs`, `.open_video_streams`, `Reactions`, `state/mod.rs`, `.new`, `History`, `EngineHandle`, `queue.rs`, `String`, `Limiter`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
- **Are the 37 inferred relationships involving `text()` (e.g. with `.contents()` and `.key_selector()`) actually correct?**
  _`text()` has 37 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _62 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13768115942028986 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.08695652173913043 - nodes in this community are weakly interconnected._