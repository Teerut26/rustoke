# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 86 files · ~52,575 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1497 nodes · 3822 edges · 85 communities (64 shown, 21 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 309 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `41334132`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- player_bar.rs
- config.rs
- src/lyrics.rs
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
- streams.rs
- hosttrait
- layout
- margin
- options
- consumer.rs
- path
- pathbuf
- download.rs
- small_btn
- process.rs
- SnapshotShared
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
- pipeline.rs
- widgets.rs
- LyricsDialog
- Producer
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
- dto.rs
- install_card
- heading
- install
- spawn_reader
- Song
- queue.rs
- super
- Reactions
- PlayMode
- App.tsx
- Remote
- text.rs
- devDependencies
- AddDialog
- compilerOptions
- browser.rs
- api.rs
- History
- Model
- state/mod.rs
- build.rs
- tests.rs
- lyrics_sync.rs
- view.rs
- String
- rustoke-remote
- Shared
- .spawn_bg
- .history

## God Nodes (most connected - your core abstractions)
1. `text()` - 49 edges
2. `Shared` - 44 edges
3. `Song` - 38 edges
4. `EngineHandle` - 35 edges
5. `SnapshotShared` - 29 edges
6. `InstallError` - 28 edges
7. `AddDialog` - 26 edges
8. `EngineState` - 25 edges
9. `Lyrics` - 25 edges
10. `heading()` - 24 edges

## Surprising Connections (you probably didn't know these)
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs
- `only_the_owner_gets_the_remote()` --calls--> `song()`  [INFERRED]
  web/wasm/src/tests.rs → src/state/queue.rs
- `device_poll_and_refresh_against_mock()` --calls--> `post()`  [INFERRED]
  src/youtube_auth/mod.rs → web/wasm/src/browser.rs
- `env()` --references--> `String`  [EXTRACTED]
  build.rs → src/installer/mod.rs
- `RustokeApp` --implements--> `App`  [EXTRACTED]
  src/gui/mod.rs → web/wasm/src/remote.rs

## Import Cycles
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (85 total, 21 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.17
Nodes (18): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+10 more)

### Community 1 - "Shared"
Cohesion: 0.10
Nodes (11): AsyncMutex, Handle, Notify, Arc, Client, Mutex, OnceLock, Self (+3 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.25
Nodes (19): Slider, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R (+11 more)

### Community 3 - "config.rs"
Cohesion: 0.08
Nodes (43): exit, I, Config, defaults_are_sane(), env_value(), help_text(), load_demucs_model_from(), load_saved_demucs_model() (+35 more)

### Community 4 - "src/lyrics.rs"
Cohesion: 0.16
Nodes (25): best_from_items(), candidates_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title(), fetch_lyrics() (+17 more)

### Community 5 - "server.rs"
Cohesion: 0.15
Nodes (36): ApiError, Html, Query, api_control(), api_install_cancel(), api_install_retry(), api_queue(), api_react() (+28 more)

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
Nodes (38): serialize, check_dependencies(), CmdError, Deps, move_file(), CancellationToken, Duration, Option (+30 more)

### Community 12 - "theme.rs"
Cohesion: 0.15
Nodes (20): egui, FontDefinitions, FontFamily, FontId, paint(), Context, Rect, handle_fullscreen() (+12 more)

### Community 17 - "streams.rs"
Cohesion: 0.11
Nodes (24): director_loop(), Arc, FnOnce, Option, Self, Send, Shared, StereoFrame (+16 more)

### Community 22 - "consumer.rs"
Cohesion: 0.18
Nodes (12): ordering, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self, StereoFrame (+4 more)

### Community 25 - "download.rs"
Cohesion: 0.06
Nodes (67): get, HeaderMap, InnertubeError, RequestBuilder, router, backoff(), check_cancelled(), convert_to_wav() (+59 more)

### Community 26 - "small_btn"
Cohesion: 0.19
Nodes (12): Ui, HistoryPanel, row(), HistoryEntry, Option, Ui, View, candidate_row() (+4 more)

### Community 27 - "process.rs"
Cohesion: 0.10
Nodes (35): Display, E, ExitStatus, IntoIterator, Range, InstallError, Self, clean_line() (+27 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.13
Nodes (11): AtomicU32, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex (+3 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (56): AtomicUsize, AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock() (+48 more)

### Community 34 - "video.rs"
Cohesion: 0.11
Nodes (22): Child, FrameWaker, ActiveDecoder, Decoder, PlayerCtl, Arc, AtomicBool, ColorImage (+14 more)

### Community 35 - "EngineState"
Cohesion: 0.15
Nodes (17): AudioChunk, Vec, controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio() (+9 more)

### Community 36 - ".youtube_download_audio"
Cohesion: 0.22
Nodes (13): karaoke_query(), Arc, CancellationToken, Innertube, Instant, Option, Path, PathBuf (+5 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.22
Nodes (23): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python(), managed_ffmpeg_path() (+15 more)

### Community 39 - "pipeline.rs"
Cohesion: 0.20
Nodes (21): AsRef, SemaphorePermit, acquire(), check_cancelled(), fetch_lyrics(), fmt_dur(), fmt_size(), prepare_song() (+13 more)

### Community 40 - "widgets.rs"
Cohesion: 0.14
Nodes (36): Button, RichText, alpha(), Color32, centered_block(), centered_label(), centered_row(), choice_btn() (+28 more)

### Community 41 - "LyricsDialog"
Cohesion: 0.19
Nodes (16): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+8 more)

### Community 42 - "Producer"
Cohesion: 0.27
Nodes (9): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex (+1 more)

### Community 43 - "RustokeApp"
Cohesion: 0.18
Nodes (14): repaint_delay(), Arc, Context, Duration, Frame, Option, Self, Shared (+6 more)

### Community 44 - "install_runtime"
Cohesion: 0.22
Nodes (18): SherpaModel, file_ready(), sherpa_available(), sherpa_model_ready(), sherpa_ready_for(), spleeter_accompaniment_path(), spleeter_model_dir(), spleeter_vocals_path() (+10 more)

### Community 45 - "decode.rs"
Cohesion: 0.21
Nodes (15): decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence(), Error (+7 more)

### Community 46 - "EngineHandle"
Cohesion: 0.18
Nodes (4): EngineHandle, FnOnce, Path, Receiver

### Community 47 - "text"
Cohesion: 0.31
Nodes (12): cheers_section(), login_code_card(), Option, Self, Ui, View, SettingsPanel, youtube_section() (+4 more)

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (15): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+7 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.30
Nodes (14): header(), lyrics_view(), Context, Option, Shared, TextureHandle, Ui, View (+6 more)

### Community 54 - "dto.rs"
Cohesion: 0.19
Nodes (16): FailedItemDto, GuiQueueItem, MeDto, NowPlayingDto, progress_view(), QueueItemDto, QueueSnapshot, Deps (+8 more)

### Community 55 - "install_card"
Cohesion: 0.21
Nodes (19): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+11 more)

### Community 56 - "heading"
Cohesion: 0.30
Nodes (13): Requests, empty_queue(), queue_row(), Color32, Option, Ui, View, show() (+5 more)

### Community 57 - "install"
Cohesion: 0.60
Nodes (5): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared

### Community 58 - "spawn_reader"
Cohesion: 0.33
Nodes (6): AsyncRead, Option, Send, UnboundedSender, spawn_reader(), Unpin

### Community 59 - "Song"
Cohesion: 0.12
Nodes (10): Lyrics, Arc, Instant, Option, PathBuf, Vec, SearchResult, Song (+2 more)

### Community 60 - "queue.rs"
Cohesion: 0.23
Nodes (16): movable(), failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), owner_order(), pick_candidate(), pick_prefers_owner_who_played_longest_ago(), play_next_jumps_the_round_without_changing_it() (+8 more)

### Community 61 - "super"
Cohesion: 0.20
Nodes (13): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+5 more)

### Community 62 - "Reactions"
Cohesion: 0.17
Nodes (10): clean_name(), cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec (+2 more)

### Community 63 - "PlayMode"
Cohesion: 0.16
Nodes (7): PlayMode, Self, clip_or(), Arc, SearchResult, Self, Shared

### Community 64 - "App.tsx"
Cohesion: 0.09
Nodes (27): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+19 more)

### Community 65 - "Remote"
Cohesion: 0.11
Nodes (16): Cell, deserialize, Function, Rc, RefCell, App, Refresh, Remote (+8 more)

### Community 66 - "text.rs"
Cohesion: 0.20
Nodes (16): fmt_time(), key_text(), looks_like_url(), mode_hint(), mode_label(), mode_text(), or_youtube(), owner_text() (+8 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.14
Nodes (17): mpsc, Action, AddDialog, Msg, Arc, Context, Future, HashSet (+9 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), every(), get(), is_visible(), load(), new_client_id() (+10 more)

### Community 71 - "api.rs"
Cohesion: 0.20
Nodes (15): Install, Deps, FailedItem, HistoryEntry, Install, Me, QueueItem, Deps (+7 more)

### Community 72 - "History"
Cohesion: 0.21
Nodes (7): History, HistoryEntry, Option, PathBuf, SearchResult, Self, Vec

### Community 73 - "Model"
Cohesion: 0.19
Nodes (10): Model, Default, HashSet, Into, Option, SearchResult, Self, State (+2 more)

### Community 74 - "state/mod.rs"
Cohesion: 0.21
Nodes (10): Cmd, detect_local_ip(), CancellationToken, Default, Deps, HashMap, Innertube, Option (+2 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (10): env(), main(), modified(), npm(), Command, Option, Path, run() (+2 more)

### Community 76 - "tests.rs"
Cohesion: 0.36
Nodes (7): a_full_quota_disables_results(), download_status_shows_progress_and_time(), missing_tools_are_reported(), model(), only_the_owner_gets_the_remote(), render(), Value

### Community 77 - "lyrics_sync.rs"
Cohesion: 0.18
Nodes (15): arc, Iterator, best_shift(), estimate_offset_ms(), finds_a_late_or_early_vocal(), frame_db(), lyrics(), Error (+7 more)

### Community 78 - "view.rs"
Cohesion: 0.33
Nodes (15): dep_warning(), FailedView, HistoryView, install(), InstallView, NameDialog, NowView, QueueView (+7 more)

### Community 79 - "String"
Cohesion: 0.39
Nodes (5): From, String, Option, Shared, NowPlaying

### Community 82 - "Shared"
Cohesion: 0.22
Nodes (4): Control, Self, Shared, shift()

## Knowledge Gaps
- **62 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+57 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `src/lyrics.rs`, `server.rs`, `installer/mod.rs`, `media.rs`, `streams.rs`, `download.rs`, `small_btn`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `EngineState`, `.youtube_download_audio`, `install`, `paths.rs`, `pipeline.rs`, `widgets.rs`, `LyricsDialog`, `install_runtime`, `decode.rs`, `EngineHandle`, `text`, `demucs.rs`, `stage.rs`, `dto.rs`, `heading`, `spawn_reader`, `Song`, `queue.rs`, `super`, `Reactions`, `PlayMode`, `Remote`, `text.rs`, `AddDialog`, `browser.rs`, `api.rs`, `History`, `Model`, `state/mod.rs`, `build.rs`, `view.rs`, `Shared`?**
  _High betweenness centrality (0.580) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `Producer`, `EngineHandle`, `String`, `consumer.rs`?**
  _High betweenness centrality (0.051) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `video.rs`, `config.rs`, `.youtube_download_audio`, `installer/mod.rs`, `History`, `state/mod.rs`, `EngineHandle`, `String`, `.spawn_bg`, `.history`, `queue.rs`, `Reactions`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Are the 34 inferred relationships involving `text()` (e.g. with `.contents()` and `.key_selector()`) actually correct?**
  _`text()` has 34 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _62 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.1 - nodes in this community are weakly interconnected._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08313725490196078 - nodes in this community are weakly interconnected._