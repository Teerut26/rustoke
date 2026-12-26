# Graph Report - rustoke  (2026-12-25)

## Corpus Check
- 139 files · ~124,229 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3025 nodes · 8398 edges · 118 communities (100 shown, 18 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 569 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `fcef3597`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- AudioHost
- Shared
- player_bar.rs
- config.rs
- media_session.rs
- server.rs
- Rustoke 🎤
- installer/mod.rs
- push-tag.sh
- grid.rs
- align
- rustoke
- theme.rs
- asyncbufreadext
- translation.rs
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
- Language
- EngineHandle
- install_card
- Stems
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- Tape
- equalizer.rs
- gui/mod.rs
- sing.rs
- proto.rs
- LyricsDialog
- Incoming
- String
- karaoke.rs
- translation_cache.rs
- App.tsx
- .update
- pal
- devDependencies
- AddDialog
- compilerOptions
- Producer
- src/api.rs
- parse.rs
- Model
- Ytm
- build.rs
- LyricLine
- engine.rs
- browser.rs
- sound_controls.rs
- rustoke-remote
- matching.rs
- .load_lyrics
- super
- Reactions
- parse_lrc
- genie.rs
- musixmatch.rs
- Judge
- decode_stream
- beats.rs
- files.rs
- microphone.rs
- window.rs
- egui
- .open_sink
- scoring.rs
- download.rs
- row
- Item
- History
- sing/worker.rs
- util.rs
- Retry
- control.rs
- Analysis
- BlockResampler
- media.rs
- PlayMode
- Client
- output.rs
- beat_counter.rs
- ranged
- EngineSource
- queue_row
- .new
- search

## God Nodes (most connected - your core abstractions)
1. `pal()` - 90 edges
2. `text()` - 65 edges
3. `Shared` - 63 edges
4. `Stems` - 61 edges
5. `Client` - 57 edges
6. `EngineHandle` - 45 edges
7. `AddDialog` - 45 edges
8. `heading()` - 36 edges
9. `SnapshotShared` - 35 edges
10. `LyricLine` - 30 edges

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
- 2-file cycle: `src/audio/consumer.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`

## Communities (118 total, 18 thin omitted)

### Community 0 - "AudioHost"
Cohesion: 0.21
Nodes (9): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, init_device_audio(), live_switching_between_devices(), locked(), Mutex, Receiver (+1 more)

### Community 1 - "Shared"
Cohesion: 0.06
Nodes (20): AsyncMutex, Notify, Semaphore, ThemeChoice, AtomicBool, AtomicUsize, CancellationToken, Deps (+12 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.13
Nodes (33): Slider, Bar, column(), control_row(), cuts_vocals(), gain_slider(), popup_above(), popup_btn() (+25 more)

### Community 3 - "config.rs"
Cohesion: 0.06
Nodes (84): exit, I, MicDevice, Config, defaults_are_sane(), env_value(), help_text(), load_equalizer_from() (+76 more)

### Community 4 - "media_session.rs"
Cohesion: 0.06
Nodes (55): MediaControlEvent, MediaControls, SeekDirection, EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), long_names_stay_inside_the_corner() (+47 more)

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

### Community 9 - "grid.rs"
Cohesion: 0.20
Nodes (26): Part, a_bar_cut_short_starts_a_new_one(), around(), beats_of(), best_bar(), centre(), count(), even() (+18 more)

### Community 12 - "theme.rs"
Cohesion: 0.09
Nodes (32): FontDefinitions, FontFamily, paint(), Rect, Ui, View, show(), stays_inside_the_corner() (+24 more)

### Community 14 - "translation.rs"
Cohesion: 0.23
Nodes (14): a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option, PathBuf (+6 more)

### Community 17 - "translate.rs"
Cohesion: 0.17
Nodes (23): Answer, answers_are_matched_line_by_line(), ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small(), by_source(), is_han() (+15 more)

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (24): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+16 more)

### Community 25 - "CancellationToken"
Cohesion: 0.17
Nodes (17): backoff(), fetch_segment(), or_cancelled(), probe_stream(), RangePart, read_body(), AtomicU64, CancellationToken (+9 more)

### Community 26 - "queue.rs"
Cohesion: 0.05
Nodes (64): AcquireError, AsRef, ordering, P, acquire(), check_cancelled(), fmt_dur(), fmt_size() (+56 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (32): E, ExitStatus, IntoIterator, InstallError, Self, Download, extract_archive(), failed() (+24 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (11): load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU32, AtomicU64, EqGains, Mutex (+3 more)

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
Cohesion: 0.19
Nodes (17): SongVideo, a_song_cut_off_while_playing_is_downloaded_again(), director_loop(), NotStarted, Arc, From, Future, Option (+9 more)

### Community 40 - "widgets.rs"
Cohesion: 0.11
Nodes (43): PointerButton, Action, candidate_row(), Ui, artist_or_default(), badge(), centered_block(), centered_label() (+35 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (28): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+20 more)

### Community 42 - "src/model.rs"
Cohesion: 0.12
Nodes (14): Collection, LyricWord, Playlist, Arc, Instant, PathBuf, Track, Vec (+6 more)

### Community 43 - "Track"
Cohesion: 0.13
Nodes (14): BTreeSet, Beat, Beats, Mono, Now, Arc, AtomicBool, Mutex (+6 more)

### Community 44 - "Query"
Cohesion: 0.17
Nodes (19): Query, best(), candidate(), credit_lines_are_dropped(), drop_credits(), fetch_lyrics(), Found, gather() (+11 more)

### Community 45 - "Language"
Cohesion: 0.21
Nodes (11): ask(), ask_blocking(), Language, plain_form(), read_answer(), HashMap, Option, Self (+3 more)

### Community 46 - "EngineHandle"
Cohesion: 0.17
Nodes (5): controls_are_not_blocked_by_the_waiting_producer(), EngineHandle, FnOnce, Receiver, the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "install_card"
Cohesion: 0.19
Nodes (21): add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card(), Arc (+13 more)

### Community 48 - "Stems"
Cohesion: 0.05
Nodes (48): Model, Option, a_song_can_be_used_while_it_arrives(), cross_fade(), Length, Live, read_frames(), regions_are_made_from_the_playing_position_on() (+40 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.24
Nodes (18): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+10 more)

### Community 54 - "Tape"
Cohesion: 0.17
Nodes (21): a_reader_gets_what_is_written_after_it_once(), a_slow_reader_goes_on_from_the_newest(), nowhere_survives_the_tape(), read(), readers_do_not_disturb_each_other(), AtomicU64, Box, Default (+13 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.11
Nodes (24): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+16 more)

### Community 56 - "gui/mod.rs"
Cohesion: 0.13
Nodes (19): Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Arc, Context, CreationContext (+11 more)

### Community 57 - "sing.rs"
Cohesion: 0.21
Nodes (26): a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry(), fetch_range() (+18 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "LyricsDialog"
Cohesion: 0.17
Nodes (18): Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future, Into (+10 more)

### Community 60 - "Incoming"
Cohesion: 0.16
Nodes (14): Condvar, decode_into(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order(), End, Incoming, IncomingReader, Arc (+6 more)

### Community 61 - "String"
Cohesion: 0.12
Nodes (43): From, String, clean_line(), tail_text(), strip_ansi(), added_message(), fmt_time(), key_text() (+35 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.06
Nodes (72): Glyph, Mesh, Painter, blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total() (+64 more)

### Community 63 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

### Community 64 - "App.tsx"
Cohesion: 0.07
Nodes (34): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+26 more)

### Community 65 - ".update"
Cohesion: 0.10
Nodes (15): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+7 more)

### Community 66 - "pal"
Cohesion: 0.28
Nodes (28): RichText, beat_section(), change_translation(), cheers_section(), equalizer_section(), login_code_card(), lyric_font_section(), opening_the_login_page_also_copies_the_code() (+20 more)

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
Cohesion: 0.18
Nodes (8): ChunkSender, Producer, Arc, AtomicBool, Drop, JoinHandle, Mutex, Self

### Community 71 - "src/api.rs"
Cohesion: 0.17
Nodes (20): Install, Collection, Deps, FailedItem, HistoryEntry, Install, Me, NowPlaying (+12 more)

### Community 72 - "parse.rs"
Cohesion: 0.18
Nodes (40): album(), answer(), appended(), arr(), Artist, col(), collection(), collections_keep_what_opens_them() (+32 more)

### Community 73 - "Model"
Cohesion: 0.12
Nodes (14): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, SearchPage (+6 more)

### Community 74 - "Ytm"
Cohesion: 0.19
Nodes (12): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+4 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (11): env(), main(), modified(), npm(), Command, Option, Path, run() (+3 more)

### Community 76 - "LyricLine"
Cohesion: 0.17
Nodes (23): BytesStart, attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync() (+15 more)

### Community 77 - "engine.rs"
Cohesion: 0.12
Nodes (27): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), copy_planar(), EngineState, LoadedTrack, make_stretcher(), pitch_ratio() (+19 more)

### Community 78 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), every(), get(), is_visible(), load(), new_client_id() (+10 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.11
Nodes (42): Id, the_list_has_every_device_once_and_tells_them_apart(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button(), device() (+34 more)

### Community 82 - "matching.rs"
Cohesion: 0.27
Nodes (12): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Option (+4 more)

### Community 83 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 84 - "super"
Cohesion: 0.12
Nodes (28): Fn, T, Vec, shortlist(), Vec, search(), Option, Vec (+20 more)

### Community 85 - "Reactions"
Cohesion: 0.26
Nodes (8): cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec, VecDeque

### Community 86 - "parse_lrc"
Cohesion: 0.21
Nodes (12): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, escape(), parse() (+4 more)

### Community 87 - "genie.rs"
Cohesion: 0.32
Nodes (11): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Option, Vec (+3 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.32
Nodes (11): call(), found(), Instant, Option, PathBuf, Value, Vec, search() (+3 more)

### Community 89 - "Judge"
Cohesion: 0.06
Nodes (49): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+41 more)

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "beats.rs"
Cohesion: 0.20
Nodes (16): beat_loop(), beats_that_are_heard_soon_are_found_first(), Job, next_job(), Arc, Handle, HashMap, Option (+8 more)

### Community 92 - "files.rs"
Cohesion: 0.25
Nodes (20): all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), dir(), in_place(), installed() (+12 more)

### Community 93 - "microphone.rs"
Cohesion: 0.06
Nodes (41): DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, MicList, mono(), open_stream() (+33 more)

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "egui"
Cohesion: 0.12
Nodes (22): egui, paint(), Context, Rect, Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels() (+14 more)

### Community 96 - ".open_sink"
Cohesion: 0.38
Nodes (4): BufferSize, MixerDeviceSink, device_name(), Device

### Community 97 - "scoring.rs"
Cohesion: 0.05
Nodes (56): arc, BindGroup, mpsc, RenderPipeline, Sampler, card(), compliment(), counted() (+48 more)

### Community 99 - "download.rs"
Cohesion: 0.20
Nodes (18): AsyncFnOnce, get, router, an_interrupted_range_goes_on_where_it_stopped(), an_unreadable_file_ends_the_download(), check_cancelled(), download_audio(), download_from_any() (+10 more)

### Community 100 - "row"
Cohesion: 0.42
Nodes (6): HistoryPanel, row(), HistoryEntry, Option, Ui, View

### Community 101 - "Item"
Cohesion: 0.19
Nodes (11): deserialize, Item, request(), Option, Vec, search(), keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler (+3 more)

### Community 104 - "History"
Cohesion: 0.15
Nodes (10): FnOnce, Send, History, HistoryEntry, Option, PathBuf, SearchResult, Self (+2 more)

### Community 105 - "sing/worker.rs"
Cohesion: 0.07
Nodes (42): Complex32, Environment, SessionBuilder, a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model (+34 more)

### Community 108 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 110 - "Retry"
Cohesion: 0.33
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "control.rs"
Cohesion: 0.24
Nodes (5): Control, Self, Song, Shared, shift()

### Community 112 - "Analysis"
Cohesion: 0.33
Nodes (6): Analysis, Arrived, Option, Range, the_part_being_sung_is_analysed_as_soon_as_it_is_there(), Window

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 114 - "media.rs"
Cohesion: 0.12
Nodes (24): serialize, check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command(), check_and_publish() (+16 more)

### Community 115 - "PlayMode"
Cohesion: 0.19
Nodes (4): PlayMode, Into, Option, Self

### Community 117 - "Client"
Cohesion: 0.07
Nodes (35): BufReader, BufWriter, ChildStdin, ChildStdout, Spawn, a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker() (+27 more)

### Community 119 - "output.rs"
Cohesion: 0.15
Nodes (27): Backend, Candidate, device_list(), find_device(), init_audio(), init_null_audio(), Message, next_route() (+19 more)

### Community 120 - "beat_counter.rs"
Cohesion: 0.40
Nodes (9): paint(), Duration, Option, Rect, Song, Ui, View, show() (+1 more)

### Community 122 - "ranged"
Cohesion: 0.36
Nodes (9): HeaderMap, gated(), parse_total_from_content_range(), payload(), plain(), probe_only(), ranged(), Response (+1 more)

### Community 123 - "EngineSource"
Cohesion: 0.18
Nodes (12): ChannelCount, SampleRate, a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, Error, Iterator, Self (+4 more)

### Community 124 - "queue_row"
Cohesion: 0.38
Nodes (10): Requests, empty_queue(), queue_row(), Color32, Option, Ui, View, show() (+2 more)

### Community 125 - ".new"
Cohesion: 0.24
Nodes (7): detect_local_ip(), Arc, Default, Option, Self, TunnelState, UnboundedSender

### Community 129 - "search"
Cohesion: 0.48
Nodes (6): found(), line(), Option, Value, Vec, search()

## Knowledge Gaps
- **67 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+62 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `AudioHost`, `search`, `player_bar.rs`, `config.rs`, `media_session.rs`, `server.rs`, `Shared`, `installer/mod.rs`, `theme.rs`, `translation.rs`, `translate.rs`, `CancellationToken`, `queue.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `src/model.rs`, `Track`, `Query`, `Language`, `EngineHandle`, `install_card`, `Stems`, `stage.rs`, `gui/mod.rs`, `sing.rs`, `LyricsDialog`, `Incoming`, `.update`, `pal`, `AddDialog`, `src/api.rs`, `parse.rs`, `Model`, `Ytm`, `build.rs`, `LyricLine`, `engine.rs`, `browser.rs`, `sound_controls.rs`, `matching.rs`, `.load_lyrics`, `super`, `Reactions`, `parse_lrc`, `genie.rs`, `musixmatch.rs`, `decode_stream`, `beats.rs`, `microphone.rs`, `window.rs`, `egui`, `.open_sink`, `scoring.rs`, `download.rs`, `Item`, `History`, `sing/worker.rs`, `Retry`, `control.rs`, `BlockResampler`, `media.rs`, `PlayMode`, `Client`, `output.rs`, `EngineSource`, `queue_row`, `.new`?**
  _High betweenness centrality (0.468) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `scoring.rs`, `video.rs`, `config.rs`, `youtube.rs`, `installer/mod.rs`, `History`, `.open_video_streams`, `theme.rs`, `EngineHandle`, `microphone.rs`, `Client`, `.new`, `equalizer.rs`, `Reactions`, `queue.rs`, `String`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `engine.rs`, `EngineHandle`, `consumer.rs`, `output.rs`, `Tape`, `EngineSource`, `String`?**
  _High betweenness centrality (0.032) - this node is a cross-community bridge._
- **Are the 87 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 87 INFERRED edges - model-reasoned connections that need verification._
- **Are the 50 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 50 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _67 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.056025369978858354 - nodes in this community are weakly interconnected._