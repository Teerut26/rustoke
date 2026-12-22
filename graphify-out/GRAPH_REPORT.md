# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 49 files · ~41,684 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1131 nodes · 3083 edges · 55 communities (39 shown, 16 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 245 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f686d438`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- View
- config.rs
- src/lyrics.rs
- oauth.rs
- Rustoke 🎤
- media.rs
- push-tag.sh
- install_runtime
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
- server.rs
- video.rs
- EngineState
- SearchResult
- AddDialog
- paths.rs
- Song
- widgets.rs
- LyricsDialog
- installer/mod.rs
- RustokeApp
- QrPanel
- decode.rs
- EngineHandle
- youtube_section
- demucs.rs
- stage.rs
- failure_detail
- install_card
- heading
- super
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
- `live_request_device_code()` --calls--> `request_device_code()`  [INFERRED]
  src/youtube_auth/mod.rs → src/youtube_auth/oauth.rs
- `realtime_stretcher_starts_and_finishes()` --calls--> `sine()`  [INFERRED]
  src/audio/engine.rs → src/audio/mod.rs
- `show()` --calls--> `centered_block()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `centered_row()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `heading()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs

## Import Cycles
- 2-file cycle: `src/gui/mod.rs -> src/gui/settings_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/qr_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (55 total, 16 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.14
Nodes (21): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+13 more)

### Community 1 - "Shared"
Cohesion: 0.09
Nodes (19): AsyncMutex, Handle, Notify, detect_local_ip(), Arc, CancellationToken, Client, Default (+11 more)

### Community 2 - "View"
Cohesion: 0.25
Nodes (19): Rect, Slider, View, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce (+11 more)

### Community 3 - "config.rs"
Cohesion: 0.08
Nodes (44): exit, I, Config, defaults_are_sane(), env_value(), help_text(), load_demucs_model_from(), load_saved_demucs_model() (+36 more)

### Community 4 - "src/lyrics.rs"
Cohesion: 0.16
Nodes (27): deserialize, best_from_items(), candidates_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title() (+19 more)

### Community 5 - "oauth.rs"
Cohesion: 0.26
Nodes (16): OAuth2ClientID, device_poll_and_refresh_against_mock(), describe_oauth_error(), DeviceCode, poll_device_token(), refresh_access_token(), RefreshFailure, request_device_code() (+8 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.11
Nodes (18): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+10 more)

### Community 7 - "media.rs"
Cohesion: 0.10
Nodes (33): serialize, check_dependencies(), CmdError, Deps, move_file(), CancellationToken, Duration, Option (+25 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "install_runtime"
Cohesion: 0.42
Nodes (11): ensure_sherpa_ready(), install_model(), install_runtime(), place_model(), Arc, CancellationToken, Path, Result (+3 more)

### Community 12 - "theme.rs"
Cohesion: 0.24
Nodes (10): arc, FontDefinitions, FontFamily, alpha(), bold_family(), configure_fonts(), latin_font_precedes_icon_font(), Color32 (+2 more)

### Community 17 - "streams.rs"
Cohesion: 0.11
Nodes (27): director_loop(), Arc, FnOnce, Option, Result, Self, Send, Shared (+19 more)

### Community 22 - "consumer.rs"
Cohesion: 0.14
Nodes (16): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+8 more)

### Community 25 - "String"
Cohesion: 0.06
Nodes (75): FnMut, get, HeaderMap, InnertubeError, RequestBuilder, router, From, String (+67 more)

### Community 26 - "text"
Cohesion: 0.19
Nodes (18): Button, FontId, Ui, candidate_row(), Ui, bold(), artist_or_default(), badge() (+10 more)

### Community 27 - "process.rs"
Cohesion: 0.15
Nodes (29): Command, Display, E, Range, InstallError, Self, clean_line(), Download (+21 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.13
Nodes (11): AtomicU32, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex (+3 more)

### Community 33 - "server.rs"
Cohesion: 0.05
Nodes (72): ApiError, AtomicUsize, AxumState, Html, IntoResponse, OAuth2Tokens, post, Query (+64 more)

### Community 34 - "video.rs"
Cohesion: 0.11
Nodes (23): Child, FrameWaker, ActiveDecoder, Decoder, PlayerCtl, Arc, AtomicBool, ColorImage (+15 more)

### Community 35 - "EngineState"
Cohesion: 0.13
Nodes (21): ChunkSender, EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), Producer (+13 more)

### Community 36 - "SearchResult"
Cohesion: 0.23
Nodes (14): SearchResult, karaoke_query(), Arc, CancellationToken, Innertube, Instant, Option, Path (+6 more)

### Community 37 - "AddDialog"
Cohesion: 0.13
Nodes (17): HashSet, mpsc, Action, AddDialog, Msg, Arc, Context, Future (+9 more)

### Community 38 - "paths.rs"
Cohesion: 0.19
Nodes (28): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), file_ready(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python() (+20 more)

### Community 39 - "Song"
Cohesion: 0.05
Nodes (53): AsRef, SemaphorePermit, Lyrics, PlayMode, Arc, Instant, Option, PathBuf (+45 more)

### Community 40 - "widgets.rs"
Cohesion: 0.18
Nodes (27): RichText, centered_block(), centered_label(), centered_row(), fixed_label(), modal(), result_row(), results_list() (+19 more)

### Community 41 - "LyricsDialog"
Cohesion: 0.18
Nodes (17): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+9 more)

### Community 42 - "installer/mod.rs"
Cohesion: 0.20
Nodes (20): cancel(), finish_failed(), finish_success(), install_missing(), install_tool(), InstallDto, InstallState, InstallStatus (+12 more)

### Community 43 - "RustokeApp"
Cohesion: 0.17
Nodes (14): App, repaint_delay(), Arc, Context, Duration, Frame, Option, Self (+6 more)

### Community 44 - "QrPanel"
Cohesion: 0.12
Nodes (23): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+15 more)

### Community 45 - "decode.rs"
Cohesion: 0.20
Nodes (16): S, decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence() (+8 more)

### Community 46 - "EngineHandle"
Cohesion: 0.17
Nodes (6): controls_are_not_blocked_by_the_waiting_producer(), EngineHandle, Arc, FnOnce, Path, Result

### Community 47 - "youtube_section"
Cohesion: 0.35
Nodes (7): login_code_card(), Option, Self, Ui, SettingsPanel, youtube_section(), warning()

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (16): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+8 more)

### Community 50 - "stage.rs"
Cohesion: 0.32
Nodes (10): header(), lyrics_view(), Context, Option, Shared, TextureHandle, Ui, show() (+2 more)

### Community 54 - "failure_detail"
Cohesion: 0.25
Nodes (7): ExitStatus, IntoIterator, Item, failure_detail(), Drop, PathBuf, TempDir

### Community 55 - "install_card"
Cohesion: 0.22
Nodes (18): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+10 more)

### Community 56 - "heading"
Cohesion: 0.25
Nodes (15): egui, Requests, empty_queue(), queue_row(), Color32, Option, Ui, show() (+7 more)

### Community 57 - "super"
Cohesion: 0.18
Nodes (11): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Result, Shared, find_file(), Option (+3 more)

### Community 58 - "spawn_reader"
Cohesion: 0.33
Nodes (6): AsyncRead, Option, Send, UnboundedSender, spawn_reader(), Unpin

## Knowledge Gaps
- **16 isolated node(s):** `rustoke`, `Link`, `Link<'a>`, `ฟีเจอร์`, `Ubuntu / Debian` (+11 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `View`, `config.rs`, `src/lyrics.rs`, `oauth.rs`, `media.rs`, `install_runtime`, `streams.rs`, `text`, `process.rs`, `SnapshotShared`, `server.rs`, `video.rs`, `SearchResult`, `AddDialog`, `paths.rs`, `Song`, `widgets.rs`, `LyricsDialog`, `installer/mod.rs`, `RustokeApp`, `QrPanel`, `decode.rs`, `EngineHandle`, `youtube_section`, `demucs.rs`, `stage.rs`, `failure_detail`, `heading`, `spawn_reader`?**
  _High betweenness centrality (0.587) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `EngineState`, `EngineHandle`, `consumer.rs`, `String`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `EngineHandle` to `output.rs`, `Shared`, `video.rs`, `EngineState`, `streams.rs`, `consumer.rs`, `SnapshotShared`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **Are the 27 inferred relationships involving `text()` (e.g. with `.contents()` and `.mode_selector()`) actually correct?**
  _`text()` has 27 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `Link`, `Link<'a>` to the rest of the system?**
  _16 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13666666666666666 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.09269162210338681 - nodes in this community are weakly interconnected._