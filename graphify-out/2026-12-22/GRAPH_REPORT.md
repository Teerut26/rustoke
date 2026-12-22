# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 55 files · ~45,144 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1165 nodes · 3184 edges · 60 communities (42 shown, 18 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 263 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2424f21c`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- View
- config.rs
- src/lyrics.rs
- server.rs
- Rustoke 🎤
- installer/mod.rs
- push-tag.sh
- super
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
- AddDialog
- install
- paths.rs
- Song
- widgets.rs
- LyricsDialog
- Producer
- RustokeApp
- install_runtime
- decode.rs
- EngineHandle
- youtube_section
- demucs.rs
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- failure_detail
- install_card
- heading
- install
- spawn_reader
- stage_window.rs

## God Nodes (most connected - your core abstractions)
1. `text()` - 44 edges
2. `Shared` - 40 edges
3. `EngineHandle` - 35 edges
4. `Song` - 30 edges
5. `SnapshotShared` - 29 edges
6. `InstallError` - 28 edges
7. `EngineState` - 25 edges
8. `AddDialog` - 25 edges
9. `SearchResult` - 24 edges
10. `heading()` - 21 edges

## Surprising Connections (you probably didn't know these)
- `realtime_stretcher_starts_and_finishes()` --calls--> `sine()`  [INFERRED]
  src/audio/engine.rs → src/audio/mod.rs
- `show()` --calls--> `centered_block()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `centered_row()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `heading()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `text()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs

## Import Cycles
- 2-file cycle: `src/gui/mod.rs -> src/gui/qr_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/settings_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (60 total, 18 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.14
Nodes (21): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+13 more)

### Community 1 - "Shared"
Cohesion: 0.09
Nodes (20): AsyncMutex, Handle, Notify, Cmd, detect_local_ip(), Arc, CancellationToken, Client (+12 more)

### Community 2 - "View"
Cohesion: 0.26
Nodes (19): Rect, View, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option (+11 more)

### Community 3 - "config.rs"
Cohesion: 0.08
Nodes (43): exit, I, Config, defaults_are_sane(), env_value(), help_text(), load_demucs_model_from(), load_saved_demucs_model() (+35 more)

### Community 4 - "src/lyrics.rs"
Cohesion: 0.16
Nodes (27): deserialize, best_from_items(), candidates_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title() (+19 more)

### Community 5 - "server.rs"
Cohesion: 0.17
Nodes (30): ApiError, Html, Query, api_install_cancel(), api_install_retry(), api_queue(), api_remove(), api_search() (+22 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.10
Nodes (19): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+11 more)

### Community 7 - "installer/mod.rs"
Cohesion: 0.07
Nodes (45): serialize, Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option (+37 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "super"
Cohesion: 0.08
Nodes (38): check_dependencies(), CmdError, move_file(), CancellationToken, Duration, Option, Path, PathBuf (+30 more)

### Community 12 - "theme.rs"
Cohesion: 0.21
Nodes (12): arc, FontDefinitions, FontFamily, FontId, alpha(), bold(), bold_family(), configure_fonts() (+4 more)

### Community 17 - "streams.rs"
Cohesion: 0.11
Nodes (26): director_loop(), Arc, FnOnce, Option, Result, Self, Send, Shared (+18 more)

### Community 22 - "consumer.rs"
Cohesion: 0.14
Nodes (16): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+8 more)

### Community 25 - "String"
Cohesion: 0.06
Nodes (73): FnMut, get, HeaderMap, InnertubeError, RequestBuilder, router, From, String (+65 more)

### Community 26 - "text"
Cohesion: 0.21
Nodes (20): Button, Ui, candidate_row(), Ui, song_details(), artist_or_default(), badge(), choice_btn() (+12 more)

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
Nodes (23): Child, FrameWaker, ActiveDecoder, Decoder, PlayerCtl, Arc, AtomicBool, ColorImage (+15 more)

### Community 35 - "EngineState"
Cohesion: 0.16
Nodes (15): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), realtime_stretcher_starts_and_finishes() (+7 more)

### Community 36 - "AddDialog"
Cohesion: 0.09
Nodes (31): HashSet, mpsc, Action, AddDialog, Msg, Arc, Context, Future (+23 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (9): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Result (+1 more)

### Community 38 - "paths.rs"
Cohesion: 0.18
Nodes (29): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), file_ready(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python() (+21 more)

### Community 39 - "Song"
Cohesion: 0.05
Nodes (53): AsRef, SemaphorePermit, Lyrics, PlayMode, Arc, Instant, Option, PathBuf (+45 more)

### Community 40 - "widgets.rs"
Cohesion: 0.17
Nodes (27): RichText, Slider, centered_block(), centered_label(), centered_row(), level_slider(), modal(), result_row() (+19 more)

### Community 41 - "LyricsDialog"
Cohesion: 0.18
Nodes (17): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+9 more)

### Community 42 - "Producer"
Cohesion: 0.28
Nodes (8): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex

### Community 43 - "RustokeApp"
Cohesion: 0.17
Nodes (14): App, egui, repaint_delay(), Arc, Context, Duration, Frame, Option (+6 more)

### Community 44 - "install_runtime"
Cohesion: 0.33
Nodes (13): SherpaModel, sherpa_model_ready(), ensure_sherpa_ready(), install_model(), install_runtime(), place_model(), Arc, CancellationToken (+5 more)

### Community 45 - "decode.rs"
Cohesion: 0.20
Nodes (16): S, decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence() (+8 more)

### Community 46 - "EngineHandle"
Cohesion: 0.21
Nodes (4): EngineHandle, FnOnce, Path, Result

### Community 47 - "youtube_section"
Cohesion: 0.35
Nodes (7): login_code_card(), Option, Self, Ui, SettingsPanel, youtube_section(), warning()

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (16): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+8 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.32
Nodes (12): header(), lyrics_view(), Context, Option, Shared, TextureHandle, Ui, show() (+4 more)

### Community 54 - "failure_detail"
Cohesion: 0.25
Nodes (7): ExitStatus, IntoIterator, Item, failure_detail(), Drop, PathBuf, TempDir

### Community 55 - "install_card"
Cohesion: 0.22
Nodes (18): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+10 more)

### Community 56 - "heading"
Cohesion: 0.32
Nodes (11): Requests, empty_queue(), queue_row(), Color32, Option, Ui, show(), status_label() (+3 more)

### Community 57 - "install"
Cohesion: 0.52
Nodes (6): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Result, Shared

### Community 58 - "spawn_reader"
Cohesion: 0.33
Nodes (6): AsyncRead, Option, Send, UnboundedSender, spawn_reader(), Unpin

### Community 59 - "stage_window.rs"
Cohesion: 0.53
Nodes (5): handle_fullscreen(), idle(), Context, Ui, show()

## Knowledge Gaps
- **22 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+17 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `View`, `config.rs`, `src/lyrics.rs`, `server.rs`, `installer/mod.rs`, `super`, `streams.rs`, `text`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `AddDialog`, `install`, `paths.rs`, `Song`, `widgets.rs`, `LyricsDialog`, `install_runtime`, `decode.rs`, `EngineHandle`, `youtube_section`, `demucs.rs`, `stage.rs`, `failure_detail`, `heading`, `spawn_reader`?**
  _High betweenness centrality (0.590) - this node is a cross-community bridge._
- **Why does `InstallError` connect `process.rs` to `install`, `installer/mod.rs`, `install_runtime`, `demucs.rs`, `failure_detail`, `install`, `String`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `output.rs`, `video.rs`, `config.rs`, `AddDialog`, `server.rs`, `installer/mod.rs`, `Song`, `EngineHandle`, `String`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **Are the 29 inferred relationships involving `text()` (e.g. with `.contents()` and `.mode_selector()`) actually correct?**
  _`text()` has 29 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _22 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13666666666666666 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.08888888888888889 - nodes in this community are weakly interconnected._