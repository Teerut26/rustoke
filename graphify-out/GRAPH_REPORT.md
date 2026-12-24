# Graph Report - rustoke  (2026-12-24)

## Corpus Check
- 122 files · ~99,077 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 2467 nodes · 6724 edges · 111 communities (93 shown, 18 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 421 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2e7058f9`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- player_bar.rs
- config.rs
- QrPanel
- server.rs
- Rustoke 🎤
- installer/mod.rs
- push-tag.sh
- media.rs
- align
- rustoke
- theme.rs
- asyncbufreadext
- sing/worker.rs
- devicetrait
- fromsample
- translate.rs
- hosttrait
- layout
- margin
- options
- consumer.rs
- path
- pathbuf
- download.rs
- queue.rs
- process.rs
- SnapshotShared
- sizedsample
- streamtrait
- stroke
- vec2
- youtube_auth/mod.rs
- video.rs
- tests.rs
- youtube.rs
- install
- paths.rs
- .open_video_streams
- widgets.rs
- youtube/mod.rs
- src/model.rs
- Track
- Query
- player.rs
- EngineHandle
- idle.rs
- Stems
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- queue_row
- YuvPicture
- gui/mod.rs
- sing.rs
- proto.rs
- LyricsDialog
- Incoming
- String
- karaoke.rs
- text
- App.tsx
- .update
- heading
- devDependencies
- AddDialog
- compilerOptions
- Producer
- src/api.rs
- parse.rs
- Model
- .spawn
- build.rs
- LyricLine
- engine.rs
- browser.rs
- run_pipeline
- rustoke-remote
- matching.rs
- ChildConn
- super
- Reactions
- parse_lrc
- genie.rs
- musixmatch.rs
- client.rs
- decode_stream
- Ytm
- files.rs
- search
- AudioHost
- separation.rs
- control.rs
- Client
- Lyrics
- search
- row
- Language
- Config
- .enqueue_with_limit
- search
- main.rs
- translation_cache.rs
- .load_lyrics
- util.rs
- PlayMode
- sine

## God Nodes (most connected - your core abstractions)
1. `text()` - 57 edges
2. `Client` - 57 edges
3. `Stems` - 56 edges
4. `Shared` - 54 edges
5. `AddDialog` - 45 edges
6. `EngineHandle` - 36 edges
7. `SnapshotShared` - 30 edges
8. `heading()` - 30 edges
9. `LyricLine` - 30 edges
10. `Remote` - 28 edges

## Surprising Connections (you probably didn't know these)
- `NowPlaying` --references--> `String`  [EXTRACTED]
  web/wasm/src/api.rs → src/installer/mod.rs
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs
- `device_poll_and_refresh_against_mock()` --calls--> `post()`  [INFERRED]
  src/youtube_auth/mod.rs → web/wasm/src/browser.rs
- `version()` --references--> `String`  [EXTRACTED]
  build.rs → src/installer/mod.rs
- `env()` --references--> `String`  [EXTRACTED]
  build.rs → src/installer/mod.rs

## Import Cycles
- 1-file cycle: `src/beat/worker.rs -> src/beat/worker.rs`
- 2-file cycle: `src/gui/fade.rs -> src/gui/mod.rs -> src/gui/fade.rs`
- 2-file cycle: `src/config.rs -> src/state/translation.rs -> src/config.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/lyrics/translation_cache.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (111 total, 18 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.09
Nodes (24): BufferSize, ChannelCount, Device, MixerDeviceSink, SampleRate, EngineSource, init_audio(), init_device_audio() (+16 more)

### Community 1 - "Shared"
Cohesion: 0.06
Nodes (24): AsyncMutex, Notify, Semaphore, LyricFont, detect_local_ip(), Arc, AtomicBool, AtomicUsize (+16 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.23
Nodes (21): Slider, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R (+13 more)

### Community 3 - "config.rs"
Cohesion: 0.16
Nodes (34): load_lyric_font_from(), load_queue_limit_from(), load_saved_beat_counter_off(), load_saved_lyric_font(), load_saved_reactions_off(), load_saved_translation(), load_saved_use_lan_link(), load_saved_video_quality() (+26 more)

### Community 4 - "QrPanel"
Cohesion: 0.10
Nodes (30): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+22 more)

### Community 5 - "server.rs"
Cohesion: 0.16
Nodes (38): ApiError, Html, api_collection(), api_control(), api_install_cancel(), api_install_retry(), api_playlist(), api_queue() (+30 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.10
Nodes (19): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+11 more)

### Community 7 - "installer/mod.rs"
Cohesion: 0.20
Nodes (19): cancel(), finish_failed(), finish_success(), install_missing(), install_tool(), InstallDto, InstallState, InstallStatus (+11 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "media.rs"
Cohesion: 0.12
Nodes (24): serialize, check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command(), check_and_publish() (+16 more)

### Community 12 - "theme.rs"
Cohesion: 0.11
Nodes (26): arc, egui, FontDefinitions, FontFamily, paint(), Context, Rect, handle_fullscreen() (+18 more)

### Community 14 - "sing/worker.rs"
Cohesion: 0.08
Nodes (40): Complex32, ComplexToReal, Environment, SessionBuilder, a_tone_lands_in_its_band(), LogMel, main(), mel_step() (+32 more)

### Community 17 - "translate.rs"
Cohesion: 0.19
Nodes (23): Answer, answers_are_matched_line_by_line(), ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small(), by_source(), is_han() (+15 more)

### Community 22 - "consumer.rs"
Cohesion: 0.20
Nodes (12): ordering, AudioChunk, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self (+4 more)

### Community 25 - "download.rs"
Cohesion: 0.11
Nodes (41): get, HeaderMap, router, an_interrupted_range_goes_on_where_it_stopped(), backoff(), check_cancelled(), download_audio(), download_from_any() (+33 more)

### Community 26 - "queue.rs"
Cohesion: 0.20
Nodes (20): failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), is_prep_turn(), next_ready_song_is_on_stage_as_soon_as_the_last_one_ends(), owner_order(), pick_candidate(), pick_prefers_owner_who_played_longest_ago() (+12 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (32): E, ExitStatus, IntoIterator, InstallError, Self, Download, extract_archive(), failed() (+24 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.14
Nodes (11): AtomicU32, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex (+3 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (54): AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code() (+46 more)

### Community 34 - "video.rs"
Cohesion: 0.05
Nodes (53): FrameWaker, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture (+45 more)

### Community 35 - "tests.rs"
Cohesion: 0.24
Nodes (12): a_full_quota_disables_results(), a_playable_song_shows_how_much_of_its_vocal_is_removed(), added_songs_can_be_added_again(), an_opened_album_hides_the_results_behind_it(), download_status_shows_progress_and_time(), further_pages_skip_songs_already_listed(), missing_tools_are_reported(), model() (+4 more)

### Community 36 - "youtube.rs"
Cohesion: 0.15
Nodes (20): karaoke_query(), live_karaoke_lists_songs_that_load(), live_refused_sessions_are_replaced(), pick_song(), result(), Arc, CancellationToken, Innertube (+12 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.23
Nodes (17): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared, app_data_dir(), env_dir(), exe() (+9 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.09
Nodes (28): mpsc, SongVideo, a_song_cut_off_while_playing_is_downloaded_again(), director_loop(), NotStarted, Arc, FnOnce, From (+20 more)

### Community 40 - "widgets.rs"
Cohesion: 0.12
Nodes (36): PointerButton, centered_row(), Field, fmt_time(), modal(), primary_btn(), result_row(), results_list() (+28 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (28): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+20 more)

### Community 42 - "src/model.rs"
Cohesion: 0.13
Nodes (13): Collection, LyricWord, Playlist, Arc, Instant, Option, PathBuf, Vec (+5 more)

### Community 43 - "Track"
Cohesion: 0.05
Nodes (58): BTreeSet, a_bar_cut_short_starts_a_new_one(), around(), centre(), count(), near(), places(), Iterator (+50 more)

### Community 44 - "Query"
Cohesion: 0.17
Nodes (19): Query, best(), candidate(), credit_lines_are_dropped(), drop_credits(), fetch_lyrics(), Found, gather() (+11 more)

### Community 45 - "player.rs"
Cohesion: 0.15
Nodes (18): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+10 more)

### Community 46 - "EngineHandle"
Cohesion: 0.20
Nodes (4): controls_are_not_blocked_by_the_waiting_producer(), EngineHandle, FnOnce, the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "idle.rs"
Cohesion: 0.22
Nodes (19): add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card(), Arc (+11 more)

### Community 48 - "Stems"
Cohesion: 0.09
Nodes (30): Model, Option, a_song_can_be_used_while_it_arrives(), cross_fade(), Length, Live, read_frames(), regions_are_made_from_the_playing_position_on() (+22 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.24
Nodes (18): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+10 more)

### Community 54 - "queue_row"
Cohesion: 0.38
Nodes (10): Requests, empty_queue(), queue_row(), Color32, Option, Ui, View, show() (+2 more)

### Community 55 - "YuvPicture"
Cohesion: 0.19
Nodes (15): BindGroup, RenderPipeline, Sampler, converts_bt709_colours(), first_pixel(), render_state(), Drop, Option (+7 more)

### Community 56 - "gui/mod.rs"
Cohesion: 0.13
Nodes (20): CreationContext, Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Arc, Context (+12 more)

### Community 57 - "sing.rs"
Cohesion: 0.21
Nodes (26): a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry(), fetch_range() (+18 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "LyricsDialog"
Cohesion: 0.17
Nodes (18): Action, Busy, candidate_row(), LyricsDialog, LyricsTarget, Msg, Arc, Context (+10 more)

### Community 60 - "Incoming"
Cohesion: 0.13
Nodes (17): AsyncFnOnce, Condvar, an_unreadable_file_ends_the_download(), decode_into(), receive(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order(), End (+9 more)

### Community 61 - "String"
Cohesion: 0.11
Nodes (46): Install, From, String, clean_line(), tail_text(), strip_ansi(), Deps, Server (+38 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.06
Nodes (72): Glyph, Mesh, Painter, blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total() (+64 more)

### Community 63 - "text"
Cohesion: 0.23
Nodes (15): Button, Ui, alpha(), Color32, badge(), choice_btn(), icon_btn(), Color32 (+7 more)

### Community 64 - "App.tsx"
Cohesion: 0.08
Nodes (29): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+21 more)

### Community 65 - ".update"
Cohesion: 0.10
Nodes (15): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+7 more)

### Community 66 - "heading"
Cohesion: 0.32
Nodes (18): RichText, beat_section(), change_translation(), cheers_section(), login_code_card(), lyric_font_section(), opening_the_login_page_also_copies_the_code(), queue_limit_section() (+10 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.08
Nodes (38): a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), Msg, pages_of_an_older_search_are_dropped(), Arc (+30 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "Producer"
Cohesion: 0.17
Nodes (11): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex (+3 more)

### Community 71 - "src/api.rs"
Cohesion: 0.21
Nodes (17): Collection, Deps, FailedItem, HistoryEntry, Install, Me, NowPlaying, Playlist (+9 more)

### Community 72 - "parse.rs"
Cohesion: 0.18
Nodes (40): album(), answer(), appended(), arr(), Artist, col(), collection(), collections_keep_what_opens_them() (+32 more)

### Community 73 - "Model"
Cohesion: 0.12
Nodes (14): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, SearchPage (+6 more)

### Community 74 - ".spawn"
Cohesion: 0.23
Nodes (8): Spawn, Ep, Box, Option, OsString, Self, spawn_child(), threads()

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (11): env(), main(), modified(), npm(), Command, Option, Path, run() (+3 more)

### Community 76 - "LyricLine"
Cohesion: 0.17
Nodes (23): BytesStart, attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync() (+15 more)

### Community 77 - "engine.rs"
Cohesion: 0.13
Nodes (24): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), copy_planar(), EngineState, LoadedTrack, make_stretcher(), pitch_ratio() (+16 more)

### Community 78 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), every(), get(), is_visible(), load(), new_client_id() (+10 more)

### Community 79 - "run_pipeline"
Cohesion: 0.20
Nodes (20): AcquireError, AsRef, P, acquire(), check_cancelled(), fmt_dur(), fmt_size(), prepare_song() (+12 more)

### Community 82 - "matching.rs"
Cohesion: 0.27
Nodes (12): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Option (+4 more)

### Community 83 - "ChildConn"
Cohesion: 0.13
Nodes (14): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+6 more)

### Community 84 - "super"
Cohesion: 0.12
Nodes (28): Fn, T, Vec, shortlist(), Vec, search(), Option, Vec (+20 more)

### Community 85 - "Reactions"
Cohesion: 0.19
Nodes (9): cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec, VecDeque (+1 more)

### Community 86 - "parse_lrc"
Cohesion: 0.39
Nodes (6): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec

### Community 87 - "genie.rs"
Cohesion: 0.32
Nodes (11): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Option, Vec (+3 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.32
Nodes (11): call(), found(), Instant, Option, PathBuf, Value, Vec, search() (+3 more)

### Community 89 - "client.rs"
Cohesion: 0.25
Nodes (8): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Fake, run(), client(), Self, thread

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "Ytm"
Cohesion: 0.22
Nodes (11): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+3 more)

### Community 92 - "files.rs"
Cohesion: 0.25
Nodes (20): all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), dir(), in_place(), installed() (+12 more)

### Community 93 - "search"
Cohesion: 0.43
Nodes (6): deserialize, Item, request(), Option, Vec, search()

### Community 94 - "AudioHost"
Cohesion: 0.24
Nodes (12): Adapter, DeviceType, Renderer, AudioHost, open(), pick_adapter(), rank(), Arc (+4 more)

### Community 95 - "separation.rs"
Cohesion: 0.22
Nodes (15): failed(), Job, next_job(), Arc, Handle, Model, Option, Self (+7 more)

### Community 96 - "control.rs"
Cohesion: 0.22
Nodes (5): Control, Self, Song, Shared, shift()

### Community 97 - "Client"
Cohesion: 0.33
Nodes (6): Client, Conn, Model, Send, probe_open_range(), Started

### Community 98 - "Lyrics"
Cohesion: 0.21
Nodes (15): Lyrics, a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option (+7 more)

### Community 99 - "search"
Cohesion: 0.48
Nodes (6): escape(), parse(), results_are_read(), Vec, search(), tag()

### Community 100 - "row"
Cohesion: 0.36
Nodes (7): HistoryPanel, row(), HistoryEntry, Option, Ui, View, artist_or_default()

### Community 101 - "Language"
Cohesion: 0.20
Nodes (10): ask(), ask_blocking(), Language, HashMap, Option, Self, Value, shipped() (+2 more)

### Community 102 - "Config"
Cohesion: 0.16
Nodes (12): I, Config, defaults_are_sane(), env_value(), help_text(), parse_headless_no_tunnel(), parse_port(), parse_port_flag() (+4 more)

### Community 103 - ".enqueue_with_limit"
Cohesion: 0.28
Nodes (6): clean_name(), clip_or(), Arc, SearchResult, Self, Shared

### Community 104 - "search"
Cohesion: 0.48
Nodes (6): found(), line(), Option, Value, Vec, search()

### Community 105 - "main.rs"
Cohesion: 0.30
Nodes (11): exit, bind_port(), main(), print_headless_info(), Arc, Shared, TcpListener, UnboundedReceiver (+3 more)

### Community 106 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

### Community 107 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 108 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 109 - "PlayMode"
Cohesion: 0.20
Nodes (3): PlayMode, Into, Self

### Community 110 - "sine"
Cohesion: 0.50
Nodes (4): StereoFrame, Vec, sine(), the_source_never_ends_and_plays_what_is_loaded()

## Knowledge Gaps
- **63 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+58 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `QrPanel`, `server.rs`, `installer/mod.rs`, `media.rs`, `sing/worker.rs`, `translate.rs`, `download.rs`, `queue.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `src/model.rs`, `Track`, `Query`, `player.rs`, `EngineHandle`, `Stems`, `stage.rs`, `queue_row`, `gui/mod.rs`, `sing.rs`, `LyricsDialog`, `Incoming`, `text`, `.update`, `heading`, `AddDialog`, `src/api.rs`, `parse.rs`, `Model`, `.spawn`, `build.rs`, `LyricLine`, `browser.rs`, `run_pipeline`, `matching.rs`, `ChildConn`, `super`, `Reactions`, `parse_lrc`, `genie.rs`, `musixmatch.rs`, `client.rs`, `decode_stream`, `Ytm`, `search`, `AudioHost`, `separation.rs`, `control.rs`, `Client`, `Lyrics`, `search`, `Language`, `Config`, `.enqueue_with_limit`, `search`, `main.rs`, `.load_lyrics`, `PlayMode`?**
  _High betweenness centrality (0.512) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `output.rs`, `Client`, `video.rs`, `config.rs`, `youtube.rs`, `AddDialog`, `Config`, `installer/mod.rs`, `.open_video_streams`, `EngineHandle`, `Reactions`, `queue.rs`, `String`?**
  _High betweenness centrality (0.038) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `EngineHandle` to `output.rs`, `Shared`, `video.rs`, `Producer`, `.open_video_streams`, `engine.rs`, `consumer.rs`, `SnapshotShared`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Are the 42 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 42 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _63 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09274193548387097 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.05851063829787234 - nodes in this community are weakly interconnected._