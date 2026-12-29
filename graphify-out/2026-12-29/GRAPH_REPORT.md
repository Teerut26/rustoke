# Graph Report - rustoke  (2026-12-29)

## Corpus Check
- 155 files · ~150,942 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3597 nodes · 10160 edges · 153 communities (135 shown, 18 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 715 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `c3806162`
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
- Lyrics
- gui/mod.rs
- lyrics/mod.rs
- Incoming
- EngineHandle
- show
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
- karaoke.rs
- Path
- SearchTab.tsx
- .update
- text
- devDependencies
- AddDialog
- compilerOptions
- output.rs
- String
- Value
- Model
- Client
- build.rs
- LyricLine
- engine.rs
- egui
- sound_controls.rs
- rustoke-remote
- matching.rs
- Ytm
- json
- run_pipeline
- LyricStyle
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
- .enqueue_with_limit
- Track
- EngineState
- YuvPicture
- separation.rs
- cover.rs
- sing/worker.rs
- .load_lyrics
- mic.rs
- util.rs
- Smf
- Retry
- render.rs
- score.rs
- BlockResampler
- tunnel.rs
- Resampler
- beats.rs
- ChildConn
- parse_lrc
- AudioHost
- emk.rs
- echo.rs
- browser.rs
- EngineSource
- pal
- LyricsDialog
- Judge
- Config
- Reactions
- pitch.rs
- .paint
- singing.rs
- Analysis
- super
- download.rs
- .paint_sung
- control.rs
- ranged
- media.rs
- beat_counter.rs
- Language
- translation.rs
- Item
- deps.rs
- ThemeChoice
- paint_text
- translation_cache.rs
- LyricFont
- blurred
- PlayMode
- row
- TranslationSetting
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
9. `heading()` - 40 edges
10. `saved_settings_path()` - 39 edges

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
- 2-file cycle: `src/state/auto_queue.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 2-file cycle: `src/config.rs -> src/state/translation.rs -> src/config.rs`
- 2-file cycle: `src/audio/consumer.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/lyrics/translation_cache.rs -> src/lyrics/translate.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 3-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/model.rs -> src/installer/sing.rs`
- 4-file cycle: `src/config.rs -> src/state/translation.rs -> src/state/queue.rs -> src/state/auto_queue.rs -> src/config.rs`
- 4-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/library.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/lyrics.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`

## Communities (153 total, 18 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (41): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+33 more)

### Community 1 - "Shared"
Cohesion: 0.05
Nodes (26): AsyncMutex, Semaphore, detect_local_ip(), Arc, AtomicBool, AtomicUsize, CancellationToken, Default (+18 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.13
Nodes (34): Slider, a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi() (+26 more)

### Community 3 - "config.rs"
Cohesion: 0.13
Nodes (35): load_saved_auto_queue(), load_saved_beat_counter_off(), load_saved_equalizer(), load_saved_reactions_off(), load_saved_score_secs(), load_saved_scoring_off(), load_saved_stage_qr(), load_saved_use_lan_link() (+27 more)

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

### Community 12 - "setup"
Cohesion: 0.16
Nodes (18): FontDefinitions, FontFamily, begin_frame(), bold_family(), choice_sets_the_colours(), configure_fonts(), latin_font_precedes_icon_font(), lyric_colours_are_readable_in_both_themes() (+10 more)

### Community 14 - "auto_queue.rs"
Cohesion: 0.12
Nodes (24): auto_queue_loop(), AutoQueue, failed_and_doubled_songs_are_taken_out(), Filler, found(), live_queue_is_filled_and_topped_up(), new_songs_take_turns_between_all_picked_ones(), Arc (+16 more)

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
Cohesion: 0.17
Nodes (22): announces_the_song_that_will_really_play(), failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), is_prep_turn(), next_ready_song_is_on_stage_as_soon_as_the_last_one_ends(), owner_order(), pick_candidate() (+14 more)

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
Nodes (53): FrameWaker, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture (+45 more)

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
Cohesion: 0.07
Nodes (39): exit, mpsc, SongVideo, bind_port(), main(), print_headless_info(), Arc, Shared (+31 more)

### Community 40 - "widgets.rs"
Cohesion: 0.12
Nodes (40): PointerButton, badge(), centered_block(), centered_label(), centered_row(), Field, icon_btn(), icon_tab() (+32 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (29): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+21 more)

### Community 42 - "Lyrics"
Cohesion: 0.12
Nodes (16): Collection, Lyrics, LyricWord, Playlist, Arc, Instant, Option, PathBuf (+8 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.13
Nodes (19): Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Arc, Context, CreationContext (+11 more)

### Community 44 - "lyrics/mod.rs"
Cohesion: 0.21
Nodes (18): best(), candidate(), credit_lines_are_dropped(), drop_credits(), fetch_lyrics(), Found, gather(), live_every_provider() (+10 more)

### Community 45 - "Incoming"
Cohesion: 0.16
Nodes (14): Condvar, decode_into(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order(), End, Incoming, IncomingReader, Arc (+6 more)

### Community 46 - "EngineHandle"
Cohesion: 0.17
Nodes (5): EngineHandle, FnOnce, Receiver, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "show"
Cohesion: 0.24
Nodes (18): add_here(), install_card(), next_song(), notice_card(), notices(), option_card(), Arc, FnOnce (+10 more)

### Community 48 - "player.rs"
Cohesion: 0.15
Nodes (17): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+9 more)

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.25
Nodes (19): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+11 more)

### Community 54 - "Tape"
Cohesion: 0.15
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
Cohesion: 0.12
Nodes (25): blend(), ids(), is_backing_track(), Known, lists_take_turns_without_repeats_or_sung_songs(), live_hits_have_songs_to_sing(), name_key(), Recommend (+17 more)

### Community 61 - "view.rs"
Cohesion: 0.11
Nodes (44): added_message(), artist_text(), cover_url(), fmt_time(), key_text(), link_kind(), LinkKind, mode_hint() (+36 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.18
Nodes (23): blocks(), breaks_cover_the_intro_marked_silences_and_long_gaps(), dots_count_down_to_the_first_line_and_after_breaks(), every_letter_gets_its_own_glyphs(), every_style_draws_the_whole_song(), is_letter(), is_mark(), Letter (+15 more)

### Community 63 - "Path"
Cohesion: 0.15
Nodes (29): load_equalizer_from(), load_microphone_from(), load_output_device_from(), load_queue_limit_from(), load_saved_microphone(), load_saved_midi_folder(), load_saved_output_device(), load_saved_soundfont() (+21 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.07
Nodes (37): App(), Tab, TABS, Banners(), Cover(), Meta(), NameDialog(), NowBar() (+29 more)

### Community 65 - ".update"
Cohesion: 0.10
Nodes (14): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+6 more)

### Community 66 - "text"
Cohesion: 0.14
Nodes (44): RichText, beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group (+36 more)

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
Cohesion: 0.16
Nodes (26): Install, From, String, clean_line(), tail_text(), strip_ansi(), Collection, Deps (+18 more)

### Community 72 - "Value"
Cohesion: 0.17
Nodes (44): Value, a_radio_lists_its_songs_only(), album(), answer(), appended(), arr(), Artist, chart() (+36 more)

### Community 73 - "Model"
Cohesion: 0.10
Nodes (16): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, Recommend (+8 more)

### Community 74 - "Client"
Cohesion: 0.10
Nodes (23): Spawn, Found, Query, Vec, a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Client (+15 more)

### Community 75 - "build.rs"
Cohesion: 0.36
Nodes (11): env(), main(), modified(), npm(), Command, Option, Path, run() (+3 more)

### Community 76 - "LyricLine"
Cohesion: 0.13
Nodes (30): BytesStart, found(), line(), Found, Option, Query, Vec, search() (+22 more)

### Community 77 - "engine.rs"
Cohesion: 0.15
Nodes (21): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), LoadedTrack, make_stretcher(), pitch_ratio() (+13 more)

### Community 78 - "egui"
Cohesion: 0.12
Nodes (24): egui, missing_dependencies(), Vec, Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel (+16 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.11
Nodes (42): the_list_has_every_device_once_and_tells_them_apart(), the_switch_can_be_clicked_anywhere(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button(), device() (+34 more)

### Community 82 - "matching.rs"
Cohesion: 0.19
Nodes (17): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+9 more)

### Community 83 - "Ytm"
Cohesion: 0.23
Nodes (10): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+2 more)

### Community 84 - "json"
Cohesion: 0.10
Nodes (28): Found, Query, Vec, search(), Found, Option, Query, Vec (+20 more)

### Community 85 - "run_pipeline"
Cohesion: 0.20
Nodes (20): AcquireError, AsRef, P, acquire(), check_cancelled(), fmt_dur(), fmt_size(), prepare_song() (+12 more)

### Community 86 - "LyricStyle"
Cohesion: 0.21
Nodes (8): load_lyric_style_from(), load_saved_lyric_style(), LyricPreset, LyricStyle, presets_are_in_range_and_told_apart(), Default, Option, Self

### Community 87 - "genie.rs"
Cohesion: 0.27
Nodes (12): link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option, Query (+4 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.26
Nodes (12): call(), found(), Found, Instant, Option, PathBuf, Query, Vec (+4 more)

### Community 89 - "Shared"
Cohesion: 0.12
Nodes (20): Entry, library_hint(), check_soundfont(), Midi, MidiStatus, real_songs_go_from_the_folder_to_ready(), result_of(), Arc (+12 more)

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
Cohesion: 0.14
Nodes (20): MicDevice, a_constant_offset_is_not_a_voice(), an_older_test_cannot_change_a_newer_one(), Ear, hear(), Hearing, live_microphone_hears(), Microphone (+12 more)

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "midi/lyrics.rs"
Cohesion: 0.13
Nodes (22): a_letter_is_sung_until_its_time(), a_line_starts_when_the_file_says(), blank_lines_and_outer_spaces_take_their_times_along(), decode_cp874(), is_mark(), lead_in(), Letter, letter_times() (+14 more)

### Community 96 - "recommend_panel.rs"
Cohesion: 0.20
Nodes (21): Action, both_layouts_fit_and_their_buttons_work(), click(), empty_note(), frame(), page(), pages_move_on_and_start_over(), RecommendPanel (+13 more)

### Community 97 - "scoring.rs"
Cohesion: 0.12
Nodes (22): at(), Board, finish(), only_songs_sung_to_the_end_get_a_card(), original_vocal(), report(), Arc, AtomicBool (+14 more)

### Community 98 - "Stems"
Cohesion: 0.08
Nodes (33): Model, Option, a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_song_can_be_used_while_it_arrives(), cross_fade(), Guide, Length, Live (+25 more)

### Community 99 - ".enqueue_with_limit"
Cohesion: 0.44
Nodes (5): clip_or(), Arc, SearchResult, Self, Shared

### Community 100 - "Track"
Cohesion: 0.13
Nodes (14): BTreeSet, Beat, Beats, Mono, Now, Arc, AtomicBool, Mutex (+6 more)

### Community 101 - "EngineState"
Cohesion: 0.12
Nodes (15): ChunkSender, EngineState, produce_chunk(), Produced, Producer, producer_loop(), Arc, AtomicBool (+7 more)

### Community 102 - "YuvPicture"
Cohesion: 0.19
Nodes (15): BindGroup, RenderPipeline, Sampler, converts_bt709_colours(), first_pixel(), render_state(), Drop, Option (+7 more)

### Community 103 - "separation.rs"
Cohesion: 0.20
Nodes (16): ordering, failed(), Job, next_job(), Arc, Handle, Model, Option (+8 more)

### Community 104 - "cover.rs"
Cohesion: 0.11
Nodes (30): Key, Covers, covers_are_square(), decode(), download(), Entry, install(), make_room() (+22 more)

### Community 105 - "sing/worker.rs"
Cohesion: 0.07
Nodes (43): Complex32, Environment, SessionBuilder, a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model (+35 more)

### Community 106 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 107 - "mic.rs"
Cohesion: 0.15
Nodes (18): DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, MicList, open_stream(), Arc (+10 more)

### Community 108 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 109 - "Smf"
Cohesion: 0.15
Nodes (18): Option, take(), a_track_that_claims_too_much_is_played_to_its_end(), byte(), Chunks, Event, length(), Option (+10 more)

### Community 110 - "Retry"
Cohesion: 0.33
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.18
Nodes (21): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), refuses_a_song_of_hours(), render() (+13 more)

### Community 112 - "score.rs"
Cohesion: 0.16
Nodes (19): arc, card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps(), icons_have_glyphs(), is_animating() (+11 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 114 - "tunnel.rs"
Cohesion: 0.32
Nodes (10): extract_cloudflare_url(), is_error_line(), publish(), Arc, Option, Shared, run_tunnel(), supervise() (+2 more)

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
Cohesion: 0.10
Nodes (41): Ui, paint(), Context, Rect, candidate_row(), Ui, Requests, auto_queue_switch() (+33 more)

### Community 125 - "LyricsDialog"
Cohesion: 0.19
Nodes (16): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+8 more)

### Community 126 - "Judge"
Cohesion: 0.11
Nodes (28): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), band(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), Judge, leftover(), level() (+20 more)

### Community 127 - "Config"
Cohesion: 0.18
Nodes (11): I, Config, defaults_are_sane(), env_value(), help_text(), parse_headless_no_tunnel(), parse_port(), parse_port_flag() (+3 more)

### Community 128 - "Reactions"
Cohesion: 0.17
Nodes (10): clean_name(), cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec (+2 more)

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (8): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 130 - ".paint"
Cohesion: 0.18
Nodes (15): a_translation_makes_room_under_its_line(), Block, galley_key(), Laid, layout(), percent(), Arc, FontId (+7 more)

### Community 131 - "singing.rs"
Cohesion: 0.46
Nodes (7): paint(), Rect, Ui, View, show(), stays_inside_the_corner(), Singing

### Community 132 - "Analysis"
Cohesion: 0.33
Nodes (6): Analysis, Arrived, Option, Range, the_part_being_sung_is_analysed_as_soon_as_it_is_there(), Window

### Community 133 - "super"
Cohesion: 0.18
Nodes (18): RangeInclusive, controls(), percent(), Context, Id, Ui, View, sample() (+10 more)

### Community 134 - "download.rs"
Cohesion: 0.20
Nodes (18): AsyncFnOnce, get, router, an_interrupted_range_goes_on_where_it_stopped(), an_unreadable_file_ends_the_download(), check_cancelled(), download_audio(), download_from_any() (+10 more)

### Community 135 - ".paint_sung"
Cohesion: 0.22
Nodes (12): Bezier, count_levels(), lerp(), letter_lift(), letter_wave(), letters_light_in_turn_and_settle(), LineLook, paint_count() (+4 more)

### Community 136 - "control.rs"
Cohesion: 0.24
Nodes (5): Control, Self, Song, Shared, shift()

### Community 137 - "ranged"
Cohesion: 0.36
Nodes (9): HeaderMap, gated(), parse_total_from_content_range(), payload(), plain(), probe_only(), ranged(), Response (+1 more)

### Community 138 - "media.rs"
Cohesion: 0.36
Nodes (7): serialize, check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command()

### Community 139 - "beat_counter.rs"
Cohesion: 0.40
Nodes (9): paint(), Duration, Option, Rect, Song, Ui, View, show() (+1 more)

### Community 140 - "Language"
Cohesion: 0.19
Nodes (11): answers_are_matched_line_by_line(), ask(), ask_blocking(), Language, read_answer(), HashMap, Option, Self (+3 more)

### Community 141 - "translation.rs"
Cohesion: 0.23
Nodes (14): a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option, PathBuf (+6 more)

### Community 142 - "Item"
Cohesion: 0.14
Nodes (14): deserialize, mono(), ExactSizeIterator, T, Item, request(), Found, Option (+6 more)

### Community 143 - "deps.rs"
Cohesion: 0.43
Nodes (7): check_and_publish(), dependency_check_task(), refresh_dependencies(), Arc, Deps, Option, Shared

### Community 144 - "ThemeChoice"
Cohesion: 0.33
Nodes (3): load_saved_theme(), load_theme_from(), ThemeChoice

### Community 145 - "paint_text"
Cohesion: 0.23
Nodes (14): Glyph, Mesh, filled_mesh(), paint_text(), picture(), Place, push_quad(), push_swept() (+6 more)

### Community 146 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

### Community 147 - "LyricFont"
Cohesion: 0.33
Nodes (4): load_lyric_font_from(), load_saved_lyric_font(), lyric(), LyricFont

### Community 148 - "blurred"
Cohesion: 0.23
Nodes (13): blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total(), render(), ColorImage, Context (+5 more)

### Community 149 - "PlayMode"
Cohesion: 0.18
Nodes (3): PlayMode, Into, Self

### Community 150 - "row"
Cohesion: 0.42
Nodes (6): HistoryPanel, row(), HistoryEntry, Option, Ui, View

### Community 151 - "TranslationSetting"
Cohesion: 0.53
Nodes (6): load_saved_translation(), load_translation_from(), save_translation(), save_translation_to(), translation_is_off_until_chosen_and_remembers_the_language(), TranslationSetting

### Community 152 - "soundfont.rs"
Cohesion: 0.80
Nodes (5): ensure_soundfont_ready(), install(), CancellationToken, PathBuf, Shared

## Knowledge Gaps
- **69 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+64 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `media_session.rs`, `server.rs`, `installer/mod.rs`, `auto_queue.rs`, `translate.rs`, `CancellationToken`, `queue.rs`, `process.rs`, `SnapshotShared`, `youtube_auth/mod.rs`, `video.rs`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `Lyrics`, `gui/mod.rs`, `lyrics/mod.rs`, `Incoming`, `EngineHandle`, `player.rs`, `stage.rs`, `.open_sink`, `sing.rs`, `midi/mod.rs`, `recommend.rs`, `view.rs`, `Path`, `.update`, `text`, `AddDialog`, `output.rs`, `Value`, `Model`, `Client`, `build.rs`, `LyricLine`, `engine.rs`, `egui`, `sound_controls.rs`, `matching.rs`, `Ytm`, `json`, `run_pipeline`, `genie.rs`, `musixmatch.rs`, `Shared`, `decode_stream`, `testing.rs`, `microphone.rs`, `window.rs`, `midi/lyrics.rs`, `recommend_panel.rs`, `scoring.rs`, `Stems`, `.enqueue_with_limit`, `Track`, `separation.rs`, `sing/worker.rs`, `.load_lyrics`, `mic.rs`, `Smf`, `Retry`, `render.rs`, `score.rs`, `BlockResampler`, `tunnel.rs`, `beats.rs`, `ChildConn`, `parse_lrc`, `AudioHost`, `emk.rs`, `browser.rs`, `EngineSource`, `pal`, `LyricsDialog`, `Config`, `Reactions`, `download.rs`, `control.rs`, `media.rs`, `Language`, `translation.rs`, `Item`, `ThemeChoice`, `LyricFont`, `PlayMode`, `TranslationSetting`, `soundfont.rs`?**
  _High betweenness centrality (0.483) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `EngineState`, `output.rs`, `String`, `EngineHandle`, `consumer.rs`, `Tape`, `EngineSource`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Why does `EngineSnapshot` connect `media_session.rs` to `scoring.rs`, `player_bar.rs`, `String`, `gui/mod.rs`, `EngineHandle`, `SnapshotShared`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Are the 101 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 101 INFERRED edges - model-reasoned connections that need verification._
- **Are the 62 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 62 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _69 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12313725490196079 - nodes in this community are weakly interconnected._