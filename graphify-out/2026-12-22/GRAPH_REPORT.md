# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 85 files · ~51,285 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1474 nodes · 3776 edges · 82 communities (62 shown, 20 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 309 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `8a41ac83`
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
- text
- process.rs
- SnapshotShared
- sizedsample
- streamtrait
- stroke
- vec2
- youtube_auth/mod.rs
- video.rs
- EngineState
- super
- install
- paths.rs
- pipeline.rs
- widgets.rs
- LyricsDialog
- Producer
- row
- install_runtime
- decode.rs
- EngineHandle
- youtube_section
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
- QrPanel
- Reactions
- PlayMode
- App.tsx
- Remote
- String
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
- .new
- remote.rs
- .reload_song_lyrics
- rustoke-remote

## God Nodes (most connected - your core abstractions)
1. `text()` - 49 edges
2. `Shared` - 44 edges
3. `EngineHandle` - 35 edges
4. `Song` - 35 edges
5. `SnapshotShared` - 29 edges
6. `InstallError` - 28 edges
7. `AddDialog` - 26 edges
8. `EngineState` - 25 edges
9. `heading()` - 24 edges
10. `Model` - 21 edges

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

## Communities (82 total, 20 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.14
Nodes (20): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+12 more)

### Community 1 - "Shared"
Cohesion: 0.11
Nodes (9): AsyncMutex, Handle, Notify, Client, Mutex, OnceLock, Semaphore, State (+1 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.24
Nodes (20): Slider, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R (+12 more)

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
Cohesion: 0.13
Nodes (21): arc, egui, FontDefinitions, FontFamily, FontId, paint(), Context, Rect (+13 more)

### Community 17 - "streams.rs"
Cohesion: 0.11
Nodes (24): director_loop(), Arc, FnOnce, Option, Self, Send, Shared, StereoFrame (+16 more)

### Community 22 - "consumer.rs"
Cohesion: 0.14
Nodes (16): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+8 more)

### Community 25 - "download.rs"
Cohesion: 0.06
Nodes (67): get, HeaderMap, InnertubeError, RequestBuilder, router, backoff(), check_cancelled(), convert_to_wav() (+59 more)

### Community 26 - "text"
Cohesion: 0.24
Nodes (14): Button, Ui, candidate_row(), Ui, alpha(), Color32, choice_btn(), Into (+6 more)

### Community 27 - "process.rs"
Cohesion: 0.10
Nodes (35): Display, E, ExitStatus, IntoIterator, Item, Range, InstallError, Self (+27 more)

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
Cohesion: 0.16
Nodes (16): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), producer_loop() (+8 more)

### Community 36 - "super"
Cohesion: 0.13
Nodes (18): Control, Self, Shared, shift(), karaoke_query(), Arc, CancellationToken, Innertube (+10 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.18
Nodes (30): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), file_ready(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python() (+22 more)

### Community 39 - "pipeline.rs"
Cohesion: 0.20
Nodes (21): AsRef, SemaphorePermit, acquire(), check_cancelled(), fetch_lyrics(), fmt_dur(), fmt_size(), prepare_song() (+13 more)

### Community 40 - "widgets.rs"
Cohesion: 0.19
Nodes (26): RichText, centered_block(), centered_label(), centered_row(), divider(), fixed_label(), modal(), result_row() (+18 more)

### Community 41 - "LyricsDialog"
Cohesion: 0.10
Nodes (29): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+21 more)

### Community 42 - "Producer"
Cohesion: 0.25
Nodes (7): ChunkSender, Producer, Arc, AtomicBool, Drop, JoinHandle, Mutex

### Community 43 - "row"
Cohesion: 0.36
Nodes (7): HistoryPanel, row(), HistoryEntry, Option, Ui, View, artist_or_default()

### Community 44 - "install_runtime"
Cohesion: 0.31
Nodes (11): SherpaModel, ensure_sherpa_ready(), install_model(), install_runtime(), place_model(), Arc, CancellationToken, Path (+3 more)

### Community 45 - "decode.rs"
Cohesion: 0.21
Nodes (15): S, decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence() (+7 more)

### Community 46 - "EngineHandle"
Cohesion: 0.21
Nodes (3): EngineHandle, FnOnce, Path

### Community 47 - "youtube_section"
Cohesion: 0.29
Nodes (11): cheers_section(), login_code_card(), Option, Self, Ui, View, SettingsPanel, youtube_section() (+3 more)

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
Cohesion: 0.17
Nodes (17): FailedItemDto, GuiQueueItem, MeDto, movable(), NowPlayingDto, progress_view(), QueueItemDto, QueueSnapshot (+9 more)

### Community 55 - "install_card"
Cohesion: 0.20
Nodes (20): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+12 more)

### Community 56 - "heading"
Cohesion: 0.25
Nodes (14): Requests, empty_queue(), queue_row(), Color32, Option, Ui, View, show() (+6 more)

### Community 57 - "install"
Cohesion: 0.60
Nodes (5): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared

### Community 58 - "spawn_reader"
Cohesion: 0.33
Nodes (6): AsyncRead, Option, Send, UnboundedSender, spawn_reader(), Unpin

### Community 59 - "Song"
Cohesion: 0.14
Nodes (10): Lyrics, Arc, Instant, Option, PathBuf, Vec, SearchResult, Song (+2 more)

### Community 60 - "queue.rs"
Cohesion: 0.22
Nodes (15): failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), owner_order(), pick_candidate(), pick_prefers_owner_who_played_longest_ago(), play_next_jumps_the_round_without_changing_it(), round_robin_by_owner_fifo_within_owner() (+7 more)

### Community 61 - "QrPanel"
Cohesion: 0.21
Nodes (12): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+4 more)

### Community 62 - "Reactions"
Cohesion: 0.17
Nodes (10): clean_name(), cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec (+2 more)

### Community 63 - "PlayMode"
Cohesion: 0.19
Nodes (7): PlayMode, Self, clip_or(), Arc, SearchResult, Self, Shared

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

### Community 72 - "History"
Cohesion: 0.21
Nodes (7): History, HistoryEntry, Option, PathBuf, SearchResult, Self, Vec

### Community 73 - "Model"
Cohesion: 0.19
Nodes (10): Model, Default, HashSet, Into, Option, SearchResult, Self, State (+2 more)

### Community 74 - "state/mod.rs"
Cohesion: 0.18
Nodes (11): Cmd, detect_local_ip(), CancellationToken, Default, Deps, HashMap, HistoryEntry, Innertube (+3 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (10): env(), main(), modified(), npm(), Command, Option, Path, run() (+2 more)

### Community 76 - "tests.rs"
Cohesion: 0.36
Nodes (7): a_full_quota_disables_results(), download_status_shows_progress_and_time(), missing_tools_are_reported(), model(), only_the_owner_gets_the_remote(), render(), Value

### Community 77 - ".new"
Cohesion: 0.31
Nodes (3): Arc, Self, UnboundedSender

### Community 78 - "remote.rs"
Cohesion: 0.25
Nodes (6): Cell, deserialize, Refresh, SearchResult, Vec, SearchResp

## Knowledge Gaps
- **62 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+57 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `src/lyrics.rs`, `server.rs`, `installer/mod.rs`, `media.rs`, `streams.rs`, `download.rs`, `text`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `EngineState`, `super`, `install`, `paths.rs`, `pipeline.rs`, `widgets.rs`, `LyricsDialog`, `install_runtime`, `decode.rs`, `EngineHandle`, `youtube_section`, `demucs.rs`, `stage.rs`, `dto.rs`, `install_card`, `heading`, `spawn_reader`, `Song`, `queue.rs`, `QrPanel`, `Reactions`, `PlayMode`, `Remote`, `AddDialog`, `browser.rs`, `api.rs`, `History`, `Model`, `state/mod.rs`, `build.rs`, `.new`, `.reload_song_lyrics`?**
  _High betweenness centrality (0.588) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `String`, `EngineState`, `EngineHandle`, `consumer.rs`?**
  _High betweenness centrality (0.052) - this node is a cross-community bridge._
- **Why does `Model` connect `Model` to `Remote`, `String`, `tests.rs`, `remote.rs`?**
  _High betweenness centrality (0.040) - this node is a cross-community bridge._
- **Are the 34 inferred relationships involving `text()` (e.g. with `.contents()` and `.key_selector()`) actually correct?**
  _`text()` has 34 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _62 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13768115942028986 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.1111111111111111 - nodes in this community are weakly interconnected._