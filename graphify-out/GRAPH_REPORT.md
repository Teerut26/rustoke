# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 60 files · ~49,239 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1240 nodes · 3404 edges · 65 communities (47 shown, 18 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 286 edges (avg confidence: 0.85)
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
- super
- AddDialog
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
- control.rs

## God Nodes (most connected - your core abstractions)
1. `text()` - 49 edges
2. `Shared` - 44 edges
3. `EngineHandle` - 35 edges
4. `Song` - 35 edges
5. `SnapshotShared` - 29 edges
6. `InstallError` - 28 edges
7. `AddDialog` - 26 edges
8. `EngineState` - 25 edges
9. `SearchResult` - 25 edges
10. `heading()` - 24 edges

## Surprising Connections (you probably didn't know these)
- `realtime_stretcher_starts_and_finishes()` --calls--> `sine()`  [INFERRED]
  src/audio/engine.rs → src/audio/mod.rs
- `synced_lyrics()` --calls--> `paint()`  [INFERRED]
  src/gui/stage.rs → src/gui/cheers.rs
- `row()` --calls--> `result_row()`  [INFERRED]
  src/gui/history_panel.rs → src/gui/widgets.rs
- `show()` --calls--> `centered_block()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `centered_row()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs

## Import Cycles
- 2-file cycle: `src/gui/history_panel.rs -> src/gui/mod.rs -> src/gui/history_panel.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/qr_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/settings_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (65 total, 18 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.14
Nodes (21): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+13 more)

### Community 1 - "Shared"
Cohesion: 0.06
Nodes (27): AsyncMutex, Handle, Notify, History, HistoryEntry, Option, PathBuf, Self (+19 more)

### Community 2 - "View"
Cohesion: 0.25
Nodes (19): Slider, View, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option (+11 more)

### Community 3 - "config.rs"
Cohesion: 0.08
Nodes (45): exit, I, Config, defaults_are_sane(), env_value(), help_text(), load_demucs_model_from(), load_saved_demucs_model() (+37 more)

### Community 4 - "src/lyrics.rs"
Cohesion: 0.15
Nodes (27): deserialize, best_from_items(), candidates_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title() (+19 more)

### Community 5 - "server.rs"
Cohesion: 0.16
Nodes (36): ApiError, Html, Query, api_control(), api_install_cancel(), api_install_retry(), api_queue(), api_react() (+28 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.10
Nodes (19): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+11 more)

### Community 7 - "installer/mod.rs"
Cohesion: 0.20
Nodes (20): cancel(), finish_failed(), finish_success(), install_missing(), install_tool(), InstallDto, InstallState, InstallStatus (+12 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "media.rs"
Cohesion: 0.08
Nodes (38): check_dependencies(), CmdError, Deps, move_file(), CancellationToken, Duration, Option, Path (+30 more)

### Community 12 - "theme.rs"
Cohesion: 0.13
Nodes (22): egui, FontDefinitions, FontFamily, FontId, paint(), Context, Rect, handle_fullscreen() (+14 more)

### Community 17 - "streams.rs"
Cohesion: 0.11
Nodes (27): mpsc, director_loop(), Arc, FnOnce, Option, Result, Self, Send (+19 more)

### Community 22 - "consumer.rs"
Cohesion: 0.16
Nodes (15): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+7 more)

### Community 25 - "String"
Cohesion: 0.06
Nodes (73): FnMut, get, HeaderMap, InnertubeError, RequestBuilder, router, From, String (+65 more)

### Community 26 - "text"
Cohesion: 0.21
Nodes (17): Button, Ui, row(), Ui, candidate_row(), Ui, artist_or_default(), choice_btn() (+9 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (36): Command, Display, E, ExitStatus, IntoIterator, Item, Range, InstallError (+28 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.13
Nodes (11): AtomicU32, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex (+3 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (58): AtomicUsize, AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock() (+50 more)

### Community 34 - "video.rs"
Cohesion: 0.11
Nodes (22): Child, FrameWaker, ActiveDecoder, Decoder, PlayerCtl, Arc, AtomicBool, ColorImage (+14 more)

### Community 35 - "super"
Cohesion: 0.14
Nodes (16): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), realtime_stretcher_starts_and_finishes() (+8 more)

### Community 36 - "AddDialog"
Cohesion: 0.09
Nodes (30): HashSet, Action, AddDialog, Msg, Arc, Context, Future, Into (+22 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (9): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Result (+1 more)

### Community 38 - "paths.rs"
Cohesion: 0.18
Nodes (30): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), file_ready(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python() (+22 more)

### Community 39 - "pipeline.rs"
Cohesion: 0.20
Nodes (22): AsRef, SemaphorePermit, acquire(), check_cancelled(), fetch_lyrics(), fmt_dur(), fmt_size(), prepare_song() (+14 more)

### Community 40 - "widgets.rs"
Cohesion: 0.18
Nodes (27): RichText, centered_block(), centered_label(), centered_row(), fixed_label(), modal(), result_row(), results_list() (+19 more)

### Community 41 - "LyricsDialog"
Cohesion: 0.18
Nodes (17): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+9 more)

### Community 42 - "Producer"
Cohesion: 0.27
Nodes (9): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex (+1 more)

### Community 43 - "RustokeApp"
Cohesion: 0.14
Nodes (15): App, HistoryPanel, Option, repaint_delay(), Arc, Context, Duration, Frame (+7 more)

### Community 44 - "install_runtime"
Cohesion: 0.35
Nodes (12): SherpaModel, ensure_sherpa_ready(), install_model(), install_runtime(), place_model(), Arc, CancellationToken, Path (+4 more)

### Community 45 - "decode.rs"
Cohesion: 0.20
Nodes (16): S, decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence() (+8 more)

### Community 46 - "EngineHandle"
Cohesion: 0.18
Nodes (5): EngineHandle, FnOnce, Path, Receiver, Result

### Community 47 - "youtube_section"
Cohesion: 0.31
Nodes (9): cheers_section(), login_code_card(), Option, Self, Ui, SettingsPanel, youtube_section(), badge() (+1 more)

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (16): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+8 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.25
Nodes (14): arc, header(), lyrics_view(), Context, Option, Shared, TextureHandle, Ui (+6 more)

### Community 54 - "dto.rs"
Cohesion: 0.18
Nodes (16): serialize, FailedItemDto, GuiQueueItem, MeDto, movable(), NowPlayingDto, progress_view(), QueueItemDto (+8 more)

### Community 55 - "install_card"
Cohesion: 0.22
Nodes (18): add_here(), install_card(), missing_dependencies(), notice_card(), notices(), option_card(), queue_summary(), Arc (+10 more)

### Community 56 - "heading"
Cohesion: 0.31
Nodes (12): Requests, empty_queue(), queue_row(), Color32, Option, Ui, show(), song_details() (+4 more)

### Community 57 - "install"
Cohesion: 0.52
Nodes (6): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Result, Shared

### Community 58 - "spawn_reader"
Cohesion: 0.33
Nodes (6): AsyncRead, Option, Send, UnboundedSender, spawn_reader(), Unpin

### Community 59 - "Song"
Cohesion: 0.15
Nodes (9): Lyrics, Arc, Instant, Option, PathBuf, Vec, Song, SongStatus (+1 more)

### Community 60 - "queue.rs"
Cohesion: 0.22
Nodes (15): failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), owner_order(), pick_candidate(), pick_prefers_owner_who_played_longest_ago(), play_next_jumps_the_round_without_changing_it(), round_robin_by_owner_fifo_within_owner() (+7 more)

### Community 61 - "QrPanel"
Cohesion: 0.22
Nodes (11): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+3 more)

### Community 62 - "Reactions"
Cohesion: 0.16
Nodes (11): clean_name(), cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Result, Self (+3 more)

### Community 63 - "PlayMode"
Cohesion: 0.18
Nodes (8): PlayMode, Result, Self, clip_or(), Arc, Result, Self, Shared

### Community 64 - "control.rs"
Cohesion: 0.25
Nodes (5): Control, Result, Self, Shared, shift()

## Knowledge Gaps
- **22 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+17 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `View`, `config.rs`, `src/lyrics.rs`, `server.rs`, `installer/mod.rs`, `media.rs`, `theme.rs`, `streams.rs`, `text`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `super`, `AddDialog`, `install`, `paths.rs`, `pipeline.rs`, `widgets.rs`, `LyricsDialog`, `install_runtime`, `decode.rs`, `EngineHandle`, `youtube_section`, `demucs.rs`, `stage.rs`, `dto.rs`, `heading`, `spawn_reader`, `Song`, `queue.rs`, `QrPanel`, `Reactions`, `PlayMode`, `control.rs`?**
  _High betweenness centrality (0.600) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `super`, `Producer`, `EngineHandle`, `consumer.rs`, `String`?**
  _High betweenness centrality (0.043) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `output.rs`, `video.rs`, `config.rs`, `AddDialog`, `server.rs`, `installer/mod.rs`, `media.rs`, `EngineHandle`, `String`, `queue.rs`, `Reactions`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._
- **Are the 34 inferred relationships involving `text()` (e.g. with `.contents()` and `.key_selector()`) actually correct?**
  _`text()` has 34 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _22 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13666666666666666 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.061683599419448475 - nodes in this community are weakly interconnected._