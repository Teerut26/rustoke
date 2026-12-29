# Graph Report - rustoke  (2026-12-29)

## Corpus Check
- 155 files · ~151,373 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3608 nodes · 10192 edges · 140 communities (122 shown, 18 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 716 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9143743b`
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
- setup
- asyncbufreadext
- auto_queue.rs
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
- Output
- sing.rs
- proto.rs
- midi/mod.rs
- .refresh_similar
- String
- karaoke.rs
- beat/worker.rs
- SearchTab.tsx
- .update
- heading
- devDependencies
- AddDialog
- compilerOptions
- Switcher
- src/api.rs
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
- json
- dto.rs
- recommend.rs
- genie.rs
- musixmatch.rs
- Shared
- decode_stream
- testing.rs
- files.rs
- microphone.rs
- window.rs
- midi/lyrics.rs
- recommend_panel.rs
- scoring.rs
- Stems
- output.rs
- Track
- EngineState
- judge.rs
- EngineSnapshot
- cover.rs
- sing/worker.rs
- Vec
- .search
- util.rs
- Smf
- Retry
- render.rs
- BlockResampler
- Resampler
- beats.rs
- ChildConn
- parse_lrc
- AudioHost
- emk.rs
- echo.rs
- EngineSource
- pal
- Judge
- Config
- Reactions
- pitch.rs
- singing.rs
- Analysis
- super
- download.rs
- control.rs
- ranged
- media.rs
- beat_counter.rs
- Translation
- Lyrics
- Item
- ThemeChoice
- translation_cache.rs
- soundfont.rs

## God Nodes (most connected - your core abstractions)
1. `pal()` - 105 edges
2. `text()` - 79 edges
3. `Value` - 73 edges
4. `Shared` - 73 edges
5. `Stems` - 65 edges
6. `Client` - 58 edges
7. `AddDialog` - 55 edges
8. `EngineHandle` - 45 edges
9. `saved_settings_path()` - 41 edges
10. `heading()` - 40 edges

## Surprising Connections (you probably didn't know these)
- `midi_sections_fit_and_say_what_was_found()` --calls--> `shown()`  [INFERRED]
  src/gui/settings_panel.rs → web/wasm/src/tests.rs
- `NowPlaying` --references--> `String`  [EXTRACTED]
  web/wasm/src/api.rs → src/installer/mod.rs
- `found()` --calls--> `shown()`  [INFERRED]
  src/lyrics/providers/musixmatch.rs → web/wasm/src/tests.rs
- `songs()` --references--> `Value`  [EXTRACTED]
  web/wasm/src/tests.rs → src/midi/emk.rs
- `device_poll_and_refresh_against_mock()` --calls--> `post()`  [INFERRED]
  src/youtube_auth/mod.rs → web/wasm/src/browser.rs

## Import Cycles
- 1-file cycle: `src/beat/worker.rs -> src/beat/worker.rs`
- 1-file cycle: `src/state/midi.rs -> src/state/midi.rs`
- 2-file cycle: `src/gui/fade.rs -> src/gui/mod.rs -> src/gui/fade.rs`
- 2-file cycle: `src/config.rs -> src/state/translation.rs -> src/config.rs`
- 2-file cycle: `src/state/auto_queue.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 2-file cycle: `src/audio/consumer.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/lyrics/translation_cache.rs -> src/lyrics/translate.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 3-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/model.rs -> src/installer/sing.rs`
- 4-file cycle: `src/config.rs -> src/state/translation.rs -> src/state/queue.rs -> src/state/auto_queue.rs -> src/config.rs`
- 4-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/lyrics.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/library.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`

## Communities (140 total, 18 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (42): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+34 more)

### Community 1 - "Shared"
Cohesion: 0.05
Nodes (28): AsyncMutex, Semaphore, load_lyric_font_from(), load_saved_lyric_font(), LyricFont, Cmd, detect_local_ip(), Arc (+20 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.14
Nodes (32): a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi(), popup_above() (+24 more)

### Community 3 - "config.rs"
Cohesion: 0.08
Nodes (78): MicDevice, load_equalizer_from(), load_lyric_style_from(), load_microphone_from(), load_output_device_from(), load_queue_limit_from(), load_saved_auto_queue(), load_saved_beat_counter_off() (+70 more)

### Community 4 - "media_session.rs"
Cohesion: 0.12
Nodes (26): MediaControlEvent, MediaControls, SeekDirection, Clock, handle(), Arc, CreationContext, Drop (+18 more)

### Community 5 - "server.rs"
Cohesion: 0.09
Nodes (57): ApiError, Html, RequestInit, api_collection(), api_control(), api_install_cancel(), api_install_retry(), api_playlist() (+49 more)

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

### Community 12 - "setup"
Cohesion: 0.12
Nodes (27): FontDefinitions, FontFamily, paint(), Context, Rect, the_switch_can_be_clicked_anywhere(), alpha(), begin_frame() (+19 more)

### Community 14 - "auto_queue.rs"
Cohesion: 0.13
Nodes (22): auto_queue_loop(), AutoQueue, failed_and_doubled_songs_are_taken_out(), Filler, found(), live_queue_is_filled_and_topped_up(), new_songs_take_turns_between_all_picked_ones(), Arc (+14 more)

### Community 17 - "translate.rs"
Cohesion: 0.18
Nodes (26): Answer, answers_are_matched_line_by_line(), ask(), ask_blocking(), ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small() (+18 more)

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (24): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+16 more)

### Community 25 - "CancellationToken"
Cohesion: 0.17
Nodes (17): backoff(), fetch_segment(), or_cancelled(), probe_stream(), RangePart, read_body(), AtomicU64, CancellationToken (+9 more)

### Community 26 - "queue.rs"
Cohesion: 0.05
Nodes (67): AcquireError, AsRef, ordering, P, FnOnce, Option, Song, Shared (+59 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (32): E, ExitStatus, IntoIterator, InstallError, Self, Download, extract_archive(), failed() (+24 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (11): load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU32, AtomicU64, EqGains, Mutex (+3 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (52): AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code() (+44 more)

### Community 34 - "video.rs"
Cohesion: 0.05
Nodes (54): FrameWaker, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture (+46 more)

### Community 35 - "tests.rs"
Cohesion: 0.14
Nodes (28): a_full_quota_disables_results(), a_playable_song_shows_how_much_of_its_vocal_is_removed(), a_removed_library_falls_back_to_karaoke(), added_songs_can_be_added_again(), an_opened_album_hides_the_results_behind_it(), download_status_shows_progress_and_time(), further_pages_skip_songs_already_listed(), links_are_not_searched_in_the_midi_library() (+20 more)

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
Nodes (26): SongVideo, a_song_cut_off_while_playing_is_downloaded_again(), director_loop(), NotStarted, Arc, FnOnce, From, Future (+18 more)

### Community 40 - "widgets.rs"
Cohesion: 0.12
Nodes (35): PointerButton, Slider, centered_label(), centered_row(), divider(), Field, icon_tab(), icon_tabs() (+27 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (29): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+21 more)

### Community 42 - "src/model.rs"
Cohesion: 0.08
Nodes (18): Collection, LyricWord, Playlist, PlayMode, Arc, Instant, Into, Option (+10 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.12
Nodes (21): Fade, fades_in_once_per_page(), Option, HistoryPanel, Option, Page, repaint_delay(), Arc (+13 more)

### Community 44 - "LyricsDialog"
Cohesion: 0.10
Nodes (34): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+26 more)

### Community 45 - "Incoming"
Cohesion: 0.16
Nodes (14): Condvar, decode_into(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order(), End, Incoming, IncomingReader, Arc (+6 more)

### Community 46 - "EngineHandle"
Cohesion: 0.17
Nodes (5): EngineHandle, FnOnce, Receiver, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "egui"
Cohesion: 0.13
Nodes (29): egui, add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card() (+21 more)

### Community 48 - "player.rs"
Cohesion: 0.15
Nodes (17): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+9 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.24
Nodes (20): Requests, header(), lyrics_view(), Context, Option, RenderState, Self, Shared (+12 more)

### Community 54 - "Tape"
Cohesion: 0.07
Nodes (42): DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, MicList, mono(), open_stream() (+34 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.11
Nodes (24): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+16 more)

### Community 56 - "Output"
Cohesion: 0.22
Nodes (7): BufferSize, MixerDeviceSink, device_name(), Output, Device, Future, Send

### Community 57 - "sing.rs"
Cohesion: 0.21
Nodes (26): a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry(), fetch_range() (+18 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "midi/mod.rs"
Cohesion: 0.15
Nodes (25): Sheet, a_damaged_file_is_an_error_and_never_a_panic(), check_real(), emk_and_ncn_read_alike(), MidiSong, names(), names_fall_back_to_the_info_and_then_the_file(), read() (+17 more)

### Community 60 - ".refresh_similar"
Cohesion: 0.16
Nodes (15): ids(), live_hits_have_songs_to_sing(), Recommend, recommend_loop(), Arc, AtomicBool, FnOnce, HashMap (+7 more)

### Community 61 - "String"
Cohesion: 0.11
Nodes (50): From, String, clean_line(), tail_text(), strip_ansi(), added_message(), artist_text(), cover_url() (+42 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.06
Nodes (78): Glyph, Mesh, blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total(), render() (+70 more)

### Community 63 - "beat/worker.rs"
Cohesion: 0.17
Nodes (16): a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model, Arc, OsString, Path (+8 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.07
Nodes (37): App(), Tab, TABS, Banners(), Cover(), Meta(), NameDialog(), NowBar() (+29 more)

### Community 65 - ".update"
Cohesion: 0.10
Nodes (14): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+6 more)

### Community 66 - "heading"
Cohesion: 0.13
Nodes (43): RichText, beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group (+35 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.06
Nodes (53): a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), library(), library_hint(), list_height() (+45 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "Switcher"
Cohesion: 0.24
Nodes (18): Backend, device_list(), Message, NullOutput, OutputDevice, OutputStatus, Playing, Published (+10 more)

### Community 71 - "src/api.rs"
Cohesion: 0.17
Nodes (21): Install, Collection, Deps, FailedItem, HistoryEntry, Install, Me, NowPlaying (+13 more)

### Community 72 - "Value"
Cohesion: 0.17
Nodes (44): Value, a_radio_lists_its_songs_only(), album(), answer(), appended(), arr(), Artist, chart() (+36 more)

### Community 73 - "Model"
Cohesion: 0.10
Nodes (15): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, Recommend (+7 more)

### Community 74 - "Client"
Cohesion: 0.14
Nodes (16): Spawn, another_model_needs_another_worker(), Client, Conn, Ep, Fake, Box, Model (+8 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (11): env(), main(), modified(), npm(), Command, Option, Path, run() (+3 more)

### Community 76 - "LyricLine"
Cohesion: 0.13
Nodes (30): BytesStart, found(), line(), Found, Option, Query, Vec, search() (+22 more)

### Community 77 - "engine.rs"
Cohesion: 0.15
Nodes (21): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), LoadedTrack, make_stretcher(), pitch_ratio() (+13 more)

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
Cohesion: 0.16
Nodes (14): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), between(), between_finds_page_values(), CallError, client(), network_error(), Error (+6 more)

### Community 84 - "json"
Cohesion: 0.10
Nodes (28): Found, Query, Vec, search(), Found, Option, Query, Vec (+20 more)

### Community 85 - "dto.rs"
Cohesion: 0.18
Nodes (15): FailedItemDto, MeDto, movable(), NowPlayingDto, progress_view(), QueueItemDto, QueueSnapshot, Deps (+7 more)

### Community 86 - "recommend.rs"
Cohesion: 0.23
Nodes (13): serialize, blend(), is_backing_track(), Known, lists_take_turns_without_repeats_or_sung_songs(), name_key(), HashSet, HistoryEntry (+5 more)

### Community 87 - "genie.rs"
Cohesion: 0.27
Nodes (12): link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option, Query (+4 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.26
Nodes (12): call(), found(), Found, Instant, Option, PathBuf, Query, Vec (+4 more)

### Community 89 - "Shared"
Cohesion: 0.12
Nodes (19): Entry, mpsc, check_soundfont(), Midi, real_songs_go_from_the_folder_to_ready(), result_of(), Arc, CancellationToken (+11 more)

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "testing.rs"
Cohesion: 0.16
Nodes (14): chunk(), flat(), pack(), Parts, Arc, Drop, Path, PathBuf (+6 more)

### Community 92 - "files.rs"
Cohesion: 0.25
Nodes (20): all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), dir(), in_place(), installed() (+12 more)

### Community 93 - "microphone.rs"
Cohesion: 0.13
Nodes (20): a_constant_offset_is_not_a_voice(), an_older_test_cannot_change_a_newer_one(), Ear, hear(), Hearing, live_microphone_hears(), Microphone, MicTest (+12 more)

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "midi/lyrics.rs"
Cohesion: 0.14
Nodes (21): a_letter_is_sung_until_its_time(), a_line_starts_when_the_file_says(), blank_lines_and_outer_spaces_take_their_times_along(), decode_cp874(), is_mark(), lead_in(), Letter, letter_times() (+13 more)

### Community 96 - "recommend_panel.rs"
Cohesion: 0.20
Nodes (21): Action, both_layouts_fit_and_their_buttons_work(), click(), empty_note(), frame(), page(), pages_move_on_and_start_over(), RecommendPanel (+13 more)

### Community 97 - "scoring.rs"
Cohesion: 0.05
Nodes (55): arc, BindGroup, RenderPipeline, Sampler, card(), compliment(), counted(), counts_up_to_the_points() (+47 more)

### Community 98 - "Stems"
Cohesion: 0.08
Nodes (33): Model, Option, a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_song_can_be_used_while_it_arrives(), cross_fade(), Guide, Length, Live (+25 more)

### Community 99 - "output.rs"
Cohesion: 0.21
Nodes (9): Candidate, find_device(), next_route(), null_info(), plays_on_the_best_device_there_is(), Route, Error, Host (+1 more)

### Community 100 - "Track"
Cohesion: 0.13
Nodes (14): BTreeSet, Beat, Beats, Mono, Now, Arc, AtomicBool, Mutex (+6 more)

### Community 101 - "EngineState"
Cohesion: 0.12
Nodes (15): ChunkSender, EngineState, produce_chunk(), Produced, Producer, producer_loop(), Arc, AtomicBool (+7 more)

### Community 102 - "judge.rs"
Cohesion: 0.34
Nodes (12): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), melody(), Moment, points(), Fn (+4 more)

### Community 103 - "EngineSnapshot"
Cohesion: 0.31
Nodes (12): EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), long_names_stay_inside_the_corner(), opacity(), paint(), Rect (+4 more)

### Community 104 - "cover.rs"
Cohesion: 0.11
Nodes (30): Key, Covers, covers_are_square(), decode(), download(), Entry, install(), make_room() (+22 more)

### Community 105 - "sing/worker.rs"
Cohesion: 0.13
Nodes (26): Complex32, Environment, SessionBuilder, cpu_session(), end_with_app(), lower_priority(), main(), Mdx (+18 more)

### Community 106 - "Vec"
Cohesion: 0.23
Nodes (9): band(), leftover(), level(), Noise, power(), room(), Spectrum, Vec (+1 more)

### Community 107 - ".search"
Cohesion: 0.50
Nodes (3): Found, Query, Vec

### Community 108 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 109 - "Smf"
Cohesion: 0.13
Nodes (19): take(), a_track_that_claims_too_much_is_played_to_its_end(), byte(), Chunks, Chunks<'a>, Event, length(), Iterator (+11 more)

### Community 110 - "Retry"
Cohesion: 0.39
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.18
Nodes (21): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), refuses_a_song_of_hours(), render() (+13 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 115 - "Resampler"
Cohesion: 0.36
Nodes (5): keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler, Iterator, Self, Vec

### Community 116 - "beats.rs"
Cohesion: 0.20
Nodes (16): beat_loop(), beats_that_are_heard_soon_are_found_first(), Job, next_job(), Arc, Handle, HashMap, Option (+8 more)

### Community 117 - "ChildConn"
Cohesion: 0.12
Nodes (15): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+7 more)

### Community 118 - "parse_lrc"
Cohesion: 0.17
Nodes (15): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, unescape(), escape() (+7 more)

### Community 119 - "AudioHost"
Cohesion: 0.19
Nodes (10): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, init_audio(), init_device_audio(), init_null_audio(), live_switching_between_devices(), locked() (+2 more)

### Community 120 - "emk.rs"
Cohesion: 0.23
Nodes (9): directory(), Info, Pack, Option, Range, Self, Vec, the_melody_is_on_channel_9_unless_said_otherwise() (+1 more)

### Community 121 - "echo.rs"
Cohesion: 0.21
Nodes (12): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+4 more)

### Community 123 - "EngineSource"
Cohesion: 0.19
Nodes (10): ChannelCount, SampleRate, a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, Iterator, Self, source() (+2 more)

### Community 124 - "pal"
Cohesion: 0.11
Nodes (44): Ui, row(), HistoryEntry, Ui, View, candidate_row(), Ui, auto_queue_switch() (+36 more)

### Community 126 - "Judge"
Cohesion: 0.17
Nodes (9): Judge, real_songs_score_against_their_guide_melody(), Iterator, Self, Tally, tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score(), Outcome (+1 more)

### Community 127 - "Config"
Cohesion: 0.12
Nodes (21): exit, I, Config, defaults_are_sane(), env_value(), help_text(), parse_headless_no_tunnel(), parse_port() (+13 more)

### Community 128 - "Reactions"
Cohesion: 0.17
Nodes (10): clean_name(), cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec (+2 more)

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (8): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 131 - "singing.rs"
Cohesion: 0.52
Nodes (6): paint(), Rect, Ui, View, show(), stays_inside_the_corner()

### Community 132 - "Analysis"
Cohesion: 0.33
Nodes (6): Analysis, Arrived, Option, Range, the_part_being_sung_is_analysed_as_soon_as_it_is_there(), Window

### Community 133 - "super"
Cohesion: 0.07
Nodes (42): RangeInclusive, controls(), percent(), Context, Id, Ui, View, sample() (+34 more)

### Community 134 - "download.rs"
Cohesion: 0.20
Nodes (18): AsyncFnOnce, get, router, an_interrupted_range_goes_on_where_it_stopped(), an_unreadable_file_ends_the_download(), check_cancelled(), download_audio(), download_from_any() (+10 more)

### Community 136 - "control.rs"
Cohesion: 0.22
Nodes (5): Control, Self, Song, Shared, shift()

### Community 137 - "ranged"
Cohesion: 0.36
Nodes (9): HeaderMap, gated(), parse_total_from_content_range(), payload(), plain(), probe_only(), ranged(), Response (+1 more)

### Community 138 - "media.rs"
Cohesion: 0.36
Nodes (7): check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command(), stdio

### Community 139 - "beat_counter.rs"
Cohesion: 0.40
Nodes (9): paint(), Duration, Option, Rect, Song, Ui, View, show() (+1 more)

### Community 140 - "Translation"
Cohesion: 0.22
Nodes (6): HashMap, Option, Self, shipped(), Translation, translations_that_came_with_the_lyrics_win()

### Community 141 - "Lyrics"
Cohesion: 0.18
Nodes (15): Lyrics, a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option (+7 more)

### Community 142 - "Item"
Cohesion: 0.31
Nodes (8): deserialize, Item, request(), Found, Option, Query, Vec, search()

### Community 144 - "ThemeChoice"
Cohesion: 0.33
Nodes (3): load_saved_theme(), load_theme_from(), ThemeChoice

### Community 146 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

### Community 152 - "soundfont.rs"
Cohesion: 0.80
Nodes (5): ensure_soundfont_ready(), install(), CancellationToken, PathBuf, Shared

## Knowledge Gaps
- **69 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+64 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `media_session.rs`, `server.rs`, `installer/mod.rs`, `auto_queue.rs`, `translate.rs`, `CancellationToken`, `queue.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `src/model.rs`, `gui/mod.rs`, `LyricsDialog`, `Incoming`, `EngineHandle`, `egui`, `player.rs`, `stage.rs`, `Tape`, `Output`, `sing.rs`, `midi/mod.rs`, `.refresh_similar`, `beat/worker.rs`, `.update`, `heading`, `AddDialog`, `Switcher`, `src/api.rs`, `Value`, `Model`, `Client`, `build.rs`, `LyricLine`, `engine.rs`, `QrPanel`, `sound_controls.rs`, `matching.rs`, `Ytm`, `json`, `dto.rs`, `recommend.rs`, `genie.rs`, `musixmatch.rs`, `Shared`, `decode_stream`, `testing.rs`, `microphone.rs`, `window.rs`, `midi/lyrics.rs`, `recommend_panel.rs`, `scoring.rs`, `Stems`, `output.rs`, `EngineSnapshot`, `sing/worker.rs`, `.search`, `Smf`, `Retry`, `render.rs`, `BlockResampler`, `beats.rs`, `ChildConn`, `parse_lrc`, `AudioHost`, `emk.rs`, `EngineSource`, `pal`, `Config`, `Reactions`, `super`, `download.rs`, `control.rs`, `media.rs`, `Translation`, `Lyrics`, `Item`, `ThemeChoice`, `soundfont.rs`?**
  _High betweenness centrality (0.487) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `EngineState`, `EngineHandle`, `consumer.rs`, `Tape`, `EngineSource`, `String`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `Reactions`, `config.rs`, `super`, `installer/mod.rs`, `auto_queue.rs`, `ThemeChoice`, `queue.rs`, `video.rs`, `youtube.rs`, `.open_video_streams`, `EngineHandle`, `equalizer.rs`, `Output`, `String`, `AddDialog`, `Client`, `Shared`, `microphone.rs`, `scoring.rs`, `Config`?**
  _High betweenness centrality (0.031) - this node is a cross-community bridge._
- **Are the 101 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 101 INFERRED edges - model-reasoned connections that need verification._
- **Are the 62 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 62 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _69 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11990950226244344 - nodes in this community are weakly interconnected._