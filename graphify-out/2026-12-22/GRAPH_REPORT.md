# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 87 files · ~53,819 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1527 nodes · 3890 edges · 78 communities (57 shown, 21 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 316 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5205fb5f`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- player_bar.rs
- config.rs
- Lyrics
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
- .youtube_download_audio
- install
- paths.rs
- pipeline.rs
- widgets.rs
- LyricsDialog
- Producer
- text
- install_runtime
- super
- EngineHandle
- heading
- demucs.rs
- build-linux.sh
- main.rs
- build-macos.sh
- version.sh
- Song
- install_card
- queue_row
- install
- spawn_reader
- Sync
- .spawn_bg
- QrPanel
- App.tsx
- Remote
- String
- devDependencies
- AddDialog
- compilerOptions
- browser.rs
- api.rs
- Model
- build.rs
- tests.rs
- .reload_song_lyrics
- rustoke-remote
- remote.rs
- sine

## God Nodes (most connected - your core abstractions)
1. `text()` - 50 edges
2. `Shared` - 47 edges
3. `Song` - 38 edges
4. `EngineHandle` - 35 edges
5. `SnapshotShared` - 29 edges
6. `InstallError` - 28 edges
7. `Lyrics` - 28 edges
8. `AddDialog` - 26 edges
9. `EngineState` - 25 edges
10. `heading()` - 25 edges

## Surprising Connections (you probably didn't know these)
- `NowPlaying` --references--> `String`  [EXTRACTED]
  web/wasm/src/api.rs → src/installer/mod.rs
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs
- `only_the_owner_gets_the_remote()` --calls--> `song()`  [INFERRED]
  web/wasm/src/tests.rs → src/state/queue.rs
- `device_poll_and_refresh_against_mock()` --calls--> `post()`  [INFERRED]
  src/youtube_auth/mod.rs → web/wasm/src/browser.rs
- `env()` --references--> `String`  [EXTRACTED]
  build.rs → src/installer/mod.rs

## Import Cycles
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (78 total, 21 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.17
Nodes (18): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+10 more)

### Community 1 - "Shared"
Cohesion: 0.05
Nodes (30): AsyncMutex, Handle, Notify, History, HistoryEntry, Option, PathBuf, SearchResult (+22 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.24
Nodes (20): Slider, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R (+12 more)

### Community 3 - "config.rs"
Cohesion: 0.11
Nodes (35): I, clamp_parallel_separations(), Config, defaults_are_sane(), env_value(), help_text(), load_demucs_model_from(), load_parallel_separations_from() (+27 more)

### Community 4 - "Lyrics"
Cohesion: 0.05
Nodes (50): arc, Iterator, best_from_items(), candidates_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles() (+42 more)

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
Cohesion: 0.18
Nodes (15): egui, FontDefinitions, FontFamily, FontId, paint(), Context, Rect, bold() (+7 more)

### Community 17 - "streams.rs"
Cohesion: 0.11
Nodes (24): director_loop(), Arc, FnOnce, Option, Self, Send, Shared, StereoFrame (+16 more)

### Community 22 - "consumer.rs"
Cohesion: 0.18
Nodes (13): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+5 more)

### Community 25 - "download.rs"
Cohesion: 0.06
Nodes (67): get, HeaderMap, InnertubeError, RequestBuilder, router, backoff(), check_cancelled(), convert_to_wav() (+59 more)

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
Nodes (56): AtomicUsize, AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock() (+48 more)

### Community 34 - "video.rs"
Cohesion: 0.13
Nodes (19): Child, FrameWaker, ActiveDecoder, Decoder, PlayerCtl, Arc, AtomicBool, ColorImage (+11 more)

### Community 35 - "EngineState"
Cohesion: 0.15
Nodes (14): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), realtime_stretcher_starts_and_finishes() (+6 more)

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
Cohesion: 0.19
Nodes (22): AsRef, P, acquire(), check_cancelled(), fetch_lyrics(), fmt_dur(), fmt_size(), prepare_song() (+14 more)

### Community 40 - "widgets.rs"
Cohesion: 0.17
Nodes (27): card_frame(), centered_block(), centered_label(), centered_row(), fmt_time(), modal(), result_row(), results_list() (+19 more)

### Community 41 - "LyricsDialog"
Cohesion: 0.10
Nodes (29): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+21 more)

### Community 42 - "Producer"
Cohesion: 0.27
Nodes (9): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex (+1 more)

### Community 43 - "text"
Cohesion: 0.21
Nodes (17): Button, Ui, candidate_row(), Ui, alpha(), Color32, badge(), choice_btn() (+9 more)

### Community 44 - "install_runtime"
Cohesion: 0.22
Nodes (18): SherpaModel, file_ready(), sherpa_available(), sherpa_model_ready(), sherpa_ready_for(), spleeter_accompaniment_path(), spleeter_model_dir(), spleeter_vocals_path() (+10 more)

### Community 45 - "super"
Cohesion: 0.07
Nodes (31): SemaphorePermit, decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence() (+23 more)

### Community 46 - "EngineHandle"
Cohesion: 0.24
Nodes (3): EngineHandle, FnOnce, Path

### Community 47 - "heading"
Cohesion: 0.30
Nodes (13): RichText, cheers_section(), login_code_card(), parallel_section(), Option, Self, Ui, View (+5 more)

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (15): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+7 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "main.rs"
Cohesion: 0.31
Nodes (12): exit, bind_port(), main(), print_headless_info(), Arc, Shared, TcpListener, UnboundedReceiver (+4 more)

### Community 54 - "Song"
Cohesion: 0.05
Nodes (56): header(), lyrics_view(), Context, Option, Shared, TextureHandle, Ui, View (+48 more)

### Community 55 - "install_card"
Cohesion: 0.21
Nodes (18): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+10 more)

### Community 56 - "queue_row"
Cohesion: 0.38
Nodes (10): Requests, empty_queue(), queue_row(), Color32, Option, Ui, View, show() (+2 more)

### Community 57 - "install"
Cohesion: 0.60
Nodes (5): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared

### Community 58 - "spawn_reader"
Cohesion: 0.33
Nodes (6): AsyncRead, Option, Send, UnboundedSender, spawn_reader(), Unpin

### Community 59 - "Sync"
Cohesion: 0.50
Nodes (3): Fn, Send, Sync

### Community 61 - "QrPanel"
Cohesion: 0.10
Nodes (26): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+18 more)

### Community 64 - "App.tsx"
Cohesion: 0.09
Nodes (27): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+19 more)

### Community 65 - "Remote"
Cohesion: 0.14
Nodes (9): Function, Rc, RefCell, App, Remote, FnOnce, Into, Self (+1 more)

### Community 66 - "String"
Cohesion: 0.16
Nodes (34): From, String, added_message(), fmt_time(), key_text(), looks_like_url(), mode_hint(), mode_label() (+26 more)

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
Cohesion: 0.18
Nodes (16): Install, Deps, FailedItem, HistoryEntry, Install, Me, NowPlaying, QueueItem (+8 more)

### Community 73 - "Model"
Cohesion: 0.19
Nodes (10): Model, Default, HashSet, Into, Option, SearchResult, Self, State (+2 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (10): env(), main(), modified(), npm(), Command, Option, Path, run() (+2 more)

### Community 76 - "tests.rs"
Cohesion: 0.36
Nodes (7): a_full_quota_disables_results(), download_status_shows_progress_and_time(), missing_tools_are_reported(), model(), only_the_owner_gets_the_remote(), render(), Value

### Community 84 - "remote.rs"
Cohesion: 0.25
Nodes (6): Cell, deserialize, Refresh, SearchResult, Vec, SearchResp

### Community 85 - "sine"
Cohesion: 0.67
Nodes (3): StereoFrame, Vec, sine()

## Knowledge Gaps
- **62 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+57 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `Lyrics`, `server.rs`, `installer/mod.rs`, `media.rs`, `theme.rs`, `streams.rs`, `download.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `EngineState`, `.youtube_download_audio`, `install`, `paths.rs`, `pipeline.rs`, `widgets.rs`, `LyricsDialog`, `text`, `install_runtime`, `super`, `EngineHandle`, `heading`, `demucs.rs`, `main.rs`, `Song`, `queue_row`, `spawn_reader`, `QrPanel`, `Remote`, `AddDialog`, `browser.rs`, `api.rs`, `Model`, `build.rs`, `.reload_song_lyrics`?**
  _High betweenness centrality (0.561) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `String`, `Producer`, `EngineHandle`, `consumer.rs`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `String`, `config.rs`, `.youtube_download_audio`, `video.rs`, `installer/mod.rs`, `super`, `EngineHandle`, `Song`, `.spawn_bg`, `QrPanel`?**
  _High betweenness centrality (0.046) - this node is a cross-community bridge._
- **Are the 35 inferred relationships involving `text()` (e.g. with `.contents()` and `.key_selector()`) actually correct?**
  _`text()` has 35 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _62 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.05384150030248034 - nodes in this community are weakly interconnected._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10569105691056911 - nodes in this community are weakly interconnected._