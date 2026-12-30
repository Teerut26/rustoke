# Graph Report - rustoke  (2026-12-30)

## Corpus Check
- 160 files · ~160,423 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3797 nodes · 10789 edges · 149 communities (131 shown, 18 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 754 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d9b64ed9`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- library.rs
- Shared
- player_bar.rs
- config.rs
- cover.rs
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
- download_from_any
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
- mpsc
- widgets.rs
- youtube/mod.rs
- PlayMode
- gui/mod.rs
- LyricsDialog
- RadioPage
- EngineHandle
- player.rs
- Judge
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- Tape
- equalizer.rs
- media_session.rs
- sing.rs
- proto.rs
- midi/mod.rs
- recommend.rs
- Lyrics
- karaoke.rs
- microphone.rs
- SearchTab.tsx
- Remote
- pal
- devDependencies
- AddDialog
- compilerOptions
- download.rs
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
- run_pipeline
- super
- separation.rs
- Incoming
- genie.rs
- musixmatch.rs
- Shared
- decode_stream
- testing.rs
- files.rs
- beat/worker.rs
- window.rs
- midi/lyrics.rs
- recommend_panel.rs
- scoring.rs
- Stems
- output.rs
- EqSetting
- Producer
- judge.rs
- EngineSnapshot
- client.rs
- sing/worker.rs
- Station
- browser.rs
- CancellationToken
- Smf
- Retry
- render.rs
- dto.rs
- BlockResampler
- Language
- Resampler
- beats.rs
- egui
- search
- AudioHost
- emk.rs
- echo.rs
- show
- .enqueue_with_limit
- Item
- search
- ChildConn
- LyricFont
- Reactions
- pitch.rs
- score.rs
- singing.rs
- TranslationSetting
- serve
- LyricStyle
- Ytm
- translation_cache.rs
- media.rs
- util.rs
- .song_row
- GuiQueueItem
- Switcher
- .load_lyrics
- EngineSource
- tunnel.rs
- deps.rs
- view.rs
- thread
- soundfont.rs

## God Nodes (most connected - your core abstractions)
1. `pal()` - 109 edges
2. `text()` - 82 edges
3. `Value` - 78 edges
4. `Shared` - 75 edges
5. `Stems` - 65 edges
6. `AddDialog` - 62 edges
7. `Client` - 59 edges
8. `EngineHandle` - 45 edges
9. `saved_settings_path()` - 41 edges
10. `heading()` - 41 edges

## Surprising Connections (you probably didn't know these)
- `midi_sections_fit_and_say_what_was_found()` --calls--> `shown()`  [INFERRED]
  src/gui/settings_panel.rs → web/wasm/src/tests.rs
- `encode()` --references--> `String`  [EXTRACTED]
  web/wasm/src/browser.rs → src/installer/mod.rs
- `found()` --calls--> `shown()`  [INFERRED]
  src/lyrics/providers/musixmatch.rs → web/wasm/src/tests.rs
- `songs()` --references--> `Value`  [EXTRACTED]
  web/wasm/src/tests.rs → src/midi/emk.rs
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs

## Import Cycles
- 1-file cycle: `src/beat/worker.rs -> src/beat/worker.rs`
- 1-file cycle: `src/state/midi.rs -> src/state/midi.rs`
- 2-file cycle: `src/gui/fade.rs -> src/gui/mod.rs -> src/gui/fade.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/recommend_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/config.rs -> src/state/translation.rs -> src/config.rs`
- 2-file cycle: `src/state/auto_queue.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 2-file cycle: `src/audio/consumer.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/lyrics/translation_cache.rs -> src/lyrics/translate.rs`
- 3-file cycle: `src/gui/add_dialog.rs -> src/gui/recommend_panel.rs -> src/gui/mod.rs -> src/gui/add_dialog.rs`
- 3-file cycle: `src/state/auto_queue.rs -> src/state/radio.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 3-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/model.rs -> src/installer/sing.rs`
- 4-file cycle: `src/config.rs -> src/state/translation.rs -> src/state/queue.rs -> src/state/auto_queue.rs -> src/config.rs`
- 4-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/library.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/lyrics.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`

## Communities (149 total, 18 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (42): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+34 more)

### Community 1 - "Shared"
Cohesion: 0.04
Nodes (31): AsyncMutex, Semaphore, load_saved_theme(), load_theme_from(), ThemeChoice, detect_local_ip(), Arc, AtomicBool (+23 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.14
Nodes (33): Slider, a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi() (+25 more)

### Community 3 - "config.rs"
Cohesion: 0.09
Nodes (69): MicDevice, load_lyric_style_from(), load_microphone_from(), load_output_device_from(), load_queue_limit_from(), load_saved_auto_queue(), load_saved_beat_counter_off(), load_saved_lyric_style() (+61 more)

### Community 4 - "cover.rs"
Cohesion: 0.06
Nodes (47): arc, BindGroup, Key, RenderPipeline, Sampler, Covers, covers_are_square(), decode() (+39 more)

### Community 5 - "server.rs"
Cohesion: 0.13
Nodes (49): ApiError, Html, api_collection(), api_control(), api_install_cancel(), api_install_retry(), api_ping(), api_playlist() (+41 more)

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

### Community 12 - "setup"
Cohesion: 0.14
Nodes (23): FontDefinitions, FontFamily, the_switch_can_be_clicked_anywhere(), begin_frame(), bold(), bold_family(), choice_sets_the_colours(), configure_fonts() (+15 more)

### Community 14 - "auto_queue.rs"
Cohesion: 0.12
Nodes (25): auto_queue_loop(), AutoQueue, failed_and_doubled_songs_are_taken_out(), Filler, found(), it_follows_a_chosen_song_until_it_is_turned_off(), live_queue_is_filled_and_topped_up(), new_songs_take_turns_between_all_picked_ones() (+17 more)

### Community 17 - "translate.rs"
Cohesion: 0.17
Nodes (24): Answer, ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small(), by_source(), is_han(), is_hangul() (+16 more)

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (24): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+16 more)

### Community 25 - "download_from_any"
Cohesion: 0.23
Nodes (14): check_cancelled(), download_audio(), download_from_any(), fetch_file(), fetch_segments(), is_download_blocked_error(), is_retryable_download_error(), Arc (+6 more)

### Community 26 - "queue.rs"
Cohesion: 0.15
Nodes (24): announces_the_song_that_will_really_play(), check_owner(), clean_name(), failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), is_prep_turn(), next_ready_song_is_on_stage_as_soon_as_the_last_one_ends() (+16 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (33): E, ExitStatus, IntoIterator, Output, InstallError, Self, Download, extract_archive() (+25 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (11): load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU32, AtomicU64, EqGains, Mutex (+3 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (52): AxumState, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code(), load_initial_state() (+44 more)

### Community 34 - "video.rs"
Cohesion: 0.05
Nodes (52): FrameWaker, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture (+44 more)

### Community 35 - "tests.rs"
Cohesion: 0.12
Nodes (31): a_full_quota_disables_results(), a_playable_song_shows_how_much_of_its_vocal_is_removed(), a_radio_is_shown_and_controlled_by_its_maker(), a_removed_library_falls_back_to_karaoke(), a_sung_song_is_asked_for_as_it_was(), added_songs_can_be_added_again(), an_opened_album_hides_the_results_behind_it(), download_status_shows_progress_and_time() (+23 more)

### Community 36 - "youtube.rs"
Cohesion: 0.15
Nodes (20): karaoke_query(), live_karaoke_lists_songs_that_load(), live_refused_sessions_are_replaced(), pick_song(), result(), Arc, CancellationToken, Innertube (+12 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.23
Nodes (17): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared, app_data_dir(), env_dir(), exe() (+9 more)

### Community 39 - "mpsc"
Cohesion: 0.05
Nodes (45): exit, mpsc, SongVideo, bind_port(), main(), print_headless_info(), Arc, Shared (+37 more)

### Community 40 - "widgets.rs"
Cohesion: 0.09
Nodes (53): PointerButton, candidate_row(), Ui, alpha(), badge(), centered_block(), centered_label(), centered_row() (+45 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (27): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), live_playlist_lists_songs(), live_search_resolve_and_download_audio(), live_video_stream_follows_quality() (+19 more)

### Community 42 - "PlayMode"
Cohesion: 0.08
Nodes (18): Collection, LyricWord, Playlist, PlayMode, Arc, Instant, Into, Option (+10 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.14
Nodes (19): Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Arc, Context, CreationContext (+11 more)

### Community 44 - "LyricsDialog"
Cohesion: 0.09
Nodes (37): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+29 more)

### Community 45 - "RadioPage"
Cohesion: 0.15
Nodes (14): live_radio_and_hits(), live_search_pages_corrects_and_opens_lists(), live_suggestions(), RadioPage, RadioStyle, Option, Playlist, SearchPage (+6 more)

### Community 46 - "EngineHandle"
Cohesion: 0.16
Nodes (5): EngineHandle, FnOnce, Receiver, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "player.rs"
Cohesion: 0.15
Nodes (17): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+9 more)

### Community 48 - "Judge"
Cohesion: 0.19
Nodes (7): Judge, real_songs_score_against_their_guide_melody(), Iterator, Self, Tally, tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score()

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.25
Nodes (19): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+11 more)

### Community 54 - "Tape"
Cohesion: 0.07
Nodes (42): DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, MicList, mono(), open_stream() (+34 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.12
Nodes (23): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+15 more)

### Community 56 - "media_session.rs"
Cohesion: 0.12
Nodes (26): MediaControlEvent, MediaControls, SeekDirection, Clock, handle(), Arc, CreationContext, Drop (+18 more)

### Community 57 - "sing.rs"
Cohesion: 0.21
Nodes (26): a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry(), fetch_range() (+18 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "midi/mod.rs"
Cohesion: 0.15
Nodes (25): Sheet, a_damaged_file_is_an_error_and_never_a_panic(), check_real(), emk_and_ncn_read_alike(), MidiSong, names(), names_fall_back_to_the_info_and_then_the_file(), read() (+17 more)

### Community 60 - "recommend.rs"
Cohesion: 0.12
Nodes (26): blend(), ids(), is_backing_track(), Known, lists_take_turns_without_repeats_or_sung_songs(), live_hits_have_songs_to_sing(), name_key(), Recommend (+18 more)

### Community 61 - "Lyrics"
Cohesion: 0.17
Nodes (15): Lyrics, a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option (+7 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.06
Nodes (78): Glyph, Mesh, blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total(), render() (+70 more)

### Community 63 - "microphone.rs"
Cohesion: 0.13
Nodes (20): a_constant_offset_is_not_a_voice(), an_older_test_cannot_change_a_newer_one(), Ear, hear(), Hearing, live_microphone_hears(), Microphone, MicTest (+12 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.06
Nodes (41): App(), Tab, TABS, Banners(), Cover(), Meta(), NameDialog(), NowBar() (+33 more)

### Community 65 - "Remote"
Cohesion: 0.08
Nodes (16): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+8 more)

### Community 66 - "pal"
Cohesion: 0.14
Nodes (47): RichText, beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group (+39 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.08
Nodes (52): a_clicked_suggestion_is_searched_for(), a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), key(), library() (+44 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "download.rs"
Cohesion: 0.22
Nodes (13): get, HeaderMap, router, an_interrupted_range_goes_on_where_it_stopped(), DownloadProgress, gated(), parse_total_from_content_range(), payload() (+5 more)

### Community 71 - "String"
Cohesion: 0.14
Nodes (30): Install, From, String, clean_line(), tail_text(), strip_ansi(), Collection, Deps (+22 more)

### Community 72 - "Value"
Cohesion: 0.15
Nodes (47): Value, is_valid_video_id(), a_radio_lists_its_songs_only(), a_radio_offers_styles_and_further_pages(), album(), answer(), appended(), arr() (+39 more)

### Community 73 - "Model"
Cohesion: 0.09
Nodes (16): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, Recommend (+8 more)

### Community 74 - "Client"
Cohesion: 0.16
Nodes (13): Spawn, Client, Conn, Ep, Box, Model, Option, Self (+5 more)

### Community 75 - "build.rs"
Cohesion: 0.35
Nodes (12): embed_windows_version(), env(), main(), modified(), npm(), Command, Option, Path (+4 more)

### Community 76 - "LyricLine"
Cohesion: 0.17
Nodes (23): BytesStart, attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync() (+15 more)

### Community 77 - "engine.rs"
Cohesion: 0.13
Nodes (27): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), EngineState, LoadedTrack, make_stretcher() (+19 more)

### Community 78 - "QrPanel"
Cohesion: 0.19
Nodes (15): check_row(), Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option (+7 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.12
Nodes (41): the_list_has_every_device_once_and_tells_them_apart(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button(), device(), device_list() (+33 more)

### Community 82 - "matching.rs"
Cohesion: 0.19
Nodes (17): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+9 more)

### Community 83 - "run_pipeline"
Cohesion: 0.20
Nodes (20): AcquireError, AsRef, P, acquire(), check_cancelled(), fmt_dur(), fmt_size(), prepare_song() (+12 more)

### Community 84 - "super"
Cohesion: 0.08
Nodes (35): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, Found, Query (+27 more)

### Community 85 - "separation.rs"
Cohesion: 0.20
Nodes (16): ordering, failed(), Job, next_job(), Arc, Handle, Model, Option (+8 more)

### Community 86 - "Incoming"
Cohesion: 0.12
Nodes (18): AsyncFnOnce, Condvar, End, an_unreadable_file_ends_the_download(), decode_into(), receive(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order() (+10 more)

### Community 87 - "genie.rs"
Cohesion: 0.25
Nodes (13): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option (+5 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.26
Nodes (12): call(), found(), Found, Instant, Option, PathBuf, Query, Vec (+4 more)

### Community 89 - "Shared"
Cohesion: 0.13
Nodes (19): Entry, check_soundfont(), Midi, MidiStatus, real_songs_go_from_the_folder_to_ready(), result_of(), Arc, CancellationToken (+11 more)

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "testing.rs"
Cohesion: 0.16
Nodes (14): chunk(), flat(), pack(), Parts, Arc, Drop, Path, PathBuf (+6 more)

### Community 92 - "files.rs"
Cohesion: 0.25
Nodes (20): all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), dir(), in_place(), installed() (+12 more)

### Community 93 - "beat/worker.rs"
Cohesion: 0.17
Nodes (16): a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model, Arc, OsString, Path (+8 more)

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
Cohesion: 0.12
Nodes (23): Singing, at(), Board, finish(), only_songs_sung_to_the_end_get_a_card(), original_vocal(), report(), Arc (+15 more)

### Community 98 - "Stems"
Cohesion: 0.08
Nodes (33): Model, Option, a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_song_can_be_used_while_it_arrives(), cross_fade(), Guide, Length, Live (+25 more)

### Community 99 - "output.rs"
Cohesion: 0.20
Nodes (20): Backend, Candidate, device_list(), init_audio(), init_null_audio(), Message, next_route(), null_info() (+12 more)

### Community 100 - "EqSetting"
Cohesion: 0.15
Nodes (14): I, EqSetting, Config, defaults_are_sane(), env_value(), help_text(), load_equalizer_from(), load_saved_equalizer() (+6 more)

### Community 101 - "Producer"
Cohesion: 0.15
Nodes (9): ChunkSender, Producer, Arc, AtomicBool, Drop, JoinHandle, Mutex, Self (+1 more)

### Community 102 - "judge.rs"
Cohesion: 0.18
Nodes (21): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), band(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), leftover(), level(), melody() (+13 more)

### Community 103 - "EngineSnapshot"
Cohesion: 0.35
Nodes (11): EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), long_names_stay_inside_the_corner(), opacity(), paint(), Rect (+3 more)

### Community 104 - "client.rs"
Cohesion: 0.25
Nodes (8): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Fake, OsString, run(), client(), Self

### Community 105 - "sing/worker.rs"
Cohesion: 0.15
Nodes (23): Complex32, Environment, SessionBuilder, cpu_session(), end_with_app(), lower_priority(), main(), Mdx (+15 more)

### Community 106 - "Station"
Cohesion: 0.12
Nodes (21): serialize, a_song_in_the_queue_is_not_added_again(), is_queued(), live_radio_starts_and_changes_style(), only_its_maker_and_the_host_control_it(), Radio, RadioDto, Arc (+13 more)

### Community 107 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), encode(), every(), get(), is_visible(), load() (+10 more)

### Community 108 - "CancellationToken"
Cohesion: 0.24
Nodes (14): backoff(), fetch_segment(), or_cancelled(), probe_stream(), RangePart, read_body(), AtomicU64, CancellationToken (+6 more)

### Community 109 - "Smf"
Cohesion: 0.13
Nodes (19): take(), a_track_that_claims_too_much_is_played_to_its_end(), byte(), Chunks, Chunks<'a>, Event, length(), Iterator (+11 more)

### Community 110 - "Retry"
Cohesion: 0.36
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.18
Nodes (21): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), refuses_a_song_of_hours(), render() (+13 more)

### Community 112 - "dto.rs"
Cohesion: 0.17
Nodes (17): FailedItemDto, MeDto, movable(), NowPlayingDto, progress_view(), QueueItemDto, QueueSnapshot, Deps (+9 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 114 - "Language"
Cohesion: 0.23
Nodes (8): answers_are_matched_line_by_line(), ask(), ask_blocking(), Language, read_answer(), Option, Self, Translation

### Community 115 - "Resampler"
Cohesion: 0.36
Nodes (5): keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler, Iterator, Self, Vec

### Community 116 - "beats.rs"
Cohesion: 0.20
Nodes (16): beat_loop(), beats_that_are_heard_soon_are_found_first(), Job, next_job(), Arc, Handle, HashMap, Option (+8 more)

### Community 117 - "egui"
Cohesion: 0.12
Nodes (19): egui, Screen, paint(), Context, Rect, handle_fullscreen(), idle(), Context (+11 more)

### Community 118 - "search"
Cohesion: 0.36
Nodes (8): escape(), parse(), results_are_read(), Found, Query, Vec, search(), tag()

### Community 119 - "AudioHost"
Cohesion: 0.20
Nodes (9): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, init_device_audio(), live_switching_between_devices(), locked(), Mutex, Receiver (+1 more)

### Community 120 - "emk.rs"
Cohesion: 0.23
Nodes (9): directory(), Info, Pack, Option, Range, Self, Vec, the_melody_is_on_channel_9_unless_said_otherwise() (+1 more)

### Community 121 - "echo.rs"
Cohesion: 0.21
Nodes (12): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+4 more)

### Community 122 - "show"
Cohesion: 0.21
Nodes (20): add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card(), Arc (+12 more)

### Community 123 - ".enqueue_with_limit"
Cohesion: 0.44
Nodes (5): clip_or(), Arc, SearchResult, Self, Shared

### Community 124 - "Item"
Cohesion: 0.31
Nodes (8): deserialize, Item, request(), Found, Option, Query, Vec, search()

### Community 125 - "search"
Cohesion: 0.36
Nodes (7): found(), line(), Found, Option, Query, Vec, search()

### Community 126 - "ChildConn"
Cohesion: 0.13
Nodes (14): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+6 more)

### Community 127 - "LyricFont"
Cohesion: 0.40
Nodes (3): load_lyric_font_from(), load_saved_lyric_font(), LyricFont

### Community 128 - "Reactions"
Cohesion: 0.17
Nodes (8): cheers_are_rate_limited_and_expire(), Reactions, HashMap, Instant, Self, Vec, VecDeque, Shared

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (8): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 130 - "score.rs"
Cohesion: 0.18
Nodes (18): card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps(), icons_have_glyphs(), is_animating(), paint() (+10 more)

### Community 131 - "singing.rs"
Cohesion: 0.52
Nodes (6): paint(), Rect, Ui, View, show(), stays_inside_the_corner()

### Community 132 - "TranslationSetting"
Cohesion: 0.53
Nodes (6): load_saved_translation(), load_translation_from(), save_translation(), save_translation_to(), translation_is_off_until_chosen_and_remembers_the_language(), TranslationSetting

### Community 133 - "serve"
Cohesion: 0.67
Nodes (3): FnMut, Planar, serve()

### Community 134 - "LyricStyle"
Cohesion: 0.12
Nodes (25): RangeInclusive, controls(), percent(), Context, Id, Ui, View, sample() (+17 more)

### Community 135 - "Ytm"
Cohesion: 0.22
Nodes (10): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+2 more)

### Community 136 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

### Community 137 - "media.rs"
Cohesion: 0.36
Nodes (7): check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command(), stdio

### Community 138 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 140 - ".song_row"
Cohesion: 0.23
Nodes (12): HistoryPanel, row(), HistoryEntry, Option, Ui, View, radio_btn(), RowClick (+4 more)

### Community 141 - "GuiQueueItem"
Cohesion: 0.09
Nodes (40): Requests, auto_queue_switch(), empty_queue(), item(), place_tag(), queue_row(), Color32, Option (+32 more)

### Community 142 - "Switcher"
Cohesion: 0.23
Nodes (10): BufferSize, MixerDeviceSink, device_name(), find_device(), Playing, plays_on_the_best_device_there_is(), Route, Device (+2 more)

### Community 144 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 145 - "EngineSource"
Cohesion: 0.16
Nodes (12): ChannelCount, SampleRate, a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, Error, Iterator, Self (+4 more)

### Community 146 - "tunnel.rs"
Cohesion: 0.15
Nodes (25): ChildStderr, a_link_is_shown_while_it_works(), a_link_works_only_when_this_app_answers(), check_link(), End, extract_cloudflare_url(), is_error_line(), live_link_works() (+17 more)

### Community 148 - "deps.rs"
Cohesion: 0.43
Nodes (7): check_and_publish(), dependency_check_task(), refresh_dependencies(), Arc, Deps, Option, Shared

### Community 149 - "view.rs"
Cohesion: 0.11
Nodes (46): artist_text(), cover_url(), fmt_time(), key_text(), link_kind(), LinkKind, mode_hint(), mode_label() (+38 more)

### Community 150 - "thread"
Cohesion: 0.31
Nodes (9): Builder, KeepAwake, request(), Arc, Handle, Option, Shared, start() (+1 more)

### Community 151 - "soundfont.rs"
Cohesion: 0.80
Nodes (5): ensure_soundfont_ready(), install(), CancellationToken, PathBuf, Shared

## Knowledge Gaps
- **69 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+64 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `cover.rs`, `server.rs`, `installer/mod.rs`, `auto_queue.rs`, `translate.rs`, `download_from_any`, `queue.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `mpsc`, `widgets.rs`, `youtube/mod.rs`, `PlayMode`, `gui/mod.rs`, `LyricsDialog`, `RadioPage`, `EngineHandle`, `player.rs`, `stage.rs`, `Tape`, `media_session.rs`, `sing.rs`, `midi/mod.rs`, `recommend.rs`, `Lyrics`, `microphone.rs`, `Remote`, `pal`, `AddDialog`, `Value`, `Model`, `Client`, `build.rs`, `LyricLine`, `QrPanel`, `sound_controls.rs`, `matching.rs`, `run_pipeline`, `super`, `separation.rs`, `Incoming`, `genie.rs`, `musixmatch.rs`, `Shared`, `decode_stream`, `testing.rs`, `beat/worker.rs`, `window.rs`, `midi/lyrics.rs`, `recommend_panel.rs`, `scoring.rs`, `Stems`, `output.rs`, `EqSetting`, `EngineSnapshot`, `client.rs`, `sing/worker.rs`, `Station`, `browser.rs`, `CancellationToken`, `Smf`, `Retry`, `render.rs`, `dto.rs`, `BlockResampler`, `Language`, `beats.rs`, `egui`, `search`, `AudioHost`, `emk.rs`, `.enqueue_with_limit`, `Item`, `search`, `ChildConn`, `LyricFont`, `Reactions`, `score.rs`, `TranslationSetting`, `Ytm`, `media.rs`, `.song_row`, `GuiQueueItem`, `Switcher`, `.load_lyrics`, `EngineSource`, `tunnel.rs`, `view.rs`, `soundfont.rs`?**
  _High betweenness centrality (0.513) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `output.rs`, `String`, `engine.rs`, `EngineHandle`, `EngineSource`, `consumer.rs`, `Tape`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `Reactions`, `scoring.rs`, `video.rs`, `EqSetting`, `TranslationSetting`, `LyricStyle`, `String`, `installer/mod.rs`, `mpsc`, `Client`, `youtube.rs`, `RadioPage`, `EngineHandle`, `auto_queue.rs`, `Shared`, `queue.rs`, `microphone.rs`, `LyricFont`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._
- **Are the 105 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 105 INFERRED edges - model-reasoned connections that need verification._
- **Are the 64 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 64 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _69 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11990950226244344 - nodes in this community are weakly interconnected._