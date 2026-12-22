# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 49 files · ~41,449 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1122 nodes · 3047 edges · 54 communities (38 shown, 16 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 244 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `b9be28ff`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- View
- sine
- src/lyrics.rs
- server.rs
- Rustoke 🎤
- super
- push-tag.sh
- install_model
- align
- rustoke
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
- String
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
- youtube/mod.rs
- AddDialog
- paths.rs
- Song
- widgets.rs
- LyricsDialog
- installer/mod.rs
- RustokeApp
- dto.rs
- decode.rs
- EngineHandle
- demucs.rs
- theme.rs
- Producer
- failure_detail
- install_card
- heading
- install
- spawn_reader

## God Nodes (most connected - your core abstractions)
1. `text()` - 42 edges
2. `Shared` - 39 edges
3. `EngineHandle` - 35 edges
4. `SnapshotShared` - 29 edges
5. `Song` - 28 edges
6. `EngineState` - 25 edges
7. `AddDialog` - 25 edges
8. `InstallError` - 25 edges
9. `SearchResult` - 24 edges
10. `LyricsDialog` - 20 edges

## Surprising Connections (you probably didn't know these)
- `producer_consumer_pipeline_plays_and_finishes()` --calls--> `sine()`  [INFERRED]
  src/audio/consumer.rs → src/audio/mod.rs
- `realtime_stretcher_starts_and_finishes()` --calls--> `sine()`  [INFERRED]
  src/audio/engine.rs → src/audio/mod.rs
- `show()` --calls--> `centered_block()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `centered_row()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `heading()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs

## Import Cycles
- 2-file cycle: `src/gui/mod.rs -> src/gui/qr_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/settings_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (54 total, 16 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.11
Nodes (32): Device, exit, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio() (+24 more)

### Community 1 - "Shared"
Cohesion: 0.08
Nodes (22): AsyncMutex, Handle, Notify, Cmd, detect_local_ip(), Arc, CancellationToken, Client (+14 more)

### Community 2 - "View"
Cohesion: 0.24
Nodes (20): Rect, Slider, View, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce (+12 more)

### Community 3 - "sine"
Cohesion: 0.67
Nodes (3): StereoFrame, Vec, sine()

### Community 4 - "src/lyrics.rs"
Cohesion: 0.16
Nodes (26): deserialize, best_from_items(), candidates_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title() (+18 more)

### Community 5 - "server.rs"
Cohesion: 0.17
Nodes (30): ApiError, Html, Query, api_install_cancel(), api_install_retry(), api_queue(), api_remove(), api_search() (+22 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.11
Nodes (18): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+10 more)

### Community 7 - "super"
Cohesion: 0.08
Nodes (38): serialize, check_dependencies(), CmdError, Deps, move_file(), CancellationToken, Duration, Option (+30 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "install_model"
Cohesion: 0.25
Nodes (16): SherpaModel, sherpa_model_ready(), sherpa_ready_for(), spleeter_accompaniment_path(), spleeter_model_dir(), spleeter_vocals_path(), ensure_sherpa_ready(), install_model() (+8 more)

### Community 17 - "streams.rs"
Cohesion: 0.11
Nodes (27): mpsc, director_loop(), Arc, FnOnce, Option, Result, Self, Send (+19 more)

### Community 22 - "consumer.rs"
Cohesion: 0.18
Nodes (13): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+5 more)

### Community 25 - "String"
Cohesion: 0.06
Nodes (76): FnMut, get, HeaderMap, I, RequestBuilder, router, Config, defaults_are_sane() (+68 more)

### Community 26 - "text"
Cohesion: 0.17
Nodes (24): Button, FontId, login_code_card(), Option, Self, Ui, SettingsPanel, youtube_section() (+16 more)

### Community 27 - "process.rs"
Cohesion: 0.15
Nodes (29): Command, Display, E, Range, InstallError, Self, clean_line(), Download (+21 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.13
Nodes (11): AtomicU32, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex (+3 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (58): AtomicUsize, AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock() (+50 more)

### Community 34 - "video.rs"
Cohesion: 0.11
Nodes (22): Child, FrameWaker, ActiveDecoder, Decoder, PlayerCtl, Arc, AtomicBool, ColorImage (+14 more)

### Community 35 - "EngineState"
Cohesion: 0.14
Nodes (16): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), realtime_stretcher_starts_and_finishes() (+8 more)

### Community 36 - "youtube/mod.rs"
Cohesion: 0.10
Nodes (36): InnertubeError, SearchResult, karaoke_query(), Arc, CancellationToken, Innertube, Instant, Option (+28 more)

### Community 37 - "AddDialog"
Cohesion: 0.16
Nodes (14): AddDialog, Msg, Arc, Context, Future, Into, Option, Receiver (+6 more)

### Community 38 - "paths.rs"
Cohesion: 0.22
Nodes (24): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), file_ready(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python() (+16 more)

### Community 39 - "Song"
Cohesion: 0.05
Nodes (54): AsRef, SemaphorePermit, LyricLine, Lyrics, PlayMode, Arc, Instant, Option (+46 more)

### Community 40 - "widgets.rs"
Cohesion: 0.14
Nodes (30): RichText, Ui, candidate_row(), Ui, artist_or_default(), centered_block(), centered_label(), centered_row() (+22 more)

### Community 41 - "LyricsDialog"
Cohesion: 0.18
Nodes (17): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+9 more)

### Community 42 - "installer/mod.rs"
Cohesion: 0.20
Nodes (20): cancel(), finish_failed(), finish_success(), install_missing(), install_tool(), InstallDto, InstallState, InstallStatus (+12 more)

### Community 43 - "RustokeApp"
Cohesion: 0.18
Nodes (13): App, repaint_delay(), Arc, Context, Duration, Frame, Option, Self (+5 more)

### Community 44 - "dto.rs"
Cohesion: 0.11
Nodes (23): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+15 more)

### Community 45 - "decode.rs"
Cohesion: 0.20
Nodes (16): S, decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence() (+8 more)

### Community 46 - "EngineHandle"
Cohesion: 0.22
Nodes (4): EngineHandle, FnOnce, Path, Result

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (16): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+8 more)

### Community 50 - "theme.rs"
Cohesion: 0.13
Nodes (21): arc, egui, FontDefinitions, FontFamily, HashSet, Action, header(), lyrics_view() (+13 more)

### Community 53 - "Producer"
Cohesion: 0.28
Nodes (8): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex

### Community 54 - "failure_detail"
Cohesion: 0.25
Nodes (7): ExitStatus, IntoIterator, Item, failure_detail(), Drop, PathBuf, TempDir

### Community 55 - "install_card"
Cohesion: 0.22
Nodes (18): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+10 more)

### Community 56 - "heading"
Cohesion: 0.28
Nodes (14): Requests, empty_queue(), queue_row(), Color32, Option, Ui, show(), song_details() (+6 more)

### Community 57 - "install"
Cohesion: 0.52
Nodes (6): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Result, Shared

### Community 58 - "spawn_reader"
Cohesion: 0.33
Nodes (6): AsyncRead, Option, Send, UnboundedSender, spawn_reader(), Unpin

## Knowledge Gaps
- **16 isolated node(s):** `rustoke`, `Link`, `Link<'a>`, `ฟีเจอร์`, `Ubuntu / Debian` (+11 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `View`, `src/lyrics.rs`, `server.rs`, `super`, `install_model`, `streams.rs`, `text`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `youtube/mod.rs`, `AddDialog`, `paths.rs`, `Song`, `widgets.rs`, `LyricsDialog`, `installer/mod.rs`, `dto.rs`, `decode.rs`, `EngineHandle`, `demucs.rs`, `theme.rs`, `failure_detail`, `heading`, `spawn_reader`?**
  _High betweenness centrality (0.604) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `video.rs`, `youtube/mod.rs`, `server.rs`, `Song`, `super`, `installer/mod.rs`, `EngineHandle`, `String`?**
  _High betweenness centrality (0.059) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `EngineHandle`, `Producer`, `consumer.rs`, `String`?**
  _High betweenness centrality (0.059) - this node is a cross-community bridge._
- **Are the 27 inferred relationships involving `text()` (e.g. with `.contents()` and `.mode_selector()`) actually correct?**
  _`text()` has 27 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `Link`, `Link<'a>` to the rest of the system?**
  _16 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10634920634920635 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.08250355618776671 - nodes in this community are weakly interconnected._