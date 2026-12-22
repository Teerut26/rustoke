# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 102 files · ~65,771 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1806 nodes · 4691 edges · 93 communities (72 shown, 21 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 376 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9a94066a`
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
- super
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
- .open_video_streams
- widgets.rs
- youtube/mod.rs
- Song
- RustokeApp
- Found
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
- String
- window.rs
- .drop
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
- LyricLine
- History
- lyrics_sync.rs
- Lyrics
- rustoke-remote
- Query
- Producer
- json
- src/model.rs
- search
- genie.rs
- musixmatch.rs
- search
- search
- search
- .reload_song_lyrics

## God Nodes (most connected - your core abstractions)
1. `Shared` - 53 edges
2. `text()` - 52 edges
3. `EngineHandle` - 35 edges
4. `SnapshotShared` - 29 edges
5. `AddDialog` - 29 edges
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
- `device_poll_and_refresh_against_mock()` --calls--> `post()`  [INFERRED]
  src/youtube_auth/mod.rs → web/wasm/src/browser.rs
- `env()` --references--> `String`  [EXTRACTED]
  build.rs → src/installer/mod.rs
- `RustokeApp` --implements--> `App`  [EXTRACTED]
  src/gui/mod.rs → web/wasm/src/remote.rs

## Import Cycles
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (93 total, 21 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.14
Nodes (20): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+12 more)

### Community 1 - "Shared"
Cohesion: 0.07
Nodes (13): AsyncMutex, Handle, Notify, Arc, AtomicUsize, Client, Mutex, OnceLock (+5 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.24
Nodes (20): Slider, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R (+12 more)

### Community 3 - "config.rs"
Cohesion: 0.10
Nodes (40): I, clamp_parallel_separations(), defaults_are_sane(), env_value(), help_text(), load_demucs_model_from(), load_parallel_separations_from(), load_queue_limit_from() (+32 more)

### Community 4 - "queue.rs"
Cohesion: 0.06
Nodes (56): AsRef, P, PlayMode, acquire(), check_cancelled(), fetch_lyrics(), fmt_dur(), fmt_size() (+48 more)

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
Cohesion: 0.16
Nodes (19): Action, Busy, candidate_row(), LyricsDialog, LyricsTarget, Msg, Arc, Context (+11 more)

### Community 22 - "super"
Cohesion: 0.11
Nodes (19): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+11 more)

### Community 25 - "download.rs"
Cohesion: 0.09
Nodes (48): get, HeaderMap, router, Config, Default, backoff(), check_cancelled(), convert_to_wav() (+40 more)

### Community 26 - "row"
Cohesion: 0.42
Nodes (6): HistoryPanel, row(), HistoryEntry, Option, Ui, View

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
Nodes (51): Child, FrameWaker, Read, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks() (+43 more)

### Community 35 - "EngineState"
Cohesion: 0.13
Nodes (17): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), realtime_stretcher_starts_and_finishes() (+9 more)

### Community 36 - ".youtube_download_audio"
Cohesion: 0.21
Nodes (15): karaoke_query(), live_refused_sessions_are_replaced(), Arc, CancellationToken, Innertube, Instant, Option, Path (+7 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.13
Nodes (40): SherpaModel, app_data_dir(), env_dir(), exe(), file_ready(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python() (+32 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.11
Nodes (30): exit, mpsc, SongVideo, bind_port(), main(), print_headless_info(), Arc, Shared (+22 more)

### Community 40 - "widgets.rs"
Cohesion: 0.12
Nodes (39): Button, Option, Ui, alpha(), Color32, badge(), centered_block(), centered_label() (+31 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (29): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+21 more)

### Community 42 - "Song"
Cohesion: 0.18
Nodes (5): Arc, Instant, PathBuf, Song, SongStatus

### Community 43 - "RustokeApp"
Cohesion: 0.17
Nodes (15): CreationContext, repaint_delay(), Arc, Context, Duration, Frame, Option, Self (+7 more)

### Community 44 - "Found"
Cohesion: 0.16
Nodes (20): best(), candidate(), credit_lines_are_dropped(), drop_credits(), fetch_lyrics(), Found, gather(), live_every_provider() (+12 more)

### Community 45 - "decode.rs"
Cohesion: 0.21
Nodes (15): decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence(), Error (+7 more)

### Community 46 - "EngineHandle"
Cohesion: 0.24
Nodes (3): EngineHandle, FnOnce, Path

### Community 47 - "text"
Cohesion: 0.33
Nodes (16): RichText, cheers_section(), login_code_card(), parallel_section(), queue_limit_section(), Option, Self, Ui (+8 more)

### Community 48 - "demucs.rs"
Cohesion: 0.24
Nodes (16): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+8 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.19
Nodes (21): Galley, header(), lyrics_view(), Context, Option, RenderState, Self, Shared (+13 more)

### Community 54 - "QrPanel"
Cohesion: 0.10
Nodes (31): serialize, Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option (+23 more)

### Community 55 - "install_card"
Cohesion: 0.21
Nodes (19): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+11 more)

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

### Community 61 - "String"
Cohesion: 0.26
Nodes (22): From, String, key_text(), or_youtube(), owner_text(), dep_warning(), FailedView, HistoryView (+14 more)

### Community 62 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 63 - ".drop"
Cohesion: 0.19
Nodes (5): Control, Self, Song, Shared, shift()

### Community 64 - "App.tsx"
Cohesion: 0.09
Nodes (27): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+19 more)

### Community 65 - ".update"
Cohesion: 0.11
Nodes (14): Cell, Function, Rc, RefCell, App, Refresh, Remote, FnOnce (+6 more)

### Community 66 - "text.rs"
Cohesion: 0.19
Nodes (15): added_message(), fmt_time(), link_kind(), LinkKind, looks_like_url(), mode_hint(), mode_label(), mode_text() (+7 more)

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

### Community 74 - "state/mod.rs"
Cohesion: 0.18
Nodes (10): detect_local_ip(), CancellationToken, Default, Deps, HashMap, HistoryEntry, Innertube, Option (+2 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (10): env(), main(), modified(), npm(), Command, Option, Path, run() (+2 more)

### Community 76 - "LyricLine"
Cohesion: 0.23
Nodes (19): BytesStart, attribute(), line_from_pieces(), Paragraph, parse_pieces(), parse_richsync(), parse_ttml(), Piece (+11 more)

### Community 77 - "History"
Cohesion: 0.22
Nodes (7): History, HistoryEntry, Option, PathBuf, SearchResult, Self, Vec

### Community 78 - "lyrics_sync.rs"
Cohesion: 0.20
Nodes (14): arc, Iterator, best_shift(), estimate_offset_ms(), finds_a_late_or_early_vocal(), frame_db(), lyrics(), Error (+6 more)

### Community 82 - "Query"
Cohesion: 0.19
Nodes (17): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+9 more)

### Community 83 - "Producer"
Cohesion: 0.27
Nodes (9): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex (+1 more)

### Community 84 - "json"
Cohesion: 0.18
Nodes (17): Client, Vec, search(), Client, Vec, search(), json(), names() (+9 more)

### Community 85 - "src/model.rs"
Cohesion: 0.15
Nodes (12): countdown_before_intro_and_breaks_only(), hand_timing_moves_the_line_and_those_after_it(), line_wipe_follows_length_and_the_next_line(), LyricWord, Playlist, Into, Self, Vec (+4 more)

### Community 86 - "search"
Cohesion: 0.22
Nodes (11): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, get(), Client (+3 more)

### Community 87 - "genie.rs"
Cohesion: 0.29
Nodes (12): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Client, Option (+4 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.31
Nodes (12): call(), found(), Client, Instant, Option, PathBuf, Value, Vec (+4 more)

### Community 89 - "search"
Cohesion: 0.39
Nodes (7): deserialize, Item, request(), Client, Option, Vec, search()

### Community 90 - "search"
Cohesion: 0.39
Nodes (7): escape(), parse(), results_are_read(), Client, Vec, search(), tag()

### Community 91 - "search"
Cohesion: 0.39
Nodes (7): found(), line(), Client, Option, Value, Vec, search()

## Knowledge Gaps
- **62 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+57 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `queue.rs`, `server.rs`, `installer/mod.rs`, `media.rs`, `LyricsDialog`, `super`, `download.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `EngineState`, `.youtube_download_audio`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `Song`, `Found`, `decode.rs`, `EngineHandle`, `text`, `demucs.rs`, `stage.rs`, `QrPanel`, `queue_row`, `spawn_reader`, `window.rs`, `.drop`, `.update`, `text.rs`, `AddDialog`, `browser.rs`, `api.rs`, `Reactions`, `Model`, `state/mod.rs`, `build.rs`, `LyricLine`, `History`, `Lyrics`, `Query`, `json`, `src/model.rs`, `search`, `genie.rs`, `musixmatch.rs`, `search`, `search`, `search`, `.reload_song_lyrics`?**
  _High betweenness centrality (0.620) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `EngineHandle`, `Producer`, `super`, `String`?**
  _High betweenness centrality (0.049) - this node is a cross-community bridge._
- **Why does `text()` connect `text` to `player_bar.rs`, `widgets.rs`, `RustokeApp`, `theme.rs`, `LyricsDialog`, `stage.rs`, `QrPanel`, `install_card`, `queue_row`, `row`, `String`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
- **Are the 37 inferred relationships involving `text()` (e.g. with `.contents()` and `.key_selector()`) actually correct?**
  _`text()` has 37 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _62 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13768115942028986 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.07394957983193277 - nodes in this community are weakly interconnected._