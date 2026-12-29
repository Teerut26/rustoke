# Graph Report - rustoke  (2026-12-29)

## Corpus Check
- 152 files · ~146,835 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3500 nodes · 9874 edges · 141 communities (123 shown, 18 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 676 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e5b1787e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- library.rs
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
- Shared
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
- Shared
- video.rs
- tests.rs
- youtube.rs
- install
- paths.rs
- .open_video_streams
- widgets.rs
- youtube/mod.rs
- src/model.rs
- gui/mod.rs
- LyricsDialog
- Incoming
- EngineHandle
- egui
- player.rs
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- Tape
- equalizer.rs
- .open_sink
- sing.rs
- proto.rs
- midi/mod.rs
- recommend.rs
- view.rs
- .paint
- karaoke.rs
- SearchTab.tsx
- .update
- heading
- devDependencies
- AddDialog
- compilerOptions
- output.rs
- String
- Value
- Model
- .spawn
- build.rs
- LyricLine
- engine.rs
- QrPanel
- sound_controls.rs
- rustoke-remote
- matching.rs
- Ytm
- json
- run_pipeline
- super
- genie.rs
- musixmatch.rs
- Judge
- decode_stream
- testing.rs
- files.rs
- microphone.rs
- window.rs
- midi/lyrics.rs
- Stage
- scoring.rs
- Stems
- .enqueue_with_limit
- History
- Producer
- run_login
- separation.rs
- youtube_auth/mod.rs
- sing/worker.rs
- .load_lyrics
- oauth.rs
- install
- Smf
- Retry
- render.rs
- layout
- BlockResampler
- media.rs
- Resampler
- Client
- ChildConn
- parse_lrc
- AudioHost
- emk.rs
- echo.rs
- browser.rs
- EngineSource
- pal
- blurred
- judge.rs
- Vec
- Reactions
- pitch.rs
- download.rs
- singing.rs
- .new
- client.rs
- search
- control.rs
- ranged
- Lyrics
- Language
- main.rs
- translation_cache.rs

## God Nodes (most connected - your core abstractions)
1. `pal()` - 100 edges
2. `text()` - 77 edges
3. `Value` - 73 edges
4. `Shared` - 72 edges
5. `Stems` - 65 edges
6. `Client` - 57 edges
7. `AddDialog` - 55 edges
8. `EngineHandle` - 45 edges
9. `heading()` - 41 edges
10. `saved_settings_path()` - 37 edges

## Surprising Connections (you probably didn't know these)
- `midi_sections_fit_and_say_what_was_found()` --calls--> `shown()`  [INFERRED]
  src/gui/settings_panel.rs → web/wasm/src/tests.rs
- `found()` --calls--> `shown()`  [INFERRED]
  src/lyrics/providers/musixmatch.rs → web/wasm/src/tests.rs
- `songs()` --references--> `Value`  [EXTRACTED]
  web/wasm/src/tests.rs → src/midi/emk.rs
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs
- `device_poll_and_refresh_against_mock()` --calls--> `post()`  [INFERRED]
  src/youtube_auth/mod.rs → web/wasm/src/browser.rs

## Import Cycles
- 1-file cycle: `src/beat/worker.rs -> src/beat/worker.rs`
- 1-file cycle: `src/state/midi.rs -> src/state/midi.rs`
- 2-file cycle: `src/gui/fade.rs -> src/gui/mod.rs -> src/gui/fade.rs`
- 2-file cycle: `src/config.rs -> src/state/translation.rs -> src/config.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 2-file cycle: `src/audio/consumer.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/lyrics/translation_cache.rs -> src/lyrics/translate.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 3-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/model.rs -> src/installer/sing.rs`
- 4-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/library.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/lyrics.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`

## Communities (141 total, 18 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (41): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+33 more)

### Community 1 - "Shared"
Cohesion: 0.05
Nodes (20): AsyncMutex, Semaphore, ThemeChoice, AtomicBool, AtomicUsize, CancellationToken, Deps, Future (+12 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.13
Nodes (33): Slider, a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi() (+25 more)

### Community 3 - "config.rs"
Cohesion: 0.06
Nodes (92): I, Config, defaults_are_sane(), env_value(), help_text(), load_equalizer_from(), load_lyric_font_from(), load_lyric_style_from() (+84 more)

### Community 4 - "media_session.rs"
Cohesion: 0.06
Nodes (54): MediaControlEvent, MediaControls, SeekDirection, EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), long_names_stay_inside_the_corner() (+46 more)

### Community 5 - "server.rs"
Cohesion: 0.15
Nodes (40): ApiError, Html, api_collection(), api_control(), api_install_cancel(), api_install_retry(), api_playlist(), api_queue() (+32 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.10
Nodes (20): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+12 more)

### Community 7 - "installer/mod.rs"
Cohesion: 0.20
Nodes (19): cancel(), finish_failed(), finish_success(), install_missing(), install_tool(), InstallDto, InstallState, InstallStatus (+11 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "grid.rs"
Cohesion: 0.06
Nodes (55): BTreeSet, Part, a_bar_cut_short_starts_a_new_one(), around(), beats_of(), best_bar(), centre(), count() (+47 more)

### Community 12 - "theme.rs"
Cohesion: 0.12
Nodes (22): FontDefinitions, FontFamily, begin_frame(), bold(), bold_family(), choice_sets_the_colours(), configure_fonts(), latin_font_precedes_icon_font() (+14 more)

### Community 14 - "Shared"
Cohesion: 0.12
Nodes (20): Entry, library_hint(), check_soundfont(), Midi, MidiStatus, real_songs_go_from_the_folder_to_ready(), result_of(), Arc (+12 more)

### Community 17 - "translate.rs"
Cohesion: 0.20
Nodes (22): Answer, answers_are_matched_line_by_line(), ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small(), by_source(), live_korean_lines_of_an_english_song() (+14 more)

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (24): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+16 more)

### Community 25 - "CancellationToken"
Cohesion: 0.17
Nodes (17): backoff(), fetch_segment(), or_cancelled(), probe_stream(), RangePart, read_body(), AtomicU64, CancellationToken (+9 more)

### Community 26 - "queue.rs"
Cohesion: 0.20
Nodes (21): announces_the_song_that_will_really_play(), failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), is_prep_turn(), next_ready_song_is_on_stage_as_soon_as_the_last_one_ends(), owner_order(), pick_candidate() (+13 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (32): E, ExitStatus, IntoIterator, InstallError, Self, Download, extract_archive(), failed() (+24 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (11): load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU32, AtomicU64, EqGains, Mutex (+3 more)

### Community 33 - "Shared"
Cohesion: 0.19
Nodes (9): Phase, Arc, CancellationToken, Innertube, Option, Self, Shared, State (+1 more)

### Community 34 - "video.rs"
Cohesion: 0.06
Nodes (52): FrameWaker, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture (+44 more)

### Community 35 - "tests.rs"
Cohesion: 0.14
Nodes (27): a_full_quota_disables_results(), a_playable_song_shows_how_much_of_its_vocal_is_removed(), a_removed_library_falls_back_to_karaoke(), added_songs_can_be_added_again(), an_opened_album_hides_the_results_behind_it(), download_status_shows_progress_and_time(), further_pages_skip_songs_already_listed(), links_are_not_searched_in_the_midi_library() (+19 more)

### Community 36 - "youtube.rs"
Cohesion: 0.15
Nodes (20): karaoke_query(), live_karaoke_lists_songs_that_load(), live_refused_sessions_are_replaced(), pick_song(), result(), Arc, CancellationToken, Innertube (+12 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.22
Nodes (18): app_data_dir(), env_dir(), exe(), managed_cloudflared_path(), managed_ffmpeg_path(), program_available(), resolve_cloudflared(), resolve_ffmpeg() (+10 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.18
Nodes (18): mpsc, SongVideo, a_song_cut_off_while_playing_is_downloaded_again(), director_loop(), NotStarted, Arc, From, Future (+10 more)

### Community 40 - "widgets.rs"
Cohesion: 0.11
Nodes (41): PointerButton, RichText, alpha(), badge(), centered_label(), centered_row(), choice_btn(), Field (+33 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (28): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_youtube_url(), live_playlist_lists_songs(), live_search_resolve_and_download_audio() (+20 more)

### Community 42 - "src/model.rs"
Cohesion: 0.08
Nodes (18): Collection, LyricWord, Playlist, PlayMode, Arc, Instant, Into, Option (+10 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.12
Nodes (23): Fade, fades_in_once_per_page(), Option, HistoryPanel, Option, Page, repaint_delay(), Requests (+15 more)

### Community 44 - "LyricsDialog"
Cohesion: 0.09
Nodes (37): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+29 more)

### Community 45 - "Incoming"
Cohesion: 0.16
Nodes (14): Condvar, decode_into(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order(), End, Incoming, IncomingReader, Arc (+6 more)

### Community 46 - "EngineHandle"
Cohesion: 0.15
Nodes (6): EngineHandle, Arc, FnOnce, Receiver, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "egui"
Cohesion: 0.12
Nodes (31): egui, paint(), Context, Rect, add_here(), install_card(), missing_dependencies(), next_song() (+23 more)

### Community 48 - "player.rs"
Cohesion: 0.15
Nodes (17): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+9 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.21
Nodes (19): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+11 more)

### Community 54 - "Tape"
Cohesion: 0.17
Nodes (21): a_reader_gets_what_is_written_after_it_once(), a_slow_reader_goes_on_from_the_newest(), nowhere_survives_the_tape(), read(), readers_do_not_disturb_each_other(), AtomicU64, Box, Default (+13 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.11
Nodes (24): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+16 more)

### Community 56 - ".open_sink"
Cohesion: 0.38
Nodes (4): BufferSize, MixerDeviceSink, device_name(), Device

### Community 57 - "sing.rs"
Cohesion: 0.21
Nodes (26): a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry(), fetch_range() (+18 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "midi/mod.rs"
Cohesion: 0.18
Nodes (24): a_damaged_file_is_an_error_and_never_a_panic(), check_real(), emk_and_ncn_read_alike(), MidiSong, names(), names_fall_back_to_the_info_and_then_the_file(), read(), read_file() (+16 more)

### Community 60 - "recommend.rs"
Cohesion: 0.09
Nodes (46): Action, both_layouts_fit_and_their_buttons_work(), click(), empty_note(), frame(), page(), pages_move_on_and_start_over(), RecommendPanel (+38 more)

### Community 61 - "view.rs"
Cohesion: 0.11
Nodes (42): added_message(), artist_text(), fmt_time(), key_text(), link_kind(), LinkKind, looks_like_url(), mode_hint() (+34 more)

### Community 62 - ".paint"
Cohesion: 0.16
Nodes (22): Mesh, Painter, full_uv(), Bezier, count_levels(), lerp(), Letter, letter_lift() (+14 more)

### Community 63 - "karaoke.rs"
Cohesion: 0.20
Nodes (22): Glyph, blocks(), breaks_cover_the_intro_marked_silences_and_long_gaps(), dots_count_down_to_the_first_line_and_after_breaks(), every_letter_gets_its_own_glyphs(), every_style_draws_the_whole_song(), is_letter(), is_mark() (+14 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.06
Nodes (36): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+28 more)

### Community 65 - ".update"
Cohesion: 0.10
Nodes (14): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+6 more)

### Community 66 - "heading"
Cohesion: 0.14
Nodes (42): beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group, group_tabs() (+34 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.07
Nodes (51): a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), library(), list_height(), Listing (+43 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "output.rs"
Cohesion: 0.15
Nodes (27): Backend, Candidate, device_list(), find_device(), init_audio(), init_null_audio(), Message, next_route() (+19 more)

### Community 71 - "String"
Cohesion: 0.15
Nodes (27): Install, From, String, clean_line(), tail_text(), strip_ansi(), Collection, Deps (+19 more)

### Community 72 - "Value"
Cohesion: 0.16
Nodes (45): Value, is_valid_video_id(), a_radio_lists_its_songs_only(), album(), answer(), appended(), arr(), Artist (+37 more)

### Community 73 - "Model"
Cohesion: 0.10
Nodes (15): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, Recommend (+7 more)

### Community 74 - ".spawn"
Cohesion: 0.23
Nodes (8): Spawn, Ep, Box, Option, OsString, Self, spawn_child(), threads()

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (11): env(), main(), modified(), npm(), Command, Option, Path, run() (+3 more)

### Community 76 - "LyricLine"
Cohesion: 0.13
Nodes (30): BytesStart, found(), line(), Found, Option, Query, Vec, search() (+22 more)

### Community 77 - "engine.rs"
Cohesion: 0.11
Nodes (27): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), EngineState, LoadedTrack, make_stretcher() (+19 more)

### Community 78 - "QrPanel"
Cohesion: 0.19
Nodes (15): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Rect (+7 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.12
Nodes (41): the_list_has_every_device_once_and_tells_them_apart(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button(), device(), device_list() (+33 more)

### Community 82 - "matching.rs"
Cohesion: 0.19
Nodes (17): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+9 more)

### Community 83 - "Ytm"
Cohesion: 0.23
Nodes (10): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+2 more)

### Community 84 - "json"
Cohesion: 0.14
Nodes (22): Found, Query, Vec, search(), json(), names(), RequestBuilder, string() (+14 more)

### Community 85 - "run_pipeline"
Cohesion: 0.20
Nodes (20): AcquireError, AsRef, P, acquire(), check_cancelled(), fmt_dur(), fmt_size(), prepare_song() (+12 more)

### Community 86 - "super"
Cohesion: 0.21
Nodes (17): RangeInclusive, controls(), percent(), Context, Id, Ui, View, sample() (+9 more)

### Community 87 - "genie.rs"
Cohesion: 0.25
Nodes (13): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option (+5 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.26
Nodes (12): call(), found(), Found, Instant, Option, PathBuf, Query, Vec (+4 more)

### Community 89 - "Judge"
Cohesion: 0.17
Nodes (9): Judge, real_songs_score_against_their_guide_melody(), Iterator, Self, Tally, tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score(), Outcome (+1 more)

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "testing.rs"
Cohesion: 0.16
Nodes (14): chunk(), flat(), pack(), Parts, Arc, Drop, Path, PathBuf (+6 more)

### Community 92 - "files.rs"
Cohesion: 0.26
Nodes (19): all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), in_place(), installed(), model_path() (+11 more)

### Community 93 - "microphone.rs"
Cohesion: 0.05
Nodes (53): deserialize, DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, MicDevice, MicList (+45 more)

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "midi/lyrics.rs"
Cohesion: 0.13
Nodes (22): a_letter_is_sung_until_its_time(), a_line_starts_when_the_file_says(), blank_lines_and_outer_spaces_take_their_times_along(), decode_cp874(), is_mark(), lead_in(), Letter, letter_times() (+14 more)

### Community 96 - "Stage"
Cohesion: 0.22
Nodes (10): Block, percent(), Option, Ui, Vec, scroll_secs(), show(), Stage (+2 more)

### Community 97 - "scoring.rs"
Cohesion: 0.05
Nodes (55): arc, BindGroup, RenderPipeline, Sampler, card(), compliment(), counted(), counts_up_to_the_points() (+47 more)

### Community 98 - "Stems"
Cohesion: 0.08
Nodes (33): Model, Option, a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_song_can_be_used_while_it_arrives(), cross_fade(), Guide, Length, Live (+25 more)

### Community 99 - ".enqueue_with_limit"
Cohesion: 0.36
Nodes (5): clip_or(), Arc, SearchResult, Self, Shared

### Community 100 - "History"
Cohesion: 0.15
Nodes (10): FnOnce, Send, History, HistoryEntry, Option, PathBuf, SearchResult, Self (+2 more)

### Community 101 - "Producer"
Cohesion: 0.31
Nodes (8): ChunkSender, Producer, producer_loop(), AtomicBool, Drop, JoinHandle, Mutex, Option

### Community 102 - "run_login"
Cohesion: 0.23
Nodes (15): OAuth2Tokens, load_initial_state(), Shared, run_login(), legacy_cookies_path(), load_tokens(), now_unix(), remove_auth_files() (+7 more)

### Community 103 - "separation.rs"
Cohesion: 0.20
Nodes (16): ordering, failed(), Job, next_job(), Arc, Handle, Model, Option (+8 more)

### Community 104 - "youtube_auth/mod.rs"
Cohesion: 0.16
Nodes (14): AxumState, IntoResponse, post, SessionOptions, mock_token(), MockState, old_tokens_file_without_client_fields_still_loads(), AtomicUsize (+6 more)

### Community 105 - "sing/worker.rs"
Cohesion: 0.05
Nodes (59): Complex32, Environment, SessionBuilder, a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model (+51 more)

### Community 106 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 107 - "oauth.rs"
Cohesion: 0.26
Nodes (14): OAuth2ClientID, device_poll_and_refresh_against_mock(), live_request_device_code(), describe_oauth_error(), DeviceCode, poll_device_token(), refresh_access_token(), RefreshFailure (+6 more)

### Community 108 - "install"
Cohesion: 0.20
Nodes (9): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared, find_file(), Option, Path (+1 more)

### Community 109 - "Smf"
Cohesion: 0.15
Nodes (18): Option, take(), a_track_that_claims_too_much_is_played_to_its_end(), byte(), Chunks, Event, length(), Option (+10 more)

### Community 110 - "Retry"
Cohesion: 0.33
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.18
Nodes (21): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), refuses_a_song_of_hours(), render() (+13 more)

### Community 112 - "layout"
Cohesion: 0.20
Nodes (11): a_translation_makes_room_under_its_line(), filled_mesh(), galley_key(), Laid, layout(), Arc, Fn, FontId (+3 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 114 - "media.rs"
Cohesion: 0.12
Nodes (24): serialize, check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command(), check_and_publish() (+16 more)

### Community 115 - "Resampler"
Cohesion: 0.36
Nodes (5): keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler, Iterator, Self, Vec

### Community 116 - "Client"
Cohesion: 0.33
Nodes (6): Client, Conn, Model, Send, probe_open_range(), Started

### Community 117 - "ChildConn"
Cohesion: 0.13
Nodes (14): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+6 more)

### Community 118 - "parse_lrc"
Cohesion: 0.18
Nodes (14): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, escape(), parse() (+6 more)

### Community 119 - "AudioHost"
Cohesion: 0.21
Nodes (9): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, init_device_audio(), live_switching_between_devices(), locked(), Mutex, Receiver (+1 more)

### Community 120 - "emk.rs"
Cohesion: 0.23
Nodes (9): directory(), Info, Pack, Option, Range, Self, Vec, the_melody_is_on_channel_9_unless_said_otherwise() (+1 more)

### Community 121 - "echo.rs"
Cohesion: 0.21
Nodes (12): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+4 more)

### Community 122 - "browser.rs"
Cohesion: 0.22
Nodes (17): RequestInit, after(), confirm(), every(), get(), is_visible(), load(), new_client_id() (+9 more)

### Community 123 - "EngineSource"
Cohesion: 0.18
Nodes (12): ChannelCount, SampleRate, a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, Error, Iterator, Self (+4 more)

### Community 124 - "pal"
Cohesion: 0.15
Nodes (30): Ui, row(), HistoryEntry, Ui, View, candidate_row(), Ui, empty_queue() (+22 more)

### Community 125 - "blurred"
Cohesion: 0.24
Nodes (12): blurred(), Entry, gaussian(), gaussian_spreads_evenly_and_keeps_the_total(), render(), ColorImage, Context, Galley (+4 more)

### Community 126 - "judge.rs"
Cohesion: 0.34
Nodes (12): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), melody(), Moment, points(), Fn (+4 more)

### Community 127 - "Vec"
Cohesion: 0.23
Nodes (9): band(), leftover(), level(), Noise, power(), room(), Spectrum, Vec (+1 more)

### Community 128 - "Reactions"
Cohesion: 0.17
Nodes (10): clean_name(), cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec (+2 more)

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (8): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 130 - "download.rs"
Cohesion: 0.20
Nodes (18): AsyncFnOnce, get, router, an_interrupted_range_goes_on_where_it_stopped(), an_unreadable_file_ends_the_download(), check_cancelled(), download_audio(), download_from_any() (+10 more)

### Community 131 - "singing.rs"
Cohesion: 0.52
Nodes (6): paint(), Rect, Ui, View, show(), stays_inside_the_corner()

### Community 132 - ".new"
Cohesion: 0.24
Nodes (7): detect_local_ip(), Arc, Default, Option, Self, TunnelState, UnboundedSender

### Community 133 - "client.rs"
Cohesion: 0.29
Nodes (7): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Fake, run(), client(), Self

### Community 134 - "search"
Cohesion: 0.33
Nodes (6): Found, Option, Query, Vec, search(), unpack()

### Community 136 - "control.rs"
Cohesion: 0.22
Nodes (5): Control, Self, Song, Shared, shift()

### Community 137 - "ranged"
Cohesion: 0.36
Nodes (9): HeaderMap, gated(), parse_total_from_content_range(), payload(), plain(), probe_only(), ranged(), Response (+1 more)

### Community 141 - "Lyrics"
Cohesion: 0.21
Nodes (15): Lyrics, a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option (+7 more)

### Community 142 - "Language"
Cohesion: 0.23
Nodes (9): ask(), ask_blocking(), is_han(), is_hangul(), is_kana(), Language, read_answer(), Option (+1 more)

### Community 145 - "main.rs"
Cohesion: 0.30
Nodes (11): exit, bind_port(), main(), print_headless_info(), Arc, Shared, TcpListener, UnboundedReceiver (+3 more)

### Community 146 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

## Knowledge Gaps
- **69 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+64 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `media_session.rs`, `server.rs`, `installer/mod.rs`, `theme.rs`, `Shared`, `translate.rs`, `CancellationToken`, `queue.rs`, `process.rs`, `SnapshotShared`, `Shared`, `video.rs`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `src/model.rs`, `gui/mod.rs`, `LyricsDialog`, `Incoming`, `EngineHandle`, `player.rs`, `stage.rs`, `.open_sink`, `sing.rs`, `midi/mod.rs`, `recommend.rs`, `view.rs`, `.update`, `heading`, `AddDialog`, `output.rs`, `Value`, `Model`, `.spawn`, `build.rs`, `LyricLine`, `QrPanel`, `sound_controls.rs`, `matching.rs`, `Ytm`, `json`, `run_pipeline`, `genie.rs`, `musixmatch.rs`, `decode_stream`, `testing.rs`, `microphone.rs`, `window.rs`, `midi/lyrics.rs`, `scoring.rs`, `Stems`, `.enqueue_with_limit`, `History`, `run_login`, `separation.rs`, `youtube_auth/mod.rs`, `sing/worker.rs`, `.load_lyrics`, `oauth.rs`, `Smf`, `Retry`, `render.rs`, `BlockResampler`, `media.rs`, `Client`, `ChildConn`, `parse_lrc`, `AudioHost`, `emk.rs`, `browser.rs`, `EngineSource`, `pal`, `Reactions`, `download.rs`, `.new`, `client.rs`, `search`, `control.rs`, `Lyrics`, `Language`, `main.rs`?**
  _High betweenness centrality (0.517) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `Reactions`, `scoring.rs`, `video.rs`, `config.rs`, `History`, `.new`, `youtube.rs`, `installer/mod.rs`, `String`, `.open_video_streams`, `AddDialog`, `theme.rs`, `EngineHandle`, `Shared`, `Client`, `equalizer.rs`, `queue.rs`, `microphone.rs`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `Producer`, `output.rs`, `String`, `EngineHandle`, `consumer.rs`, `Tape`, `EngineSource`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Are the 96 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 96 INFERRED edges - model-reasoned connections that need verification._
- **Are the 61 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 61 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _69 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12313725490196079 - nodes in this community are weakly interconnected._