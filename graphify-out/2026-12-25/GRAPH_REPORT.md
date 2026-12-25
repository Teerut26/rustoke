# Graph Report - rustoke  (2026-12-25)

## Corpus Check
- 134 files · ~111,876 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 2752 nodes · 7515 edges · 127 communities (106 shown, 21 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 520 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `11e145c3`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- output.rs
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
- install_card
- Stems
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- Tape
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
- run_pipeline
- rustoke-remote
- matching.rs
- ChildConn
- super
- Reactions
- parse_lrc
- genie.rs
- musixmatch.rs
- judge.rs
- decode_stream
- Mic
- files.rs
- search
- window.rs
- egui
- Config
- .spawn
- separation.rs
- GuiQueueItem
- row
- Client
- score.rs
- media.rs
- VideoPlayer
- Judge
- streams.rs
- .load_lyrics
- install
- read_settings
- LyricFont
- control.rs
- ThemeChoice
- TempDir
- search
- echo.rs
- EngineSource
- .decode
- pitch.rs
- .enqueue_with_limit
- Session
- Resampler
- VideoQuality
- sine
- clean_name
- YuvFrame
- .set_frame_waker

## God Nodes (most connected - your core abstractions)
1. `pal()` - 77 edges
2. `Stems` - 61 edges
3. `text()` - 59 edges
4. `Shared` - 58 edges
5. `Client` - 57 edges
6. `EngineHandle` - 45 edges
7. `AddDialog` - 45 edges
8. `heading()` - 33 edges
9. `SnapshotShared` - 32 edges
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

## Communities (127 total, 21 thin omitted)

### Community 0 - "output.rs"
Cohesion: 0.16
Nodes (16): BufferSize, MixerDeviceSink, AudioHost, init_audio(), init_device_audio(), init_null_audio(), NullOutput, open_sink() (+8 more)

### Community 1 - "Shared"
Cohesion: 0.06
Nodes (26): AsyncMutex, Notify, Semaphore, detect_local_ip(), Arc, AtomicBool, AtomicUsize, CancellationToken (+18 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.25
Nodes (19): Slider, column(), control_row(), cuts_vocals(), gain_slider(), FnOnce, Option, R (+11 more)

### Community 3 - "config.rs"
Cohesion: 0.16
Nodes (29): load_saved_beat_counter_off(), load_saved_reactions_off(), load_saved_scoring_off(), load_saved_translation(), load_saved_use_lan_link(), load_saved_video_quality(), load_translation_from(), Model (+21 more)

### Community 4 - "media_session.rs"
Cohesion: 0.06
Nodes (54): MediaControlEvent, MediaControls, SeekDirection, EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), long_names_stay_inside_the_corner() (+46 more)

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
Cohesion: 0.14
Nodes (25): FontDefinitions, FontFamily, alpha(), begin_frame(), bold(), bold_family(), choice_sets_the_colours_and_the_stage_stays_dark(), configure_fonts() (+17 more)

### Community 14 - "sing/worker.rs"
Cohesion: 0.07
Nodes (42): Complex32, Environment, SessionBuilder, a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model (+34 more)

### Community 17 - "translate.rs"
Cohesion: 0.07
Nodes (57): Lines, Answer, answers_are_matched_line_by_line(), ask(), ask_blocking(), ask_google(), ask_unison(), batches() (+49 more)

### Community 22 - "consumer.rs"
Cohesion: 0.18
Nodes (20): ordering, assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill() (+12 more)

### Community 25 - "download.rs"
Cohesion: 0.11
Nodes (41): get, HeaderMap, router, an_interrupted_range_goes_on_where_it_stopped(), backoff(), check_cancelled(), download_audio(), download_from_any() (+33 more)

### Community 26 - "queue.rs"
Cohesion: 0.20
Nodes (21): announces_the_song_that_will_really_play(), failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), is_prep_turn(), next_ready_song_is_on_stage_as_soon_as_the_last_one_ends(), owner_order(), pick_candidate() (+13 more)

### Community 27 - "process.rs"
Cohesion: 0.14
Nodes (28): E, ExitStatus, IntoIterator, InstallError, Self, Download, extract_archive(), failed() (+20 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.14
Nodes (10): AtomicU32, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU64, Mutex, Option (+2 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (54): AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code() (+46 more)

### Community 34 - "video.rs"
Cohesion: 0.14
Nodes (16): broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, OpeningVideo, Picture, Child, ColorImage, Drop (+8 more)

### Community 35 - "tests.rs"
Cohesion: 0.24
Nodes (12): a_full_quota_disables_results(), a_playable_song_shows_how_much_of_its_vocal_is_removed(), added_songs_can_be_added_again(), an_opened_album_hides_the_results_behind_it(), download_status_shows_progress_and_time(), further_pages_skip_songs_already_listed(), missing_tools_are_reported(), model() (+4 more)

### Community 36 - "youtube.rs"
Cohesion: 0.10
Nodes (28): SearchKind, karaoke_query(), live_karaoke_lists_songs_that_load(), live_refused_sessions_are_replaced(), pick_song(), result(), Arc, CancellationToken (+20 more)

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
Nodes (39): PointerButton, RichText, badge(), centered_block(), centered_label(), centered_row(), Field, fixed_label() (+31 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (28): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+20 more)

### Community 42 - "src/model.rs"
Cohesion: 0.06
Nodes (25): Collection, LyricWord, Playlist, PlayMode, Arc, Instant, Into, Option (+17 more)

### Community 43 - "Track"
Cohesion: 0.06
Nodes (45): BTreeSet, Analysis, Arrived, Beat, Beats, Mono, Now, Arc (+37 more)

### Community 44 - "Query"
Cohesion: 0.17
Nodes (19): Query, best(), candidate(), credit_lines_are_dropped(), drop_credits(), fetch_lyrics(), Found, gather() (+11 more)

### Community 45 - "player.rs"
Cohesion: 0.15
Nodes (18): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+10 more)

### Community 46 - "EngineHandle"
Cohesion: 0.15
Nodes (5): EngineHandle, Arc, FnOnce, Receiver, the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "install_card"
Cohesion: 0.19
Nodes (21): add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card(), Arc (+13 more)

### Community 48 - "Stems"
Cohesion: 0.05
Nodes (52): sample(), Model, Option, a_song_can_be_used_while_it_arrives(), cross_fade(), Length, Live, read_frames() (+44 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.20
Nodes (19): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+11 more)

### Community 54 - "Tape"
Cohesion: 0.17
Nodes (20): a_reader_gets_what_is_written_after_it_once(), a_slow_reader_goes_on_from_the_newest(), nowhere_survives_the_tape(), read(), readers_do_not_disturb_each_other(), AtomicU64, Box, Default (+12 more)

### Community 55 - "YuvPicture"
Cohesion: 0.19
Nodes (15): BindGroup, RenderPipeline, Sampler, converts_bt709_colours(), first_pixel(), render_state(), Drop, Option (+7 more)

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
Cohesion: 0.19
Nodes (16): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+8 more)

### Community 60 - "Incoming"
Cohesion: 0.13
Nodes (17): AsyncFnOnce, Condvar, an_unreadable_file_ends_the_download(), decode_into(), receive(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order(), End (+9 more)

### Community 61 - "String"
Cohesion: 0.12
Nodes (43): From, String, clean_line(), tail_text(), strip_ansi(), added_message(), fmt_time(), key_text() (+35 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.06
Nodes (72): Glyph, Mesh, Painter, blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total() (+64 more)

### Community 63 - "text"
Cohesion: 0.24
Nodes (14): Button, Option, Ui, candidate_row(), Ui, choice_btn(), divider(), Into (+6 more)

### Community 64 - "App.tsx"
Cohesion: 0.07
Nodes (34): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+26 more)

### Community 65 - ".update"
Cohesion: 0.10
Nodes (15): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+7 more)

### Community 66 - "pal"
Cohesion: 0.36
Nodes (20): beat_section(), change_translation(), cheers_section(), login_code_card(), lyric_font_section(), opening_the_login_page_also_copies_the_code(), queue_limit_section(), Option (+12 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.09
Nodes (38): a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), Msg, pages_of_an_older_search_are_dropped(), Arc (+30 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "Producer"
Cohesion: 0.31
Nodes (8): ChunkSender, Producer, producer_loop(), AtomicBool, Drop, JoinHandle, Mutex, Option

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
Cohesion: 0.11
Nodes (27): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), EngineState, LoadedTrack, make_stretcher() (+19 more)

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

### Community 89 - "judge.rs"
Cohesion: 0.19
Nodes (19): band(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), level(), melody(), Noise, points() (+11 more)

### Community 90 - "decode_stream"
Cohesion: 0.25
Nodes (15): Fft, any_channel_count_becomes_stereo(), decode_stream(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), push_stereo(), resampling_in_pieces_keeps_the_pitch_length_and_timing(), FnMut (+7 more)

### Community 91 - "Mic"
Cohesion: 0.14
Nodes (17): DeviceDescription, built_in_likeness(), find_device(), Mic, mono(), open_stream(), Arc, Device (+9 more)

### Community 92 - "files.rs"
Cohesion: 0.16
Nodes (27): all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), dir(), in_place(), installed() (+19 more)

### Community 93 - "search"
Cohesion: 0.43
Nodes (6): deserialize, Item, request(), Option, Vec, search()

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "egui"
Cohesion: 0.12
Nodes (22): egui, paint(), Context, Rect, Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels() (+14 more)

### Community 96 - "Config"
Cohesion: 0.18
Nodes (11): I, Config, defaults_are_sane(), env_value(), help_text(), parse_headless_no_tunnel(), parse_port(), parse_port_flag() (+3 more)

### Community 97 - ".spawn"
Cohesion: 0.23
Nodes (8): Spawn, Ep, Box, Option, OsString, Self, spawn_child(), threads()

### Community 98 - "separation.rs"
Cohesion: 0.22
Nodes (15): failed(), Job, next_job(), Arc, Handle, Model, Option, Self (+7 more)

### Community 99 - "GuiQueueItem"
Cohesion: 0.27
Nodes (14): Requests, empty_queue(), queue_row(), Color32, Option, Ui, View, show() (+6 more)

### Community 100 - "row"
Cohesion: 0.36
Nodes (7): HistoryPanel, row(), HistoryEntry, Option, Ui, View, artist_or_default()

### Community 101 - "Client"
Cohesion: 0.22
Nodes (11): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Client, Conn, Fake, Model, Send (+3 more)

### Community 102 - "score.rs"
Cohesion: 0.16
Nodes (18): arc, card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps(), icons_have_glyphs(), is_animating() (+10 more)

### Community 103 - "media.rs"
Cohesion: 0.36
Nodes (7): serialize, check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command()

### Community 104 - "VideoPlayer"
Cohesion: 0.17
Nodes (13): FrameWaker, live_video_opens_and_follows_seeks(), PlayerCtl, Arc, AtomicBool, JoinHandle, Mutex, OnceLock (+5 more)

### Community 105 - "Judge"
Cohesion: 0.21
Nodes (6): Judge, Iterator, Self, Tally, too_little_singing_gives_no_score(), Outcome

### Community 106 - "streams.rs"
Cohesion: 0.26
Nodes (15): live_video_stream_follows_quality(), is_decodable(), probe_open_range(), resolve_audio_stream(), resolve_song_stream(), resolve_video_streams_from_response(), resolve_video_streams_skipping(), Innertube (+7 more)

### Community 107 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 108 - "install"
Cohesion: 0.20
Nodes (9): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared, find_file(), Option, Path (+1 more)

### Community 109 - "read_settings"
Cohesion: 0.50
Nodes (8): load_queue_limit_from(), load_separation_model_from(), load_use_lan_link_from(), load_video_quality_from(), read_settings(), Option, Path, SavedSettings

### Community 110 - "LyricFont"
Cohesion: 0.33
Nodes (3): load_lyric_font_from(), load_saved_lyric_font(), LyricFont

### Community 111 - "control.rs"
Cohesion: 0.24
Nodes (5): Control, Self, Song, Shared, shift()

### Community 112 - "ThemeChoice"
Cohesion: 0.33
Nodes (3): load_saved_theme(), load_theme_from(), ThemeChoice

### Community 113 - "TempDir"
Cohesion: 0.38
Nodes (4): Drop, PathBuf, Self, TempDir

### Community 114 - "search"
Cohesion: 0.48
Nodes (6): found(), line(), Option, Value, Vec, search()

### Community 115 - "echo.rs"
Cohesion: 0.21
Nodes (12): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+4 more)

### Community 116 - "EngineSource"
Cohesion: 0.23
Nodes (7): ChannelCount, SampleRate, EngineSource, Duration, Iterator, Option, Vec

### Community 117 - ".decode"
Cohesion: 0.20
Nodes (9): CodecParameters, OpusDecoder, Packet, Codec, failed(), Box, Display, Option (+1 more)

### Community 118 - "pitch.rs"
Cohesion: 0.27
Nodes (7): finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 119 - ".enqueue_with_limit"
Cohesion: 0.36
Nodes (5): clip_or(), Arc, SearchResult, Self, Shared

### Community 120 - "Session"
Cohesion: 0.35
Nodes (3): ActiveDecoder, Instant, Session

### Community 121 - "Resampler"
Cohesion: 0.36
Nodes (5): keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler, Iterator, Self, Vec

### Community 123 - "sine"
Cohesion: 0.50
Nodes (4): StereoFrame, Vec, sine(), the_source_never_ends_and_plays_what_is_loaded()

### Community 126 - ".set_frame_waker"
Cohesion: 0.50
Nodes (3): Fn, Send, Sync

## Knowledge Gaps
- **67 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+62 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `output.rs`, `Shared`, `player_bar.rs`, `config.rs`, `media_session.rs`, `server.rs`, `installer/mod.rs`, `sing/worker.rs`, `translate.rs`, `download.rs`, `queue.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `src/model.rs`, `Track`, `Query`, `player.rs`, `EngineHandle`, `install_card`, `Stems`, `stage.rs`, `gui/mod.rs`, `sing.rs`, `LyricsDialog`, `Incoming`, `text`, `.update`, `pal`, `AddDialog`, `src/api.rs`, `parse.rs`, `Model`, `Ytm`, `build.rs`, `LyricLine`, `engine.rs`, `browser.rs`, `run_pipeline`, `matching.rs`, `ChildConn`, `super`, `Reactions`, `parse_lrc`, `genie.rs`, `musixmatch.rs`, `decode_stream`, `Mic`, `search`, `window.rs`, `egui`, `Config`, `.spawn`, `separation.rs`, `GuiQueueItem`, `Client`, `score.rs`, `media.rs`, `VideoPlayer`, `streams.rs`, `.load_lyrics`, `read_settings`, `LyricFont`, `control.rs`, `ThemeChoice`, `search`, `.decode`, `.enqueue_with_limit`, `Session`, `VideoQuality`, `clean_name`?**
  _High betweenness centrality (0.488) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `EngineHandle` to `output.rs`, `Shared`, `video.rs`, `Producer`, `.open_video_streams`, `VideoPlayer`, `engine.rs`, `Stems`, `consumer.rs`, `Session`, `SnapshotShared`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `Producer`, `EngineHandle`, `EngineSource`, `consumer.rs`, `Tape`, `String`?**
  _High betweenness centrality (0.027) - this node is a cross-community bridge._
- **Are the 74 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 74 INFERRED edges - model-reasoned connections that need verification._
- **Are the 44 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 44 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _67 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.05990338164251208 - nodes in this community are weakly interconnected._