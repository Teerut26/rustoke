# Graph Report - rustoke  (2026-12-24)

## Corpus Check
- 116 files · ~90,748 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 2307 nodes · 6258 edges · 116 communities (97 shown, 19 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 392 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `daacaa6b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
- Shared
- player_bar.rs
- config.rs
- dto.rs
- server.rs
- Rustoke 🎤
- installer/mod.rs
- push-tag.sh
- tunnel.rs
- align
- rustoke
- theme.rs
- asyncbufreadext
- worker.rs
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
- CancellationToken
- run_pipeline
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
- RustokeApp
- Found
- player.rs
- EngineHandle
- text
- Stems
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- queue.rs
- YuvPicture
- separation.rs
- sing.rs
- proto.rs
- LyricsDialog
- Incoming
- String
- karaoke.rs
- queue_row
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
- ChildConn
- build.rs
- LyricLine
- engine.rs
- browser.rs
- download.rs
- rustoke-remote
- Query
- QrPanel
- super
- Reactions
- parse_lrc
- genie.rs
- musixmatch.rs
- Lyrics
- decode_stream
- Ytm
- files.rs
- translation_cache.rs
- window.rs
- media.rs
- control.rs
- Client
- ranged
- Translation
- PlayMode
- SearchKind
- .new
- search
- search
- History
- client.rs
- .load_lyrics
- install
- TempDir
- sine
- .new
- spawn_child
- state/mod.rs
- remote.rs
- search

## God Nodes (most connected - your core abstractions)
1. `Client` - 57 edges
2. `text()` - 55 edges
3. `Stems` - 53 edges
4. `Shared` - 48 edges
5. `AddDialog` - 45 edges
6. `EngineHandle` - 36 edges
7. `SnapshotShared` - 30 edges
8. `LyricLine` - 30 edges
9. `Remote` - 28 edges
10. `EngineState` - 27 edges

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
- 2-file cycle: `src/config.rs -> src/state/translation.rs -> src/config.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/lyrics/translation_cache.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (116 total, 19 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.09
Nodes (26): BufferSize, ChannelCount, Device, MixerDeviceSink, SampleRate, Source, AudioHost, EngineSource (+18 more)

### Community 1 - "Shared"
Cohesion: 0.10
Nodes (9): AsyncMutex, Notify, Semaphore, AtomicUsize, Handle, Mutex, OnceLock, State (+1 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.23
Nodes (21): Slider, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R (+13 more)

### Community 3 - "config.rs"
Cohesion: 0.12
Nodes (40): I, Config, defaults_are_sane(), env_value(), help_text(), load_queue_limit_from(), load_saved_reactions_off(), load_saved_translation() (+32 more)

### Community 4 - "dto.rs"
Cohesion: 0.18
Nodes (18): FailedItemDto, GuiQueueItem, MeDto, movable(), NowPlayingDto, progress_view(), QueueItemDto, QueueSnapshot (+10 more)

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

### Community 9 - "tunnel.rs"
Cohesion: 0.32
Nodes (10): extract_cloudflare_url(), is_error_line(), publish(), Arc, Option, Shared, run_tunnel(), supervise() (+2 more)

### Community 12 - "theme.rs"
Cohesion: 0.14
Nodes (21): egui, FontDefinitions, FontFamily, FontId, paint(), Context, Rect, handle_fullscreen() (+13 more)

### Community 14 - "worker.rs"
Cohesion: 0.19
Nodes (17): Complex32, ComplexToReal, OsString, RealToComplex, end_with_app(), lower_priority(), main(), Mdx (+9 more)

### Community 17 - "translate.rs"
Cohesion: 0.17
Nodes (27): Answer, answers_are_matched_line_by_line(), ask(), ask_blocking(), ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small() (+19 more)

### Community 22 - "consumer.rs"
Cohesion: 0.25
Nodes (9): ordering, AudioConsumer, frames_are_written_for_any_channel_count(), producer_consumer_pipeline_plays_and_finishes(), Option, Receiver, Self, StereoFrame (+1 more)

### Community 25 - "CancellationToken"
Cohesion: 0.17
Nodes (17): backoff(), fetch_segment(), or_cancelled(), probe_stream(), RangePart, read_body(), AtomicU64, CancellationToken (+9 more)

### Community 26 - "run_pipeline"
Cohesion: 0.20
Nodes (20): AcquireError, AsRef, P, acquire(), check_cancelled(), fmt_dur(), fmt_size(), prepare_song() (+12 more)

### Community 27 - "process.rs"
Cohesion: 0.14
Nodes (28): E, ExitStatus, IntoIterator, InstallError, Self, Download, extract_archive(), failed() (+20 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.14
Nodes (11): AtomicU32, EngineSnapshot, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex (+3 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (54): AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code() (+46 more)

### Community 34 - "video.rs"
Cohesion: 0.06
Nodes (52): FrameWaker, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture (+44 more)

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
Cohesion: 0.35
Nodes (12): app_data_dir(), env_dir(), exe(), managed_cloudflared_path(), managed_ffmpeg_path(), program_available(), resolve_cloudflared(), resolve_ffmpeg() (+4 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.11
Nodes (31): exit, mpsc, SongVideo, bind_port(), main(), print_headless_info(), Arc, Shared (+23 more)

### Community 40 - "widgets.rs"
Cohesion: 0.12
Nodes (36): PointerButton, badge(), centered_block(), centered_label(), centered_row(), divider(), Field, modal() (+28 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (29): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+21 more)

### Community 42 - "src/model.rs"
Cohesion: 0.13
Nodes (14): Collection, LyricWord, Playlist, Arc, Instant, Option, PathBuf, Vec (+6 more)

### Community 43 - "RustokeApp"
Cohesion: 0.13
Nodes (19): CreationContext, HistoryPanel, HistoryEntry, Option, View, repaint_delay(), Arc, Context (+11 more)

### Community 44 - "Found"
Cohesion: 0.18
Nodes (18): best(), candidate(), credit_lines_are_dropped(), drop_credits(), fetch_lyrics(), Found, gather(), live_every_provider() (+10 more)

### Community 45 - "player.rs"
Cohesion: 0.15
Nodes (18): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+10 more)

### Community 46 - "EngineHandle"
Cohesion: 0.19
Nodes (4): EngineHandle, FnOnce, Receiver, the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "text"
Cohesion: 0.11
Nodes (35): Button, Ui, row(), Ui, add_here(), install_card(), missing_dependencies(), notice_card() (+27 more)

### Community 48 - "Stems"
Cohesion: 0.09
Nodes (30): RwLock, Model, Option, a_song_can_be_used_while_it_arrives(), cross_fade(), Length, Live, read_frames() (+22 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.25
Nodes (18): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+10 more)

### Community 54 - "queue.rs"
Cohesion: 0.19
Nodes (19): failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), is_prep_turn(), owner_order(), pick_candidate(), pick_prefers_owner_who_played_longest_ago(), play_next_jumps_the_round_without_changing_it() (+11 more)

### Community 55 - "YuvPicture"
Cohesion: 0.16
Nodes (16): arc, BindGroup, RenderPipeline, Sampler, converts_bt709_colours(), first_pixel(), render_state(), Drop (+8 more)

### Community 56 - "separation.rs"
Cohesion: 0.22
Nodes (15): failed(), Job, next_job(), Arc, Handle, Model, Option, Self (+7 more)

### Community 57 - "sing.rs"
Cohesion: 0.20
Nodes (24): a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_separation_ready(), Entry, fetch_entry(), fetch_range(), find_directory(), find_entry() (+16 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "LyricsDialog"
Cohesion: 0.17
Nodes (18): Action, Busy, candidate_row(), LyricsDialog, LyricsTarget, Msg, Arc, Context (+10 more)

### Community 60 - "Incoming"
Cohesion: 0.16
Nodes (14): Condvar, decode_into(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order(), End, Incoming, IncomingReader, Arc (+6 more)

### Community 61 - "String"
Cohesion: 0.14
Nodes (40): From, String, added_message(), fmt_time(), key_text(), link_kind(), LinkKind, looks_like_url() (+32 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.07
Nodes (70): Glyph, Mesh, Painter, blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total() (+62 more)

### Community 63 - "queue_row"
Cohesion: 0.27
Nodes (13): Requests, empty_queue(), queue_row(), Color32, Option, Ui, View, show() (+5 more)

### Community 64 - "App.tsx"
Cohesion: 0.08
Nodes (29): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+21 more)

### Community 65 - ".update"
Cohesion: 0.12
Nodes (9): Rc, RefCell, App, Remote, FnOnce, Into, Self, Value (+1 more)

### Community 66 - "heading"
Cohesion: 0.33
Nodes (16): RichText, change_translation(), cheers_section(), login_code_card(), opening_the_login_page_also_copies_the_code(), queue_limit_section(), Option, Ui (+8 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.12
Nodes (29): a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), Msg, pages_of_an_older_search_are_dropped(), Arc (+21 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "Producer"
Cohesion: 0.15
Nodes (9): ChunkSender, Producer, Arc, AtomicBool, Drop, JoinHandle, Mutex, Self (+1 more)

### Community 71 - "src/api.rs"
Cohesion: 0.17
Nodes (20): Install, Collection, Deps, FailedItem, HistoryEntry, Install, Me, NowPlaying (+12 more)

### Community 72 - "parse.rs"
Cohesion: 0.18
Nodes (40): album(), answer(), appended(), arr(), Artist, col(), collection(), collections_keep_what_opens_them() (+32 more)

### Community 73 - "Model"
Cohesion: 0.12
Nodes (14): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, SearchPage (+6 more)

### Community 74 - "ChildConn"
Cohesion: 0.12
Nodes (14): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+6 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (11): env(), main(), modified(), npm(), Command, Option, Path, run() (+3 more)

### Community 76 - "LyricLine"
Cohesion: 0.17
Nodes (23): BytesStart, attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync() (+15 more)

### Community 77 - "engine.rs"
Cohesion: 0.12
Nodes (29): AudioChunk, Vec, a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), EngineState (+21 more)

### Community 78 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), every(), get(), is_visible(), load(), new_client_id() (+10 more)

### Community 79 - "download.rs"
Cohesion: 0.20
Nodes (18): AsyncFnOnce, get, router, an_interrupted_range_goes_on_where_it_stopped(), an_unreadable_file_ends_the_download(), check_cancelled(), download_audio(), download_from_any() (+10 more)

### Community 82 - "Query"
Cohesion: 0.19
Nodes (17): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+9 more)

### Community 83 - "QrPanel"
Cohesion: 0.21
Nodes (12): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Self (+4 more)

### Community 84 - "super"
Cohesion: 0.15
Nodes (24): Vec, search(), Option, Vec, search(), unpack(), json(), names() (+16 more)

### Community 85 - "Reactions"
Cohesion: 0.17
Nodes (10): clean_name(), cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec (+2 more)

### Community 86 - "parse_lrc"
Cohesion: 0.39
Nodes (6): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec

### Community 87 - "genie.rs"
Cohesion: 0.32
Nodes (11): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Option, Vec (+3 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.32
Nodes (11): call(), found(), Instant, Option, PathBuf, Value, Vec, search() (+3 more)

### Community 89 - "Lyrics"
Cohesion: 0.21
Nodes (15): Lyrics, a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option (+7 more)

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "Ytm"
Cohesion: 0.22
Nodes (11): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+3 more)

### Community 92 - "files.rs"
Cohesion: 0.16
Nodes (22): Asset, dir(), in_place(), installed(), model_path(), plan(), Model, Option (+14 more)

### Community 93 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "media.rs"
Cohesion: 0.24
Nodes (10): serialize, clean_line(), check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command() (+2 more)

### Community 96 - "control.rs"
Cohesion: 0.22
Nodes (5): Control, Self, Song, Shared, shift()

### Community 97 - "Client"
Cohesion: 0.42
Nodes (4): Client, Model, probe_open_range(), Started

### Community 98 - "ranged"
Cohesion: 0.36
Nodes (9): HeaderMap, gated(), parse_total_from_content_range(), payload(), plain(), probe_only(), ranged(), Response (+1 more)

### Community 99 - "Translation"
Cohesion: 0.33
Nodes (3): Option, Self, Translation

### Community 100 - "PlayMode"
Cohesion: 0.23
Nodes (6): PlayMode, clip_or(), Arc, SearchResult, Self, Shared

### Community 101 - "SearchKind"
Cohesion: 0.26
Nodes (8): SearchKind, live_search_pages_corrects_and_opens_lists(), Playlist, SearchPage, Self, Value, SearchPage, Ytm

### Community 102 - ".new"
Cohesion: 0.27
Nodes (7): detect_local_ip(), Arc, Default, Option, Self, TunnelState, UnboundedSender

### Community 103 - "search"
Cohesion: 0.48
Nodes (6): escape(), parse(), results_are_read(), Vec, search(), tag()

### Community 104 - "search"
Cohesion: 0.48
Nodes (6): found(), line(), Option, Value, Vec, search()

### Community 105 - "History"
Cohesion: 0.19
Nodes (8): History, HistoryEntry, Option, PathBuf, SearchResult, Self, Song, Vec

### Community 106 - "client.rs"
Cohesion: 0.19
Nodes (12): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Conn, Fake, Planar, Send, run() (+4 more)

### Community 107 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 108 - "install"
Cohesion: 0.20
Nodes (9): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared, find_file(), Option, Path (+1 more)

### Community 109 - "TempDir"
Cohesion: 0.38
Nodes (4): Drop, PathBuf, Self, TempDir

### Community 110 - "sine"
Cohesion: 0.50
Nodes (4): StereoFrame, Vec, sine(), the_source_never_ends_and_plays_what_is_loaded()

### Community 112 - "spawn_child"
Cohesion: 0.29
Nodes (5): Spawn, Ep, Box, Self, spawn_child()

### Community 113 - "state/mod.rs"
Cohesion: 0.20
Nodes (7): CancellationToken, Deps, HashMap, HistoryEntry, Innertube, Vec, Ytm

### Community 114 - "remote.rs"
Cohesion: 0.25
Nodes (6): Cell, Function, is_picked_video(), Refresh, Model, SearchResult

### Community 115 - "search"
Cohesion: 0.43
Nodes (6): deserialize, Item, request(), Option, Vec, search()

## Knowledge Gaps
- **63 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+58 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `dto.rs`, `server.rs`, `installer/mod.rs`, `tunnel.rs`, `worker.rs`, `translate.rs`, `CancellationToken`, `run_pipeline`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `src/model.rs`, `Found`, `player.rs`, `EngineHandle`, `text`, `Stems`, `stage.rs`, `queue.rs`, `separation.rs`, `sing.rs`, `LyricsDialog`, `Incoming`, `queue_row`, `.update`, `heading`, `AddDialog`, `src/api.rs`, `parse.rs`, `Model`, `ChildConn`, `build.rs`, `LyricLine`, `browser.rs`, `download.rs`, `Query`, `QrPanel`, `super`, `Reactions`, `parse_lrc`, `genie.rs`, `musixmatch.rs`, `Lyrics`, `decode_stream`, `Ytm`, `window.rs`, `media.rs`, `control.rs`, `Client`, `Translation`, `PlayMode`, `SearchKind`, `.new`, `search`, `search`, `History`, `client.rs`, `.load_lyrics`, `.new`, `spawn_child`, `search`?**
  _High betweenness centrality (0.546) - this node is a cross-community bridge._
- **Why does `Lyrics` connect `Lyrics` to `src/model.rs`, `.load_lyrics`, `Found`, `LyricLine`, `translate.rs`, `YuvPicture`, `String`, `karaoke.rs`?**
  _High betweenness centrality (0.040) - this node is a cross-community bridge._
- **Why does `show()` connect `karaoke.rs` to `Lyrics`, `Translation`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Are the 40 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 40 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _63 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `output.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08907563025210084 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.09523809523809523 - nodes in this community are weakly interconnected._