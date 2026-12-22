# Graph Report - rustoke  (2026-12-23)

## Corpus Check
- 102 files · ~67,574 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1835 nodes · 4819 edges · 92 communities (72 shown, 20 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 380 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `dec925c4`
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
- LyricsDialog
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
- youtube.rs
- install
- paths.rs
- .open_video_streams
- widgets.rs
- youtube/mod.rs
- src/model.rs
- RustokeApp
- Query
- pipeline.rs
- EngineHandle
- heading
- demucs.rs
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- QrPanel
- install_card
- text
- install
- spawn_reader
- YuvPicture
- Limiter
- String
- window.rs
- .drop
- App.tsx
- App
- text.rs
- devDependencies
- AddDialog
- compilerOptions
- browser.rs
- api.rs
- Reactions
- Model
- lyrics_sync.rs
- build.rs
- LyricLine
- History
- Lyrics
- install_runtime
- rustoke-remote
- matching.rs
- search
- super
- parse_lrc
- genie.rs
- musixmatch.rs
- Item
- .reload_song_lyrics
- .new
- tests.rs

## God Nodes (most connected - your core abstractions)
1. `Shared` - 53 edges
2. `text()` - 52 edges
3. `EngineHandle` - 35 edges
4. `AddDialog` - 31 edges
5. `SnapshotShared` - 29 edges
6. `InstallError` - 28 edges
7. `Lyrics` - 28 edges
8. `heading()` - 27 edges
9. `EngineState` - 25 edges
10. `Query` - 24 edges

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

## Communities (92 total, 20 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.14
Nodes (20): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+12 more)

### Community 1 - "Shared"
Cohesion: 0.07
Nodes (16): AsyncMutex, Handle, Notify, AtomicUsize, CancellationToken, Client, Deps, HashMap (+8 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.24
Nodes (20): Slider, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R (+12 more)

### Community 3 - "config.rs"
Cohesion: 0.07
Nodes (54): exit, I, clamp_parallel_separations(), Config, defaults_are_sane(), env_value(), help_text(), load_demucs_model_from() (+46 more)

### Community 4 - "queue.rs"
Cohesion: 0.07
Nodes (42): serialize, PlayMode, FailedItemDto, GuiQueueItem, MeDto, movable(), NowPlayingDto, progress_view() (+34 more)

### Community 5 - "server.rs"
Cohesion: 0.15
Nodes (38): ApiError, Html, api_control(), api_install_cancel(), api_install_retry(), api_playlist(), api_queue(), api_react() (+30 more)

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
Cohesion: 0.07
Nodes (39): check_dependencies(), CmdError, Deps, move_file(), CancellationToken, Duration, Option, Path (+31 more)

### Community 12 - "theme.rs"
Cohesion: 0.15
Nodes (20): egui, FontDefinitions, FontFamily, FontId, paint(), Context, Rect, handle_fullscreen() (+12 more)

### Community 17 - "LyricsDialog"
Cohesion: 0.19
Nodes (16): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+8 more)

### Community 22 - "consumer.rs"
Cohesion: 0.14
Nodes (16): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+8 more)

### Community 25 - "download.rs"
Cohesion: 0.09
Nodes (46): get, HeaderMap, router, backoff(), check_cancelled(), convert_to_wav(), create_error(), download_audio() (+38 more)

### Community 26 - "row"
Cohesion: 0.36
Nodes (7): HistoryPanel, row(), HistoryEntry, Option, Ui, View, artist_or_default()

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (34): Display, E, ExitStatus, IntoIterator, Range, InstallError, Self, clean_line() (+26 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.13
Nodes (11): AtomicU32, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex (+3 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (56): AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code() (+48 more)

### Community 34 - "video.rs"
Cohesion: 0.05
Nodes (53): Child, FrameWaker, Read, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks() (+45 more)

### Community 35 - "EngineState"
Cohesion: 0.15
Nodes (15): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), realtime_stretcher_starts_and_finishes() (+7 more)

### Community 36 - "youtube.rs"
Cohesion: 0.17
Nodes (21): karaoke_query(), live_karaoke_lists_songs_that_load(), live_refused_sessions_are_replaced(), pick_song(), result(), Arc, CancellationToken, Innertube (+13 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.18
Nodes (30): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), file_ready(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python() (+22 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.09
Nodes (33): SongVideo, decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence() (+25 more)

### Community 40 - "widgets.rs"
Cohesion: 0.12
Nodes (36): Event, PointerButton, Pos2, centered_block(), centered_label(), centered_row(), divider(), Field (+28 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.14
Nodes (29): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+21 more)

### Community 42 - "src/model.rs"
Cohesion: 0.12
Nodes (13): countdown_before_intro_and_breaks_only(), hand_timing_moves_the_line_and_those_after_it(), line_wipe_follows_length_and_the_next_line(), LyricWord, Arc, Instant, Into, PathBuf (+5 more)

### Community 43 - "RustokeApp"
Cohesion: 0.17
Nodes (15): CreationContext, repaint_delay(), Arc, Context, Duration, Frame, Option, Self (+7 more)

### Community 44 - "Query"
Cohesion: 0.16
Nodes (21): Query, best(), candidate(), credit_lines_are_dropped(), drop_credits(), fetch_lyrics(), Found, gather() (+13 more)

### Community 45 - "pipeline.rs"
Cohesion: 0.19
Nodes (24): AsRef, P, acquire(), check_cancelled(), fetch_lyrics(), fmt_dur(), fmt_size(), prepare_song() (+16 more)

### Community 46 - "EngineHandle"
Cohesion: 0.13
Nodes (12): ChunkSender, EngineHandle, Producer, producer_loop(), Arc, AtomicBool, Drop, FnOnce (+4 more)

### Community 47 - "heading"
Cohesion: 0.29
Nodes (16): RichText, cheers_section(), login_code_card(), opening_the_login_page_also_copies_the_code(), parallel_section(), queue_limit_section(), Option, Self (+8 more)

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (15): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+7 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.20
Nodes (20): Galley, header(), lyrics_view(), Context, Option, RenderState, Self, Shared (+12 more)

### Community 54 - "QrPanel"
Cohesion: 0.19
Nodes (14): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+6 more)

### Community 55 - "install_card"
Cohesion: 0.20
Nodes (20): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+12 more)

### Community 56 - "text"
Cohesion: 0.14
Nodes (28): Button, Ui, candidate_row(), Ui, Requests, empty_queue(), queue_row(), Color32 (+20 more)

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

### Community 61 - "String"
Cohesion: 0.32
Nodes (18): From, String, dep_warning(), FailedView, HistoryView, install(), InstallView, NameDialog (+10 more)

### Community 62 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 63 - ".drop"
Cohesion: 0.19
Nodes (5): Control, Self, Song, Shared, shift()

### Community 64 - "App.tsx"
Cohesion: 0.09
Nodes (27): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+19 more)

### Community 65 - "App"
Cohesion: 0.11
Nodes (16): Cell, deserialize, Function, Rc, RefCell, App, Refresh, Remote (+8 more)

### Community 66 - "text.rs"
Cohesion: 0.18
Nodes (18): fmt_time(), key_text(), link_kind(), LinkKind, looks_like_url(), mode_hint(), mode_label(), mode_text() (+10 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.17
Nodes (18): mpsc, Action, AddDialog, Msg, Arc, Context, Future, HashSet (+10 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), every(), get(), is_visible(), load(), new_client_id() (+10 more)

### Community 71 - "api.rs"
Cohesion: 0.18
Nodes (17): Install, Deps, FailedItem, HistoryEntry, Install, Me, NowPlaying, Playlist (+9 more)

### Community 72 - "Reactions"
Cohesion: 0.17
Nodes (10): clean_name(), cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec (+2 more)

### Community 73 - "Model"
Cohesion: 0.18
Nodes (11): Model, PlaylistInfo, Default, HashSet, Into, Option, SearchResult, Self (+3 more)

### Community 74 - "lyrics_sync.rs"
Cohesion: 0.20
Nodes (14): arc, best_shift(), estimate_offset_ms(), finds_a_late_or_early_vocal(), frame_db(), lyrics(), Error, Iterator (+6 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (10): env(), main(), modified(), npm(), Command, Option, Path, run() (+2 more)

### Community 76 - "LyricLine"
Cohesion: 0.16
Nodes (26): BytesStart, found(), line(), Client, Option, Value, Vec, search() (+18 more)

### Community 77 - "History"
Cohesion: 0.19
Nodes (8): History, HistoryEntry, Option, PathBuf, SearchResult, Self, Song, Vec

### Community 78 - "Lyrics"
Cohesion: 0.24
Nodes (6): Lyrics, Playlist, Option, Self, Vec, SearchResult

### Community 79 - "install_runtime"
Cohesion: 0.42
Nodes (10): ensure_sherpa_ready(), install_model(), install_runtime(), place_model(), Arc, CancellationToken, Path, Shared (+2 more)

### Community 82 - "matching.rs"
Cohesion: 0.27
Nodes (12): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Option (+4 more)

### Community 83 - "search"
Cohesion: 0.39
Nodes (7): escape(), parse(), results_are_read(), Client, Vec, search(), tag()

### Community 84 - "super"
Cohesion: 0.11
Nodes (29): Fn, T, Vec, shortlist(), Client, Vec, search(), Client (+21 more)

### Community 86 - "parse_lrc"
Cohesion: 0.39
Nodes (6): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec

### Community 87 - "genie.rs"
Cohesion: 0.29
Nodes (12): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Client, Option (+4 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.31
Nodes (12): call(), found(), Client, Instant, Option, PathBuf, Value, Vec (+4 more)

### Community 89 - "Item"
Cohesion: 0.48
Nodes (6): Item, request(), Client, Option, Vec, search()

### Community 94 - ".new"
Cohesion: 0.25
Nodes (7): detect_local_ip(), Arc, Default, Option, Self, UnboundedSender, TunnelState

### Community 95 - "tests.rs"
Cohesion: 0.29
Nodes (8): a_full_quota_disables_results(), added_songs_can_be_added_again(), download_status_shows_progress_and_time(), missing_tools_are_reported(), model(), only_the_owner_gets_the_remote(), render(), Value

## Knowledge Gaps
- **62 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+57 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `queue.rs`, `server.rs`, `installer/mod.rs`, `media.rs`, `LyricsDialog`, `download.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `EngineState`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `src/model.rs`, `Query`, `pipeline.rs`, `EngineHandle`, `heading`, `demucs.rs`, `stage.rs`, `QrPanel`, `install_card`, `text`, `spawn_reader`, `window.rs`, `.drop`, `App`, `text.rs`, `AddDialog`, `browser.rs`, `api.rs`, `Reactions`, `Model`, `build.rs`, `LyricLine`, `History`, `Lyrics`, `install_runtime`, `matching.rs`, `search`, `super`, `parse_lrc`, `genie.rs`, `musixmatch.rs`, `Item`, `.reload_song_lyrics`, `.new`?**
  _High betweenness centrality (0.616) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `EngineHandle`, `output.rs`, `String`, `consumer.rs`?**
  _High betweenness centrality (0.049) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `output.rs`, `video.rs`, `config.rs`, `queue.rs`, `youtube.rs`, `installer/mod.rs`, `.open_video_streams`, `Reactions`, `History`, `EngineHandle`, `Limiter`, `String`, `.new`?**
  _High betweenness centrality (0.040) - this node is a cross-community bridge._
- **Are the 37 inferred relationships involving `text()` (e.g. with `.contents()` and `.key_selector()`) actually correct?**
  _`text()` has 37 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _62 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13768115942028986 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.07130124777183601 - nodes in this community are weakly interconnected._