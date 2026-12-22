# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 48 files · ~39,794 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1084 nodes · 2909 edges · 59 communities (43 shown, 16 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 221 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `65cd86d6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- .enqueue_with_limit
- config.rs
- src/lyrics.rs
- server.rs
- Rustoke 🎤
- media.rs
- push-tag.sh
- install_model
- align
- rustoke
- Song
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
- SearchResult
- AddDialog
- paths.rs
- pipeline.rs
- widgets.rs
- LyricsDialog
- installer/mod.rs
- RustokeApp
- dto.rs
- decode.rs
- EngineHandle
- queue.rs
- demucs.rs
- wrapped
- show
- theme.rs
- primary_btn
- Producer
- failure_detail
- install_card
- queue_row
- install
- spawn_reader

## God Nodes (most connected - your core abstractions)
1. `text()` - 39 edges
2. `Shared` - 39 edges
3. `EngineHandle` - 35 edges
4. `SnapshotShared` - 29 edges
5. `Song` - 27 edges
6. `EngineState` - 25 edges
7. `AddDialog` - 25 edges
8. `InstallError` - 25 edges
9. `SearchResult` - 24 edges
10. `LyricsDialog` - 20 edges

## Surprising Connections (you probably didn't know these)
- `realtime_stretcher_starts_and_finishes()` --calls--> `sine()`  [INFERRED]
  src/audio/engine.rs → src/audio/mod.rs
- `show()` --calls--> `card_frame()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `heading()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `primary_btn()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs
- `show()` --calls--> `text()`  [INFERRED]
  src/gui/idle.rs → src/gui/widgets.rs

## Import Cycles
- 2-file cycle: `src/gui/mod.rs -> src/gui/qr_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/settings_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (59 total, 16 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.14
Nodes (21): Device, SampleFormat, AudioHost, build_stream(), init_audio(), init_device_audio(), init_null_audio(), NullOutput (+13 more)

### Community 1 - "Shared"
Cohesion: 0.09
Nodes (19): AsyncMutex, Handle, Notify, detect_local_ip(), Arc, CancellationToken, Client, Default (+11 more)

### Community 2 - ".enqueue_with_limit"
Cohesion: 0.17
Nodes (9): PlayMode, Result, Self, clean_name(), clip_or(), Arc, Result, Self (+1 more)

### Community 3 - "config.rs"
Cohesion: 0.09
Nodes (36): exit, I, Config, defaults_are_sane(), env_value(), help_text(), load_demucs_model_from(), load_saved_demucs_model() (+28 more)

### Community 4 - "src/lyrics.rs"
Cohesion: 0.15
Nodes (27): deserialize, best_from_items(), candidates_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title() (+19 more)

### Community 5 - "server.rs"
Cohesion: 0.17
Nodes (30): ApiError, Html, Query, api_install_cancel(), api_install_retry(), api_queue(), api_remove(), api_search() (+22 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.11
Nodes (18): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+10 more)

### Community 7 - "media.rs"
Cohesion: 0.08
Nodes (37): serialize, check_dependencies(), CmdError, Deps, move_file(), CancellationToken, Duration, Option (+29 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "install_model"
Cohesion: 0.25
Nodes (16): SherpaModel, sherpa_model_ready(), sherpa_ready_for(), spleeter_accompaniment_path(), spleeter_model_dir(), spleeter_vocals_path(), ensure_sherpa_ready(), install_model() (+8 more)

### Community 12 - "Song"
Cohesion: 0.14
Nodes (10): arc, Lyrics, Arc, Instant, Option, PathBuf, Vec, Song (+2 more)

### Community 17 - "streams.rs"
Cohesion: 0.10
Nodes (28): mpsc, director_loop(), Arc, FnOnce, Option, Result, Self, Send (+20 more)

### Community 22 - "consumer.rs"
Cohesion: 0.14
Nodes (16): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+8 more)

### Community 25 - "String"
Cohesion: 0.06
Nodes (75): FnMut, get, HeaderMap, InnertubeError, RequestBuilder, router, From, String (+67 more)

### Community 26 - "text"
Cohesion: 0.26
Nodes (19): RichText, View, effects_section(), gain_slider(), login_code_card(), Option, Self, Ui (+11 more)

### Community 27 - "process.rs"
Cohesion: 0.15
Nodes (29): Command, Display, E, Range, InstallError, Self, clean_line(), Download (+21 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (13): AtomicU32, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex (+5 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (58): AtomicUsize, AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock() (+50 more)

### Community 34 - "video.rs"
Cohesion: 0.11
Nodes (22): Child, FrameWaker, ActiveDecoder, Decoder, PlayerCtl, Arc, AtomicBool, ColorImage (+14 more)

### Community 35 - "EngineState"
Cohesion: 0.16
Nodes (15): controls_are_not_blocked_by_the_waiting_producer(), EngineState, LoadedTrack, make_stretcher(), mixing_applies_vocal_gain_and_pads_short_stems(), pitch_ratio(), produce_chunk(), realtime_stretcher_starts_and_finishes() (+7 more)

### Community 36 - "SearchResult"
Cohesion: 0.23
Nodes (14): SearchResult, karaoke_query(), Arc, CancellationToken, Innertube, Instant, Option, Path (+6 more)

### Community 37 - "AddDialog"
Cohesion: 0.14
Nodes (16): HashSet, Action, AddDialog, Msg, Arc, Context, Future, Into (+8 more)

### Community 38 - "paths.rs"
Cohesion: 0.22
Nodes (24): app_data_dir(), demucs_venv_dir(), env_dir(), exe(), file_ready(), managed_cloudflared_path(), managed_demucs_path(), managed_demucs_python() (+16 more)

### Community 39 - "pipeline.rs"
Cohesion: 0.20
Nodes (22): AsRef, SemaphorePermit, acquire(), check_cancelled(), fetch_lyrics(), fmt_dur(), fmt_size(), prepare_song() (+14 more)

### Community 40 - "widgets.rs"
Cohesion: 0.19
Nodes (22): Button, card_frame(), choice_btn(), divider(), icon_btn(), modal(), result_row(), results_list() (+14 more)

### Community 41 - "LyricsDialog"
Cohesion: 0.18
Nodes (17): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+9 more)

### Community 42 - "installer/mod.rs"
Cohesion: 0.20
Nodes (20): cancel(), finish_failed(), finish_success(), install_missing(), install_tool(), InstallDto, InstallState, InstallStatus (+12 more)

### Community 43 - "RustokeApp"
Cohesion: 0.18
Nodes (14): App, repaint_delay(), Requests, Arc, Context, Duration, Frame, Option (+6 more)

### Community 44 - "dto.rs"
Cohesion: 0.20
Nodes (14): FailedItemDto, GuiQueueItem, MeDto, NowPlayingDto, progress_view(), QueueItemDto, QueueSnapshot, From (+6 more)

### Community 45 - "decode.rs"
Cohesion: 0.20
Nodes (16): S, decode_wav_stereo(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), read_frames(), resample_stereo(), resampler_handles_constant_signal(), resampler_preserves_length_and_silence() (+8 more)

### Community 46 - "EngineHandle"
Cohesion: 0.21
Nodes (4): EngineHandle, FnOnce, Path, Result

### Community 47 - "queue.rs"
Cohesion: 0.23
Nodes (13): failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), pick_candidate(), pick_prefers_owner_who_played_longest_ago(), round_robin_by_owner_fifo_within_owner(), rr_order(), CancellationToken (+5 more)

### Community 48 - "demucs.rs"
Cohesion: 0.25
Nodes (16): PythonCmd, ensure_demucs_diffq(), find_python(), install(), minutes(), probe_python(), CancellationToken, Duration (+8 more)

### Community 49 - "wrapped"
Cohesion: 0.23
Nodes (11): egui, Link, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, TextureHandle (+3 more)

### Community 50 - "show"
Cohesion: 0.32
Nodes (10): lyrics_view(), Context, Option, Shared, TextureHandle, Ui, show(), synced_lyrics() (+2 more)

### Community 51 - "theme.rs"
Cohesion: 0.26
Nodes (11): FontDefinitions, FontFamily, FontId, alpha(), bold(), bold_family(), configure_fonts(), latin_font_precedes_icon_font() (+3 more)

### Community 52 - "primary_btn"
Cohesion: 0.30
Nodes (8): Ui, candidate_row(), Ui, artist_or_default(), primary_btn(), Response, text_input(), truncated()

### Community 53 - "Producer"
Cohesion: 0.28
Nodes (8): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex

### Community 54 - "failure_detail"
Cohesion: 0.25
Nodes (7): ExitStatus, IntoIterator, Item, failure_detail(), Drop, PathBuf, TempDir

### Community 55 - "install_card"
Cohesion: 0.39
Nodes (8): install_card(), missing_dependencies(), queue_summary(), Arc, Shared, Ui, Vec, show()

### Community 56 - "queue_row"
Cohesion: 0.33
Nodes (8): queue_row(), Color32, Option, Ui, show(), status_label(), fmt_time(), with_duration()

### Community 57 - "install"
Cohesion: 0.52
Nodes (6): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Result, Shared

### Community 58 - "spawn_reader"
Cohesion: 0.33
Nodes (6): AsyncRead, Option, Send, UnboundedSender, spawn_reader(), Unpin

## Knowledge Gaps
- **15 isolated node(s):** `rustoke`, `Link`, `ฟีเจอร์`, `Ubuntu / Debian`, `Windows (PowerShell)` (+10 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `.enqueue_with_limit`, `config.rs`, `src/lyrics.rs`, `server.rs`, `media.rs`, `install_model`, `Song`, `streams.rs`, `text`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `SearchResult`, `AddDialog`, `paths.rs`, `pipeline.rs`, `widgets.rs`, `LyricsDialog`, `installer/mod.rs`, `dto.rs`, `decode.rs`, `EngineHandle`, `queue.rs`, `demucs.rs`, `wrapped`, `show`, `primary_btn`, `failure_detail`, `queue_row`, `spawn_reader`?**
  _High betweenness centrality (0.602) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `EngineHandle`, `Producer`, `consumer.rs`, `String`?**
  _High betweenness centrality (0.060) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `EngineHandle` to `output.rs`, `Shared`, `video.rs`, `EngineState`, `streams.rs`, `Producer`, `consumer.rs`, `SnapshotShared`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `text()` (e.g. with `.contents()` and `.mode_selector()`) actually correct?**
  _`text()` has 24 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `Link`, `ฟีเจอร์` to the rest of the system?**
  _15 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13666666666666666 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.09269162210338681 - nodes in this community are weakly interconnected._