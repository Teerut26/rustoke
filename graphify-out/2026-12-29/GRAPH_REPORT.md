# Graph Report - rustoke  (2026-12-29)

## Corpus Check
- 152 files · ~146,686 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3495 nodes · 9842 edges · 156 communities (136 shown, 20 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 674 edges (avg confidence: 0.85)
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
- super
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
- youtube_auth/mod.rs
- VideoPlayer
- tests.rs
- youtube.rs
- install
- paths.rs
- .open_video_streams
- widgets.rs
- youtube/mod.rs
- Lyrics
- gui/mod.rs
- LyricsDialog
- Incoming
- EngineHandle
- install_card
- player.rs
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- Tape
- equalizer.rs
- output.rs
- sing.rs
- proto.rs
- midi/mod.rs
- recommend.rs
- view.rs
- karaoke.rs
- Path
- SearchTab.tsx
- .update
- text
- devDependencies
- AddDialog
- compilerOptions
- Switcher
- String
- Value
- Model
- Client
- build.rs
- LyricLine
- engine.rs
- QrPanel
- sound_controls.rs
- rustoke-remote
- matching.rs
- Ytm
- shortlist
- run_pipeline
- Track
- genie.rs
- musixmatch.rs
- real_songs_score_against_their_guide_melody
- decode_stream
- testing.rs
- files.rs
- microphone.rs
- window.rs
- midi/lyrics.rs
- beat/worker.rs
- scoring.rs
- stems.rs
- .enqueue_with_limit
- LyricStyle
- Producer
- Config
- separation.rs
- video.rs
- sing/worker.rs
- .load_lyrics
- row
- install
- Smf
- Retry
- render.rs
- beats.rs
- BlockResampler
- tunnel.rs
- Resampler
- VideoQuality
- ChildConn
- parse_lrc
- AudioHost
- emk.rs
- echo.rs
- browser.rs
- EngineSource
- pal
- Stems
- Judge
- score.rs
- Reactions
- pitch.rs
- download.rs
- singing.rs
- YuvPicture
- Analysis
- media.rs
- beat_counter.rs
- control.rs
- ranged
- search
- deps.rs
- ThemeChoice
- translation.rs
- Language
- egui
- PlayMode
- main.rs
- translation_cache.rs
- Session
- .store
- Item
- LyricFont
- TranslationSetting
- YuvFrame
- result_of
- .search_midi
- sing/mod.rs

## God Nodes (most connected - your core abstractions)
1. `pal()` - 99 edges
2. `text()` - 76 edges
3. `Value` - 73 edges
4. `Shared` - 72 edges
5. `Stems` - 65 edges
6. `Client` - 57 edges
7. `AddDialog` - 51 edges
8. `EngineHandle` - 45 edges
9. `heading()` - 42 edges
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
- 2-file cycle: `src/audio/consumer.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/lyrics/translation_cache.rs -> src/lyrics/translate.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 3-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/model.rs -> src/installer/sing.rs`
- 4-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/library.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/lyrics.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`

## Communities (156 total, 20 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (42): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+34 more)

### Community 1 - "Shared"
Cohesion: 0.06
Nodes (25): AsyncMutex, Semaphore, Cmd, detect_local_ip(), Arc, AtomicBool, AtomicUsize, CancellationToken (+17 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.15
Nodes (30): a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi(), popup_above() (+22 more)

### Community 3 - "config.rs"
Cohesion: 0.12
Nodes (39): load_equalizer_from(), load_saved_beat_counter_off(), load_saved_equalizer(), load_saved_reactions_off(), load_saved_score_secs(), load_saved_scoring_off(), load_saved_stage_qr(), load_saved_use_lan_link() (+31 more)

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
Cohesion: 0.20
Nodes (26): Part, a_bar_cut_short_starts_a_new_one(), around(), beats_of(), best_bar(), centre(), count(), even() (+18 more)

### Community 12 - "super"
Cohesion: 0.09
Nodes (41): FontDefinitions, FontFamily, RangeInclusive, controls(), percent(), Context, Id, Ui (+33 more)

### Community 14 - "Shared"
Cohesion: 0.17
Nodes (16): library_hint(), check_soundfont(), Midi, MidiStatus, real_songs_go_from_the_folder_to_ready(), Arc, CancellationToken, Mutex (+8 more)

### Community 17 - "translate.rs"
Cohesion: 0.20
Nodes (21): Answer, ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small(), by_source(), is_han(), is_hangul() (+13 more)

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

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (52): AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code() (+44 more)

### Community 34 - "VideoPlayer"
Cohesion: 0.14
Nodes (16): FrameWaker, live_video_opens_and_follows_seeks(), PlayerCtl, Arc, AtomicBool, Fn, JoinHandle, Mutex (+8 more)

### Community 35 - "tests.rs"
Cohesion: 0.14
Nodes (27): a_full_quota_disables_results(), a_playable_song_shows_how_much_of_its_vocal_is_removed(), a_removed_library_falls_back_to_karaoke(), added_songs_can_be_added_again(), an_opened_album_hides_the_results_behind_it(), download_status_shows_progress_and_time(), further_pages_skip_songs_already_listed(), links_are_not_searched_in_the_midi_library() (+19 more)

### Community 36 - "youtube.rs"
Cohesion: 0.09
Nodes (31): SearchKind, karaoke_query(), live_karaoke_lists_songs_that_load(), live_refused_sessions_are_replaced(), pick_song(), result(), Arc, CancellationToken (+23 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.22
Nodes (18): app_data_dir(), env_dir(), exe(), managed_cloudflared_path(), managed_ffmpeg_path(), program_available(), resolve_cloudflared(), resolve_ffmpeg() (+10 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.09
Nodes (27): mpsc, SongVideo, a_song_cut_off_while_playing_is_downloaded_again(), director_loop(), NotStarted, Arc, FnOnce, From (+19 more)

### Community 40 - "widgets.rs"
Cohesion: 0.10
Nodes (50): PointerButton, RichText, Slider, candidate_row(), Ui, row(), badge(), centered_block() (+42 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (28): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_youtube_url(), live_playlist_lists_songs(), live_search_resolve_and_download_audio() (+20 more)

### Community 42 - "Lyrics"
Cohesion: 0.12
Nodes (16): Collection, Lyrics, LyricWord, Playlist, Arc, Instant, Option, PathBuf (+8 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.10
Nodes (30): Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Requests, Arc, Context (+22 more)

### Community 44 - "LyricsDialog"
Cohesion: 0.09
Nodes (37): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+29 more)

### Community 45 - "Incoming"
Cohesion: 0.16
Nodes (14): Condvar, decode_into(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order(), End, Incoming, IncomingReader, Arc (+6 more)

### Community 46 - "EngineHandle"
Cohesion: 0.16
Nodes (5): EngineHandle, FnOnce, Receiver, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "install_card"
Cohesion: 0.23
Nodes (18): add_here(), install_card(), next_song(), notice_card(), notices(), option_card(), Arc, FnOnce (+10 more)

### Community 48 - "player.rs"
Cohesion: 0.15
Nodes (17): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+9 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.25
Nodes (18): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+10 more)

### Community 54 - "Tape"
Cohesion: 0.07
Nodes (42): DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, MicList, mono(), open_stream() (+34 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.11
Nodes (24): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+16 more)

### Community 56 - "output.rs"
Cohesion: 0.14
Nodes (17): BufferSize, MixerDeviceSink, Backend, Candidate, device_name(), next_route(), NullOutput, Output (+9 more)

### Community 57 - "sing.rs"
Cohesion: 0.21
Nodes (26): a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry(), fetch_range() (+18 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "midi/mod.rs"
Cohesion: 0.18
Nodes (25): a_damaged_file_is_an_error_and_never_a_panic(), check_real(), emk_and_ncn_read_alike(), MidiSong, names(), names_fall_back_to_the_info_and_then_the_file(), read(), read_file() (+17 more)

### Community 60 - "recommend.rs"
Cohesion: 0.09
Nodes (46): Action, both_layouts_fit_and_their_buttons_work(), click(), empty_note(), frame(), page(), pages_move_on_and_start_over(), RecommendPanel (+38 more)

### Community 61 - "view.rs"
Cohesion: 0.11
Nodes (43): added_message(), artist_text(), fmt_time(), key_text(), link_kind(), LinkKind, looks_like_url(), mode_hint() (+35 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.06
Nodes (77): Glyph, Mesh, Painter, blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total() (+69 more)

### Community 63 - "Path"
Cohesion: 0.17
Nodes (24): MicDevice, load_microphone_from(), load_output_device_from(), load_queue_limit_from(), load_saved_microphone(), load_saved_midi_folder(), load_saved_output_device(), load_saved_soundfont() (+16 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.06
Nodes (36): App(), Tab, TABS, Banners(), Meta(), NameDialog(), NowBar(), Props (+28 more)

### Community 65 - ".update"
Cohesion: 0.10
Nodes (14): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+6 more)

### Community 66 - "text"
Cohesion: 0.14
Nodes (43): beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group, group_tabs() (+35 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.10
Nodes (38): a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), library(), Listing, midi_mode_fits_and_shows_no_youtube() (+30 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "Switcher"
Cohesion: 0.18
Nodes (15): device_list(), find_device(), Message, null_info(), OutputStatus, Published, Arc, Host (+7 more)

### Community 71 - "String"
Cohesion: 0.16
Nodes (26): Install, From, String, clean_line(), tail_text(), strip_ansi(), Collection, Deps (+18 more)

### Community 72 - "Value"
Cohesion: 0.16
Nodes (45): Value, is_valid_video_id(), a_radio_lists_its_songs_only(), album(), answer(), appended(), arr(), Artist (+37 more)

### Community 73 - "Model"
Cohesion: 0.10
Nodes (15): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, Recommend (+7 more)

### Community 74 - "Client"
Cohesion: 0.12
Nodes (19): Spawn, a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Client, Conn, Ep, Fake (+11 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (11): env(), main(), modified(), npm(), Command, Option, Path, run() (+3 more)

### Community 76 - "LyricLine"
Cohesion: 0.17
Nodes (23): BytesStart, attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync() (+15 more)

### Community 77 - "engine.rs"
Cohesion: 0.13
Nodes (27): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), EngineState, LoadedTrack, make_stretcher() (+19 more)

### Community 78 - "QrPanel"
Cohesion: 0.17
Nodes (17): missing_dependencies(), Vec, Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage (+9 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.12
Nodes (41): the_list_has_every_device_once_and_tells_them_apart(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button(), device(), device_list() (+33 more)

### Community 82 - "matching.rs"
Cohesion: 0.25
Nodes (13): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+5 more)

### Community 83 - "Ytm"
Cohesion: 0.23
Nodes (10): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+2 more)

### Community 84 - "shortlist"
Cohesion: 0.09
Nodes (32): Fn, T, Vec, shortlist(), Found, Query, Vec, search() (+24 more)

### Community 85 - "run_pipeline"
Cohesion: 0.20
Nodes (20): AcquireError, AsRef, P, acquire(), check_cancelled(), fmt_dur(), fmt_size(), prepare_song() (+12 more)

### Community 86 - "Track"
Cohesion: 0.13
Nodes (14): BTreeSet, Beat, Beats, Mono, Now, Arc, AtomicBool, Mutex (+6 more)

### Community 87 - "genie.rs"
Cohesion: 0.25
Nodes (13): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option (+5 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.26
Nodes (12): call(), found(), Found, Instant, Option, PathBuf, Query, Vec (+4 more)

### Community 89 - "real_songs_score_against_their_guide_melody"
Cohesion: 0.16
Nodes (6): real_songs_score_against_their_guide_melody(), Iterator, Self, Tally, tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score()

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
Cohesion: 0.13
Nodes (20): a_constant_offset_is_not_a_voice(), an_older_test_cannot_change_a_newer_one(), Ear, hear(), Hearing, live_microphone_hears(), Microphone, MicTest (+12 more)

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "midi/lyrics.rs"
Cohesion: 0.13
Nodes (22): a_letter_is_sung_until_its_time(), a_line_starts_when_the_file_says(), blank_lines_and_outer_spaces_take_their_times_along(), decode_cp874(), is_mark(), lead_in(), Letter, letter_times() (+14 more)

### Community 96 - "beat/worker.rs"
Cohesion: 0.16
Nodes (17): a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model, Arc, OsString, Path (+9 more)

### Community 97 - "scoring.rs"
Cohesion: 0.12
Nodes (22): at(), Board, finish(), only_songs_sung_to_the_end_get_a_card(), original_vocal(), report(), Arc, AtomicBool (+14 more)

### Community 98 - "stems.rs"
Cohesion: 0.18
Nodes (16): a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_song_can_be_used_while_it_arrives(), cross_fade(), Live, read_frames(), FnOnce, Path, Self (+8 more)

### Community 99 - ".enqueue_with_limit"
Cohesion: 0.36
Nodes (5): clip_or(), Arc, SearchResult, Self, Shared

### Community 100 - "LyricStyle"
Cohesion: 0.21
Nodes (8): load_lyric_style_from(), load_saved_lyric_style(), LyricPreset, LyricStyle, presets_are_in_range_and_told_apart(), Default, Option, Self

### Community 101 - "Producer"
Cohesion: 0.15
Nodes (9): ChunkSender, Producer, Arc, AtomicBool, Drop, JoinHandle, Mutex, Self (+1 more)

### Community 102 - "Config"
Cohesion: 0.18
Nodes (11): I, Config, defaults_are_sane(), env_value(), help_text(), parse_headless_no_tunnel(), parse_port(), parse_port_flag() (+3 more)

### Community 103 - "separation.rs"
Cohesion: 0.20
Nodes (16): ordering, failed(), Job, next_job(), Arc, Handle, Model, Option (+8 more)

### Community 104 - "video.rs"
Cohesion: 0.14
Nodes (16): broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, OpeningVideo, Picture, Child, ColorImage, Drop (+8 more)

### Community 105 - "sing/worker.rs"
Cohesion: 0.13
Nodes (26): Complex32, Environment, SessionBuilder, cpu_session(), end_with_app(), lower_priority(), main(), Mdx (+18 more)

### Community 106 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 107 - "row"
Cohesion: 0.36
Nodes (7): HistoryPanel, row(), HistoryEntry, Option, Ui, View, artist_or_default()

### Community 108 - "install"
Cohesion: 0.20
Nodes (9): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared, find_file(), Option, Path (+1 more)

### Community 109 - "Smf"
Cohesion: 0.14
Nodes (18): a_track_that_claims_too_much_is_played_to_its_end(), byte(), Chunks, Chunks<'a>, Event, length(), Iterator, Option (+10 more)

### Community 110 - "Retry"
Cohesion: 0.36
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.18
Nodes (21): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), refuses_a_song_of_hours(), render() (+13 more)

### Community 112 - "beats.rs"
Cohesion: 0.20
Nodes (16): beat_loop(), beats_that_are_heard_soon_are_found_first(), Job, next_job(), Arc, Handle, HashMap, Option (+8 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 114 - "tunnel.rs"
Cohesion: 0.32
Nodes (10): extract_cloudflare_url(), is_error_line(), publish(), Arc, Option, Shared, run_tunnel(), supervise() (+2 more)

### Community 115 - "Resampler"
Cohesion: 0.36
Nodes (5): keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler, Iterator, Self, Vec

### Community 116 - "VideoQuality"
Cohesion: 0.20
Nodes (15): VideoQuality, is_decodable(), probe_open_range(), resolve_audio_stream(), resolve_song_stream(), resolve_video_streams_from_response(), resolve_video_streams_skipping(), Innertube (+7 more)

### Community 117 - "ChildConn"
Cohesion: 0.12
Nodes (15): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+7 more)

### Community 118 - "parse_lrc"
Cohesion: 0.18
Nodes (14): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, escape(), parse() (+6 more)

### Community 119 - "AudioHost"
Cohesion: 0.23
Nodes (10): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, init_audio(), init_device_audio(), init_null_audio(), live_switching_between_devices(), locked() (+2 more)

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
Cohesion: 0.16
Nodes (12): ChannelCount, SampleRate, a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, Error, Iterator, Self (+4 more)

### Community 124 - "pal"
Cohesion: 0.31
Nodes (9): Ui, pal(), choice_btn(), primary_btn(), Button, Into, small_btn(), soft_btn() (+1 more)

### Community 125 - "Stems"
Cohesion: 0.15
Nodes (12): Guide, Length, AtomicBool, AtomicUsize, Model, Mutex, OnceLock, Option (+4 more)

### Community 126 - "Judge"
Cohesion: 0.19
Nodes (23): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), band(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), Judge, leftover(), level() (+15 more)

### Community 127 - "score.rs"
Cohesion: 0.16
Nodes (19): arc, card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps(), icons_have_glyphs(), is_animating() (+11 more)

### Community 128 - "Reactions"
Cohesion: 0.15
Nodes (9): clean_name(), cheers_are_rate_limited_and_expire(), Reactions, HashMap, Instant, Self, Vec, VecDeque (+1 more)

### Community 129 - "pitch.rs"
Cohesion: 0.27
Nodes (7): finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 130 - "download.rs"
Cohesion: 0.20
Nodes (18): AsyncFnOnce, get, router, an_interrupted_range_goes_on_where_it_stopped(), an_unreadable_file_ends_the_download(), check_cancelled(), download_audio(), download_from_any() (+10 more)

### Community 131 - "singing.rs"
Cohesion: 0.39
Nodes (7): paint(), Rect, Ui, View, show(), stays_inside_the_corner(), Singing

### Community 132 - "YuvPicture"
Cohesion: 0.19
Nodes (15): BindGroup, RenderPipeline, Sampler, converts_bt709_colours(), first_pixel(), render_state(), Drop, Option (+7 more)

### Community 133 - "Analysis"
Cohesion: 0.33
Nodes (6): Analysis, Arrived, Option, Range, the_part_being_sung_is_analysed_as_soon_as_it_is_there(), Window

### Community 134 - "media.rs"
Cohesion: 0.36
Nodes (7): serialize, check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command()

### Community 135 - "beat_counter.rs"
Cohesion: 0.40
Nodes (9): paint(), Duration, Option, Rect, Song, Ui, View, show() (+1 more)

### Community 136 - "control.rs"
Cohesion: 0.22
Nodes (5): Control, Self, Song, Shared, shift()

### Community 137 - "ranged"
Cohesion: 0.36
Nodes (9): HeaderMap, gated(), parse_total_from_content_range(), payload(), plain(), probe_only(), ranged(), Response (+1 more)

### Community 138 - "search"
Cohesion: 0.36
Nodes (7): found(), line(), Found, Option, Query, Vec, search()

### Community 139 - "deps.rs"
Cohesion: 0.43
Nodes (7): check_and_publish(), dependency_check_task(), refresh_dependencies(), Arc, Deps, Option, Shared

### Community 140 - "ThemeChoice"
Cohesion: 0.33
Nodes (3): load_saved_theme(), load_theme_from(), ThemeChoice

### Community 141 - "translation.rs"
Cohesion: 0.23
Nodes (14): a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option, PathBuf (+6 more)

### Community 142 - "Language"
Cohesion: 0.19
Nodes (11): answers_are_matched_line_by_line(), ask(), ask_blocking(), Language, read_answer(), HashMap, Option, Self (+3 more)

### Community 143 - "egui"
Cohesion: 0.24
Nodes (11): egui, paint(), Context, Rect, handle_fullscreen(), idle(), Context, Ui (+3 more)

### Community 144 - "PlayMode"
Cohesion: 0.18
Nodes (3): PlayMode, Into, Self

### Community 145 - "main.rs"
Cohesion: 0.30
Nodes (11): exit, bind_port(), main(), print_headless_info(), Arc, Shared, TcpListener, UnboundedReceiver (+3 more)

### Community 146 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

### Community 147 - "Session"
Cohesion: 0.35
Nodes (3): ActiveDecoder, Instant, Session

### Community 148 - ".store"
Cohesion: 0.29
Nodes (3): regions_are_made_from_the_playing_position_on(), Planar, Range

### Community 149 - "Item"
Cohesion: 0.31
Nodes (8): deserialize, Item, request(), Found, Option, Query, Vec, search()

### Community 150 - "LyricFont"
Cohesion: 0.40
Nodes (3): load_lyric_font_from(), load_saved_lyric_font(), LyricFont

### Community 151 - "TranslationSetting"
Cohesion: 0.53
Nodes (6): load_saved_translation(), load_translation_from(), save_translation(), save_translation_to(), translation_is_off_until_chosen_and_remembers_the_language(), TranslationSetting

### Community 152 - "YuvFrame"
Cohesion: 0.47
Nodes (3): Self, Vec, YuvFrame

### Community 153 - "result_of"
Cohesion: 0.50
Nodes (3): Entry, result_of(), SearchResult

## Knowledge Gaps
- **69 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+64 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `media_session.rs`, `server.rs`, `installer/mod.rs`, `Shared`, `translate.rs`, `CancellationToken`, `queue.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `VideoPlayer`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `Lyrics`, `gui/mod.rs`, `LyricsDialog`, `Incoming`, `EngineHandle`, `player.rs`, `stage.rs`, `Tape`, `output.rs`, `sing.rs`, `midi/mod.rs`, `recommend.rs`, `view.rs`, `Path`, `.update`, `text`, `AddDialog`, `Switcher`, `Value`, `Model`, `Client`, `build.rs`, `LyricLine`, `QrPanel`, `sound_controls.rs`, `matching.rs`, `Ytm`, `shortlist`, `run_pipeline`, `genie.rs`, `musixmatch.rs`, `decode_stream`, `testing.rs`, `microphone.rs`, `window.rs`, `midi/lyrics.rs`, `beat/worker.rs`, `scoring.rs`, `stems.rs`, `.enqueue_with_limit`, `Config`, `separation.rs`, `video.rs`, `sing/worker.rs`, `.load_lyrics`, `Smf`, `Retry`, `render.rs`, `beats.rs`, `BlockResampler`, `tunnel.rs`, `VideoQuality`, `ChildConn`, `parse_lrc`, `AudioHost`, `emk.rs`, `browser.rs`, `EngineSource`, `pal`, `score.rs`, `Reactions`, `download.rs`, `media.rs`, `control.rs`, `search`, `ThemeChoice`, `translation.rs`, `Language`, `egui`, `PlayMode`, `main.rs`, `Session`, `.store`, `Item`, `LyricFont`, `TranslationSetting`, `result_of`, `.search_midi`?**
  _High betweenness centrality (0.528) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `Reactions`, `installer/mod.rs`, `ThemeChoice`, `Shared`, `LyricFont`, `TranslationSetting`, `queue.rs`, `VideoPlayer`, `youtube.rs`, `.open_video_streams`, `EngineHandle`, `equalizer.rs`, `output.rs`, `String`, `Client`, `microphone.rs`, `scoring.rs`, `LyricStyle`, `Config`, `VideoQuality`?**
  _High betweenness centrality (0.038) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `String`, `engine.rs`, `EngineHandle`, `consumer.rs`, `Tape`, `output.rs`, `EngineSource`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Are the 95 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 95 INFERRED edges - model-reasoned connections that need verification._
- **Are the 60 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 60 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _69 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1191553544494721 - nodes in this community are weakly interconnected._