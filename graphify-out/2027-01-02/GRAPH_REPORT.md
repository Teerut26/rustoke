# Graph Report - rustoke  (2026-12-31)

## Corpus Check
- 163 files · ~161,106 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: .ttf 4, (none) 3, .plist 1)

## Summary
- 3829 nodes · 10886 edges · 139 communities (113 shown, 26 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 761 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `b7aca5bf`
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
- Stems
- rustoke
- setup
- EngineState
- auto_queue.rs
- History
- Switcher
- translate.rs
- LyricStyle
- .new
- thai.rs
- Client
- consumer.rs
- parse_lrc
- download.rs
- queue.rs
- process.rs
- SnapshotShared
- search
- PlayMode
- result_of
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
- ytm/mod.rs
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
- super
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
- .spawn
- build.rs
- LyricLine
- engine.rs
- QrPanel
- sound_controls.rs
- rustoke-remote
- matching.rs
- run_pipeline
- super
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
- Producer
- judge.rs
- client.rs
- sing/worker.rs
- Station
- browser.rs
- Smf
- Retry
- render.rs
- BlockResampler
- Language
- beats.rs
- search
- AudioHost
- emk.rs
- echo.rs
- show
- ChildConn
- Reactions
- pitch.rs
- score.rs
- singing.rs
- serve
- lyric_controls.rs
- Ytm
- translation_cache.rs
- media.rs
- util.rs
- GuiQueueItem
- GuiQueueItem
- .open_sink
- .load_lyrics
- EngineSource
- tunnel.rs
- view.rs
- thread
- soundfont.rs

## God Nodes (most connected - your core abstractions)
1. `pal()` - 109 edges
2. `text()` - 82 edges
3. `Shared` - 75 edges
4. `Stems` - 65 edges
5. `AddDialog` - 62 edges
6. `Client` - 59 edges
7. `EngineHandle` - 45 edges
8. `Value` - 43 edges
9. `saved_settings_path()` - 41 edges
10. `heading()` - 41 edges

## Surprising Connections (you probably didn't know these)
- `encode()` --references--> `String`  [EXTRACTED]
  web/wasm/src/browser.rs → src/installer/mod.rs
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs
- `device_poll_and_refresh_against_mock()` --calls--> `post()`  [INFERRED]
  src/youtube_auth/mod.rs → web/wasm/src/browser.rs
- `midi_sections_fit_and_say_what_was_found()` --calls--> `shown()`  [INFERRED]
  src/gui/settings_panel.rs → web/wasm/src/tests.rs
- `found()` --calls--> `shown()`  [INFERRED]
  src/lyrics/providers/musixmatch.rs → web/wasm/src/tests.rs

## Import Cycles
- 1-file cycle: `src/beat/worker.rs -> src/beat/worker.rs`
- 1-file cycle: `src/state/midi.rs -> src/state/midi.rs`
- 2-file cycle: `src/state/pipeline.rs -> src/state/youtube.rs -> src/state/pipeline.rs`
- 2-file cycle: `src/state/auto_queue.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 2-file cycle: `src/config.rs -> src/state/translation.rs -> src/config.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/lyrics/translation_cache.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/recommend_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/audio/consumer.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 2-file cycle: `src/gui/fade.rs -> src/gui/mod.rs -> src/gui/fade.rs`
- 3-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/model.rs -> src/installer/sing.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 3-file cycle: `src/state/youtube.rs -> src/youtube/streams.rs -> src/ytm/player.rs -> src/state/youtube.rs`
- 3-file cycle: `src/state/auto_queue.rs -> src/state/radio.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 3-file cycle: `src/gui/add_dialog.rs -> src/gui/recommend_panel.rs -> src/gui/mod.rs -> src/gui/add_dialog.rs`
- 4-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 4-file cycle: `src/config.rs -> src/state/translation.rs -> src/state/queue.rs -> src/state/auto_queue.rs -> src/config.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/library.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/lyrics.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`

## Communities (139 total, 26 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (33): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+25 more)

### Community 1 - "Shared"
Cohesion: 0.05
Nodes (3): LyricFont, ThemeChoice, Shared

### Community 2 - "player_bar.rs"
Cohesion: 0.15
Nodes (19): a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi(), popup_above() (+11 more)

### Community 3 - "config.rs"
Cohesion: 0.05
Nodes (90): MicDevice, Config, defaults_are_sane(), env_value(), help_text(), load_equalizer_from(), load_lyric_font_from(), load_lyric_style_from() (+82 more)

### Community 4 - "cover.rs"
Cohesion: 0.06
Nodes (18): Covers, covers_are_square(), decode(), download(), Entry, install(), make_room(), makes_room_without_what_is_shown() (+10 more)

### Community 5 - "server.rs"
Cohesion: 0.13
Nodes (35): api_collection(), api_control(), api_install_cancel(), api_install_retry(), api_ping(), api_playlist(), api_queue(), api_radio() (+27 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.10
Nodes (20): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+12 more)

### Community 7 - "installer/mod.rs"
Cohesion: 0.20
Nodes (13): cancel(), finish_failed(), finish_success(), install_missing(), install_tool(), InstallDto, InstallState, InstallStatus (+5 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "grid.rs"
Cohesion: 0.06
Nodes (37): a_bar_cut_short_starts_a_new_one(), around(), beats_of(), best_bar(), centre(), count(), even(), follow() (+29 more)

### Community 12 - "setup"
Cohesion: 0.14
Nodes (17): begin_frame(), bold(), bold_family(), choice_sets_the_colours(), configure_fonts(), latin_font_precedes_icon_font(), lyric(), lyric_bold() (+9 more)

### Community 13 - "EngineState"
Cohesion: 0.18
Nodes (6): EngineState, produce_chunk(), Produced, realtime_stretcher_starts_and_finishes(), Sound, Length

### Community 14 - "auto_queue.rs"
Cohesion: 0.12
Nodes (12): auto_queue_loop(), AutoQueue, failed_and_doubled_songs_are_taken_out(), Filler, found(), it_follows_a_chosen_song_until_it_is_turned_off(), live_queue_is_filled_and_topped_up(), new_songs_take_turns_between_all_picked_ones() (+4 more)

### Community 16 - "Switcher"
Cohesion: 0.23
Nodes (8): a_broken_device_is_tried_less_and_less_often(), device_list(), init_device_audio(), Message, OutputDevice, OutputStatus, Published, Switcher

### Community 17 - "translate.rs"
Cohesion: 0.20
Nodes (19): Answer, ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small(), by_source(), is_han(), is_hangul() (+11 more)

### Community 18 - "LyricStyle"
Cohesion: 0.18
Nodes (5): LyricColor, LyricLayout, LyricPreset, LyricStyle, presets_are_in_range_and_told_apart()

### Community 20 - "thai.rs"
Cohesion: 0.25
Nodes (7): BATCH, credit(), has_thai(), live_songs_are_titled_in_thai(), only_the_song_is_named_in_thai(), PATIENCE, thai_title()

### Community 21 - "Client"
Cohesion: 0.33
Nodes (3): Client, Conn, probe_open_range()

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (15): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+7 more)

### Community 24 - "parse_lrc"
Cohesion: 0.39
Nodes (4): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag()

### Community 25 - "download.rs"
Cohesion: 0.13
Nodes (17): an_interrupted_range_goes_on_where_it_stopped(), backoff(), check_cancelled(), download_audio(), download_from_any(), fetch_file(), fetch_segment(), fetch_segments() (+9 more)

### Community 26 - "queue.rs"
Cohesion: 0.07
Nodes (30): announces_the_song_that_will_really_play(), check_owner(), clean_name(), clip_or(), failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), is_prep_turn() (+22 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (15): Output, InstallError, Download, extract_archive(), failed(), failed_commands_report_their_output(), failure_detail(), format_mb() (+7 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (4): load_f32(), load_f64(), monotonic_secs(), SnapshotShared

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (31): device_poll_and_refresh_against_mock(), live_request_device_code(), load_initial_state(), mock_token(), MockState, old_tokens_file_without_client_fields_still_loads(), Phase, run_login() (+23 more)

### Community 34 - "video.rs"
Cohesion: 0.05
Nodes (31): ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture, PlayerCtl (+23 more)

### Community 35 - "tests.rs"
Cohesion: 0.13
Nodes (28): a_full_quota_disables_results(), a_playable_song_shows_how_much_of_its_vocal_is_removed(), a_radio_is_shown_and_controlled_by_its_maker(), a_removed_library_falls_back_to_karaoke(), a_sung_song_is_asked_for_as_it_was(), added_songs_can_be_added_again(), an_opened_album_hides_the_results_behind_it(), download_status_shows_progress_and_time() (+20 more)

### Community 36 - "youtube.rs"
Cohesion: 0.11
Nodes (18): SearchResult, fmt_size(), karaoke_query(), karaoke_query_appends_suffix_once(), live_karaoke_lists_songs_that_load(), live_refused_sessions_are_replaced(), NEW_SESSION_DELAY, pick_song() (+10 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (4): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install()

### Community 38 - "paths.rs"
Cohesion: 0.23
Nodes (12): cloudflared_asset(), cloudflared_asset_is_known(), install(), app_data_dir(), env_dir(), exe(), managed_cloudflared_path(), managed_ffmpeg_path() (+4 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.19
Nodes (5): a_song_cut_off_while_playing_is_downloaded_again(), director_loop(), NotStarted, Shared, Cmd

### Community 40 - "widgets.rs"
Cohesion: 0.09
Nodes (39): list_height(), candidate_row(), alpha(), pal(), badge(), centered_block(), centered_label(), centered_row() (+31 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (21): extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs(), live_search_resolve_and_download_audio() (+13 more)

### Community 42 - "src/model.rs"
Cohesion: 0.16
Nodes (4): LyricWord, sing_ms(), Song, SongStatus

### Community 43 - "gui/mod.rs"
Cohesion: 0.10
Nodes (8): Fade, fades_in_once_per_page(), Page, repaint_delay(), RustokeApp, Tab, View, StageWindow

### Community 44 - "LyricsDialog"
Cohesion: 0.11
Nodes (17): Busy, LyricsDialog, Msg, best(), candidate(), credit_lines_are_dropped(), drop_credits(), fetch_lyrics() (+9 more)

### Community 45 - "ytm/mod.rs"
Cohesion: 0.10
Nodes (21): Collection, Playlist, SearchKind, SearchPage, Spelling, ALBUMS, ARTISTS, COMMUNITY_PLAYLISTS (+13 more)

### Community 46 - "EngineHandle"
Cohesion: 0.18
Nodes (3): EngineHandle, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "player.rs"
Cohesion: 0.15
Nodes (11): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+3 more)

### Community 48 - "Judge"
Cohesion: 0.18
Nodes (7): band(), Judge, Noise, real_songs_score_against_their_guide_melody(), room(), tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score()

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.25
Nodes (9): header(), lyrics_view(), show(), show_display(), shown_translation(), song_meta(), timing_buttons(), title_and_buttons() (+1 more)

### Community 54 - "Tape"
Cohesion: 0.07
Nodes (21): automatic_device(), built_in_likeness(), device_name(), Mic, MicList, mono(), open_stream(), the_built_in_microphone_is_preferred() (+13 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.11
Nodes (19): a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band, broken_gains_do_no_harm() (+11 more)

### Community 56 - "media_session.rs"
Cohesion: 0.06
Nodes (28): EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), long_names_stay_inside_the_corner(), opacity(), paint(), show() (+20 more)

### Community 57 - "sing.rs"
Cohesion: 0.21
Nodes (18): a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry(), fetch_range() (+10 more)

### Community 58 - "super"
Cohesion: 0.06
Nodes (28): Item, request(), search(), keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors() (+20 more)

### Community 59 - "midi/mod.rs"
Cohesion: 0.15
Nodes (16): Sheet, a_damaged_file_is_an_error_and_never_a_panic(), check_real(), emk_and_ncn_read_alike(), MidiSong, names(), names_fall_back_to_the_info_and_then_the_file(), read() (+8 more)

### Community 60 - "recommend.rs"
Cohesion: 0.12
Nodes (15): blend(), ids(), is_backing_track(), Known, lists_take_turns_without_repeats_or_sung_songs(), live_hits_have_songs_to_sing(), name_key(), Recommend (+7 more)

### Community 61 - "Lyrics"
Cohesion: 0.17
Nodes (10): Lyrics, a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Shared, step(), the_song_playing_goes_first_and_each_is_done_once_per_language() (+2 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.06
Nodes (54): blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total(), render(), a_translation_has_its_own_size_up_to_that_of_its_line(), a_translation_makes_room_under_its_line() (+46 more)

### Community 63 - "microphone.rs"
Cohesion: 0.13
Nodes (13): a_constant_offset_is_not_a_voice(), an_older_test_cannot_change_a_newer_one(), Ear, hear(), Hearing, live_microphone_hears(), Microphone, MicTest (+5 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.07
Nodes (52): App(), Tab, TABS, Banners(), Cover(), Meta(), NameDialog(), NowBar() (+44 more)

### Community 65 - "Remote"
Cohesion: 0.08
Nodes (5): App, is_picked_video(), Refresh, Remote, added_message()

### Community 66 - "pal"
Cohesion: 0.14
Nodes (31): beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group, group_tabs() (+23 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.08
Nodes (26): a_clicked_suggestion_is_searched_for(), a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), key(), library() (+18 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "download.rs"
Cohesion: 0.36
Nodes (6): gated(), parse_total_from_content_range(), payload(), plain(), probe_only(), ranged()

### Community 71 - "String"
Cohesion: 0.14
Nodes (21): String, clean_line(), tail_text(), strip_ansi(), Collection, Deps, FailedItem, HistoryEntry (+13 more)

### Community 72 - "Value"
Cohesion: 0.13
Nodes (45): a_radio_lists_its_songs_only(), a_radio_offers_styles_and_further_pages(), album(), answer(), appended(), arr(), artist(), chart() (+37 more)

### Community 73 - "Model"
Cohesion: 0.09
Nodes (4): Model, PlaylistInfo, Tone, looks_like_url()

### Community 75 - "build.rs"
Cohesion: 0.35
Nodes (8): embed_windows_version(), env(), main(), modified(), npm(), run(), version(), watch()

### Community 76 - "LyricLine"
Cohesion: 0.17
Nodes (17): attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync(), parse_ttml() (+9 more)

### Community 77 - "engine.rs"
Cohesion: 0.21
Nodes (14): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), LoadedTrack, make_stretcher(), pitch_ratio() (+6 more)

### Community 78 - "QrPanel"
Cohesion: 0.10
Nodes (12): paint(), check_row(), Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, scan_hint() (+4 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.12
Nodes (31): the_switch_can_be_clicked_anywhere(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button(), device(), device_list() (+23 more)

### Community 82 - "matching.rs"
Cohesion: 0.19
Nodes (12): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+4 more)

### Community 83 - "run_pipeline"
Cohesion: 0.22
Nodes (9): acquire(), check_cancelled(), fmt_dur(), prepare_song(), run_pipeline(), Shared, song_log(), spawn_lyrics() (+1 more)

### Community 84 - "super"
Cohesion: 0.11
Nodes (17): search(), found(), line(), search(), json(), names(), string(), text() (+9 more)

### Community 86 - "Incoming"
Cohesion: 0.12
Nodes (9): an_unreadable_file_ends_the_download(), decode_into(), receive(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order(), End, Incoming, IncomingReader (+1 more)

### Community 87 - "genie.rs"
Cohesion: 0.25
Nodes (9): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), search(), search_rows_and_lyrics_are_read() (+1 more)

### Community 88 - "musixmatch.rs"
Cohesion: 0.26
Nodes (6): call(), found(), search(), subtitles(), Token, token_file()

### Community 89 - "Shared"
Cohesion: 0.16
Nodes (7): library_hint(), Guide, check_soundfont(), Midi, MidiStatus, real_songs_go_from_the_folder_to_ready(), Shared

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (10): any_channel_count_becomes_stereo(), Codec, decode_stream(), failed(), parse_pcm_f32le_stereo(), pcm_f32le_stereo_parsing(), push_stereo(), resampling_in_pieces_keeps_the_pitch_length_and_timing() (+2 more)

### Community 91 - "testing.rs"
Cohesion: 0.16
Nodes (7): chunk(), flat(), pack(), Parts, soundfont(), TempDir, wav()

### Community 92 - "files.rs"
Cohesion: 0.25
Nodes (15): all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), dir(), in_place(), installed() (+7 more)

### Community 93 - "beat/worker.rs"
Cohesion: 0.17
Nodes (8): a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model, to_hz(), to_mel(), Worker

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (4): open(), pick_adapter(), rank(), run()

### Community 95 - "midi/lyrics.rs"
Cohesion: 0.14
Nodes (18): a_letter_is_sung_until_its_time(), a_line_starts_when_the_file_says(), blank_lines_and_outer_spaces_take_their_times_along(), decode_cp874(), is_mark(), lead_in(), Letter, letter_times() (+10 more)

### Community 96 - "recommend_panel.rs"
Cohesion: 0.20
Nodes (11): Action, both_layouts_fit_and_their_buttons_work(), click(), empty_note(), frame(), page(), pages_move_on_and_start_over(), RecommendPanel (+3 more)

### Community 97 - "scoring.rs"
Cohesion: 0.12
Nodes (13): at(), Board, finish(), only_songs_sung_to_the_end_get_a_card(), original_vocal(), report(), scorable(), score_loop() (+5 more)

### Community 98 - "Stems"
Cohesion: 0.14
Nodes (12): Model, a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_song_can_be_used_while_it_arrives(), cross_fade(), Live, read_frames(), regions_are_made_from_the_playing_position_on(), segments_fade_into_each_other() (+4 more)

### Community 99 - "output.rs"
Cohesion: 0.20
Nodes (11): Candidate, find_device(), init_audio(), init_null_audio(), next_route(), null_info(), Playing, plays_on_the_best_device_there_is() (+3 more)

### Community 101 - "Producer"
Cohesion: 0.15
Nodes (3): Producer, producer_loop(), VocalTrack

### Community 102 - "judge.rs"
Cohesion: 0.21
Nodes (14): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), leftover(), level(), melody(), Moment (+6 more)

### Community 104 - "client.rs"
Cohesion: 0.29
Nodes (7): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Fake, run(), threads(), client()

### Community 105 - "sing/worker.rs"
Cohesion: 0.15
Nodes (11): cpu_session(), end_with_app(), lower_priority(), main(), Mdx, on_cpu(), open_runtime(), resample() (+3 more)

### Community 106 - "Station"
Cohesion: 0.12
Nodes (10): a_song_in_the_queue_is_not_added_again(), is_queued(), live_radio_starts_and_changes_style(), only_its_maker_and_the_host_control_it(), Radio, RadioDto, Shared, Station (+2 more)

### Community 107 - "browser.rs"
Cohesion: 0.20
Nodes (13): after(), confirm(), encode(), every(), get(), is_visible(), load(), new_client_id() (+5 more)

### Community 109 - "Smf"
Cohesion: 0.13
Nodes (15): take(), a_track_that_claims_too_much_is_played_to_its_end(), byte(), Chunks, Chunks<'a>, Event, length(), Smf (+7 more)

### Community 111 - "render.rs"
Cohesion: 0.18
Nodes (12): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), refuses_a_song_of_hours(), render() (+4 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (5): BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), tone()

### Community 114 - "Language"
Cohesion: 0.19
Nodes (8): answers_are_matched_line_by_line(), ask(), ask_blocking(), Language, read_answer(), shipped(), Translation, translations_that_came_with_the_lyrics_win()

### Community 116 - "beats.rs"
Cohesion: 0.20
Nodes (6): beat_loop(), beats_that_are_heard_soon_are_found_first(), Job, next_job(), Source, wait_after_failure()

### Community 118 - "search"
Cohesion: 0.36
Nodes (5): escape(), parse(), results_are_read(), search(), tag()

### Community 119 - "AudioHost"
Cohesion: 0.18
Nodes (6): a_silent_host_remembers_the_choice(), AudioHost, Backend, live_switching_between_devices(), locked(), NullOutput

### Community 120 - "emk.rs"
Cohesion: 0.23
Nodes (5): directory(), Info, Pack, the_melody_is_on_channel_9_unless_said_otherwise(), unpacking_stops_at_the_limit()

### Community 121 - "echo.rs"
Cohesion: 0.21
Nodes (5): cancel(), find_delay(), Frames, solve(), through()

### Community 122 - "show"
Cohesion: 0.21
Nodes (10): add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card(), show() (+2 more)

### Community 128 - "Reactions"
Cohesion: 0.18
Nodes (4): cheers_are_rate_limited_and_expire(), Reaction, Reactions, Shared

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (4): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder

### Community 130 - "score.rs"
Cohesion: 0.18
Nodes (11): card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps(), icons_have_glyphs(), is_animating(), paint() (+3 more)

### Community 131 - "singing.rs"
Cohesion: 0.29
Nodes (5): paint(), show(), stays_inside_the_corner(), Tally, Singing

### Community 134 - "lyric_controls.rs"
Cohesion: 0.25
Nodes (11): controls(), percent(), sample(), save_when_settled(), show(), showing_the_controls_changes_nothing(), swatches(), translation_size() (+3 more)

### Community 135 - "Ytm"
Cohesion: 0.13
Nodes (15): between(), between_finds_page_values(), CallError, CONSENT, ENGLISH, FALLBACK_VERSION, FRESH_FOR, network_error() (+7 more)

### Community 136 - "translation_cache.rs"
Cohesion: 0.42
Nodes (6): file(), keeps_what_is_used_and_fits(), load(), store(), sweep(), sweep_to()

### Community 137 - "media.rs"
Cohesion: 0.36
Nodes (4): check_dependencies(), CmdError, Deps, run_command()

### Community 140 - "GuiQueueItem"
Cohesion: 0.18
Nodes (16): LyricsTarget, Requests, auto_queue_switch(), empty_queue(), item(), place_tag(), queue_row(), show() (+8 more)

### Community 141 - "GuiQueueItem"
Cohesion: 0.08
Nodes (14): HistoryPanel, row(), Action, Action, card(), frame(), radio_btn(), RadioPanel (+6 more)

### Community 145 - "EngineSource"
Cohesion: 0.19
Nodes (7): a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, source(), the_song_goes_on_where_it_was_on_the_next_output(), the_source_never_ends_and_plays_what_is_loaded(), with_cause()

### Community 146 - "tunnel.rs"
Cohesion: 0.15
Nodes (16): a_link_is_shown_while_it_works(), a_link_works_only_when_this_app_answers(), check_link(), End, extract_cloudflare_url(), is_error_line(), live_link_works(), publish() (+8 more)

### Community 149 - "view.rs"
Cohesion: 0.11
Nodes (37): artist_text(), cover_url(), fmt_time(), key_text(), link_kind(), LinkKind, mode_hint(), mode_label() (+29 more)

## Knowledge Gaps
- **21 isolated node(s):** `Ytm`, `rustoke`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `lucide-react` (+16 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 653 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **26 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `server.rs`, `installer/mod.rs`, `Stems`, `EngineState`, `auto_queue.rs`, `History`, `Switcher`, `translate.rs`, `.new`, `Client`, `Option`, `parse_lrc`, `download.rs`, `queue.rs`, `process.rs`, `SnapshotShared`, `search`, `result_of`, `.search`, `youtube_auth/mod.rs`, `video.rs`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `src/model.rs`, `gui/mod.rs`, `LyricsDialog`, `ytm/mod.rs`, `EngineHandle`, `player.rs`, `stage.rs`, `Tape`, `media_session.rs`, `sing.rs`, `super`, `midi/mod.rs`, `recommend.rs`, `Lyrics`, `microphone.rs`, `Remote`, `pal`, `AddDialog`, `Model`, `.spawn`, `build.rs`, `LyricLine`, `QrPanel`, `sound_controls.rs`, `matching.rs`, `run_pipeline`, `super`, `.search_midi`, `Incoming`, `genie.rs`, `musixmatch.rs`, `Shared`, `decode_stream`, `testing.rs`, `beat/worker.rs`, `window.rs`, `midi/lyrics.rs`, `recommend_panel.rs`, `scoring.rs`, `Stems`, `output.rs`, `client.rs`, `sing/worker.rs`, `Station`, `browser.rs`, `Smf`, `Retry`, `render.rs`, `BlockResampler`, `Language`, `beats.rs`, `search`, `AudioHost`, `emk.rs`, `ChildConn`, `Reactions`, `score.rs`, `media.rs`, `GuiQueueItem`, `GuiQueueItem`, `.open_sink`, `.load_lyrics`, `EngineSource`, `tunnel.rs`, `view.rs`, `soundfont.rs`?**
  _High betweenness centrality (0.502) - this node is a cross-community bridge._
- **Are the 105 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 105 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ytm`, `rustoke`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _21 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11990950226244344 - nodes in this community are weakly interconnected._
- **Why does `Shared` connect `Shared` to `config.rs`, `installer/mod.rs`, `auto_queue.rs`, `History`, `LyricStyle`, `.new`, `Client`, `queue.rs`, `video.rs`, `youtube.rs`, `.open_video_streams`, `EngineHandle`, `equalizer.rs`, `microphone.rs`, `String`, `Shared`, `scoring.rs`, `.spawn_bg`, `Station`, `Reactions`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **Are the 64 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 64 INFERRED edges - model-reasoned connections that need verification._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.050980392156862744 - nodes in this community are weakly interconnected._