# Graph Report - rustoke  (2027-01-02)

## Corpus Check
- 170 files · ~180,819 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 4163 nodes · 11972 edges · 160 communities (152 shown, 8 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 818 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `34644541`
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
- player.rs
- rustoke
- setup
- saved_settings_path
- Filler
- state/lyric_sync.rs
- openthai.rs
- Lyrics
- super
- Path
- blur.rs
- Client
- consumer.rs
- youtube/mod.rs
- Incoming
- download_from_any
- queue.rs
- process.rs
- SnapshotShared
- Stems
- GuiQueueItem
- Config
- Ytm
- youtube_auth/mod.rs
- video.rs
- tests.rs
- youtube.rs
- install
- paths.rs
- mpsc
- widgets.rs
- radio_panel.rs
- align.rs
- gui/mod.rs
- lyrics/mod.rs
- .search_tab
- EngineHandle
- sing/files.rs
- Judge
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- Tape
- equalizer.rs
- media_session.rs
- sing.rs
- mic.rs
- midi/mod.rs
- song
- loudness.rs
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
- vite.config.ts
- matching.rs
- Resampler
- json
- installer/lyric_sync.rs
- egui
- genie.rs
- beat/worker.rs
- midi.rs
- sine
- testing.rs
- YuvPicture
- view.rs
- window.rs
- midi/lyrics.rs
- recommend_panel.rs
- scoring.rs
- EngineSnapshot
- output.rs
- search
- Producer
- judge.rs
- PlayMode
- thread
- sing/worker.rs
- Station
- browser.rs
- query
- Smf
- Retry
- render.rs
- ref:stylesheet:web/src/styles.css
- BlockResampler
- duration
- ref_react_dom
- beats.rs
- lyric_sync/mod.rs
- parse_lrc
- AudioHost
- emk.rs
- echo.rs
- show
- Track
- translation.rs
- musixmatch.rs
- ChildConn
- client.rs
- Option
- pitch.rs
- score.rs
- singing.rs
- streams.rs
- EngineSource
- Requests
- TranslationSetting
- Track
- Tongue
- util.rs
- phrases.rs
- Reactions
- VideoPlayer
- auto_queue.rs
- History
- Phrase
- .open_sink
- tunnel.rs
- Analysis
- beat_counter.rs
- text.rs
- .load_lyrics
- soundfont.rs
- YuvFrame
- search
- ActiveDecoder
- .new
- LyricFont
- Known
- .from_code
- .set_frame_waker

## God Nodes (most connected - your core abstractions)
1. `pal()` - 112 edges
2. `Shared` - 86 edges
3. `text()` - 85 edges
4. `Value` - 83 edges
5. `Stems` - 71 edges
6. `AddDialog` - 62 edges
7. `Client` - 59 edges
8. `saved_settings_path()` - 49 edges
9. `EngineHandle` - 46 edges
10. `heading()` - 45 edges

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
- 1-file cycle: `src/state/midi.rs -> src/state/midi.rs`
- 2-file cycle: `src/gui/fade.rs -> src/gui/mod.rs -> src/gui/fade.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/recommend_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/state/auto_queue.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 2-file cycle: `src/config.rs -> src/state/translation.rs -> src/config.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 2-file cycle: `src/audio/consumer.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 3-file cycle: `src/gui/add_dialog.rs -> src/gui/recommend_panel.rs -> src/gui/mod.rs -> src/gui/add_dialog.rs`
- 3-file cycle: `src/state/auto_queue.rs -> src/state/radio.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 3-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/model.rs -> src/installer/sing.rs`
- 4-file cycle: `src/config.rs -> src/state/translation.rs -> src/state/queue.rs -> src/state/auto_queue.rs -> src/config.rs`
- 4-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/library.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/lyrics.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`

## Communities (160 total, 8 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (41): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+33 more)

### Community 1 - "Shared"
Cohesion: 0.04
Nodes (29): AsyncMutex, Semaphore, ThemeChoice, detect_local_ip(), Arc, AtomicBool, AtomicUsize, CancellationToken (+21 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.14
Nodes (33): Slider, a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi() (+25 more)

### Community 3 - "config.rs"
Cohesion: 0.14
Nodes (28): save_auto_queue(), save_beat_counter_off(), save_lyric_style(), save_lyric_style_to(), save_lyric_sync_off(), save_lyric_writer(), save_lyric_writing_off(), save_normalize() (+20 more)

### Community 4 - "cover.rs"
Cohesion: 0.11
Nodes (30): Key, Covers, covers_are_square(), decode(), download(), Entry, install(), make_room() (+22 more)

### Community 5 - "server.rs"
Cohesion: 0.07
Nodes (65): ApiError, Html, max_playlist_songs, SearchKind, api_collection(), api_control(), api_install_cancel(), api_install_retry() (+57 more)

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

### Community 10 - "player.rs"
Cohesion: 0.14
Nodes (20): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), live_measured_loudness_agrees_with_youtube() (+12 more)

### Community 12 - "setup"
Cohesion: 0.12
Nodes (25): FontDefinitions, FontFamily, swatches(), icons_have_glyphs(), begin_frame(), bold(), bold_family(), choice_sets_the_colours() (+17 more)

### Community 13 - "saved_settings_path"
Cohesion: 0.10
Nodes (32): load_lyric_style_from(), load_lyric_writer_from(), load_normalize_from(), load_saved_auto_queue(), load_saved_beat_counter_off(), load_saved_lyric_style(), load_saved_lyric_sync_off(), load_saved_lyric_writer() (+24 more)

### Community 14 - "Filler"
Cohesion: 0.18
Nodes (13): Filler, live_queue_is_filled_and_topped_up(), Arc, From, Instant, Option, SearchResult, Self (+5 more)

### Community 15 - "state/lyric_sync.rs"
Cohesion: 0.25
Nodes (21): a_shift_by_hand_from_before_is_replaced_without_a_jump(), a_song_without_lyrics_gets_what_is_heard(), another_writer_starts_thai_lyrics_over(), apply(), follow(), largest_move(), length(), lines_already_shown_stay_and_the_rest_moves() (+13 more)

### Community 16 - "openthai.rs"
Cohesion: 0.12
Nodes (26): LineSegmenterBorrowed, threads(), every_band_is_centred(), fields(), LogMel, main(), Model, read_tokens() (+18 more)

### Community 17 - "Lyrics"
Cohesion: 0.14
Nodes (30): Answer, answers_are_matched_line_by_line(), ask(), ask_blocking(), ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small() (+22 more)

### Community 18 - "super"
Cohesion: 0.09
Nodes (32): json, RangeInclusive, controls(), percent(), Context, Id, Ui, View (+24 more)

### Community 19 - "Path"
Cohesion: 0.22
Nodes (19): MicDevice, load_equalizer_from(), load_microphone_from(), load_output_device_from(), load_queue_limit_from(), load_saved_equalizer(), load_saved_microphone(), load_saved_output_device() (+11 more)

### Community 20 - "blur.rs"
Cohesion: 0.15
Nodes (26): Fonts, FontsView, blurred(), Cache, Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total() (+18 more)

### Community 21 - "Client"
Cohesion: 0.19
Nodes (10): Spawn, Found, Query, Vec, Client, Conn, Box, Model (+2 more)

### Community 22 - "consumer.rs"
Cohesion: 0.17
Nodes (23): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+15 more)

### Community 23 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (29): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+21 more)

### Community 24 - "Incoming"
Cohesion: 0.12
Nodes (18): AsyncFnOnce, Condvar, End, an_unreadable_file_ends_the_download(), decode_into(), receive(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order() (+10 more)

### Community 25 - "download_from_any"
Cohesion: 0.16
Nodes (24): backoff(), check_cancelled(), download_audio(), download_from_any(), fetch_file(), fetch_segment(), fetch_segments(), or_cancelled() (+16 more)

### Community 26 - "queue.rs"
Cohesion: 0.06
Nodes (65): AcquireError, AsRef, P, acquire(), check_cancelled(), fmt_dur(), fmt_size(), prepare_song() (+57 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (32): E, ExitStatus, InstallError, Self, Download, extract_archive(), failed(), failed_commands_report_their_output() (+24 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.13
Nodes (13): load_f32(), load_f64(), load_known(), monotonic_secs(), AtomicBool, AtomicU32, AtomicU64, EqGains (+5 more)

### Community 29 - "Stems"
Cohesion: 0.08
Nodes (36): Model, Option, a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_part_of_the_vocal_is_there_once_all_of_it_is_made(), a_song_can_be_used_while_it_arrives(), cross_fade(), Guide, Length (+28 more)

### Community 30 - "GuiQueueItem"
Cohesion: 0.17
Nodes (19): FailedItemDto, GuiQueueItem, MeDto, movable(), NowPlayingDto, progress_view(), QueueItemDto, QueueSnapshot (+11 more)

### Community 31 - "Config"
Cohesion: 0.16
Nodes (13): I, Config, defaults_are_sane(), env_value(), help_text(), load_separation_model_from(), parse_headless_no_tunnel(), parse_port() (+5 more)

### Community 32 - "Ytm"
Cohesion: 0.21
Nodes (10): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+2 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (52): AxumState, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code(), load_initial_state() (+44 more)

### Community 34 - "video.rs"
Cohesion: 0.14
Nodes (17): broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, OpeningVideo, Picture, Child, ColorImage, Drop (+9 more)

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
Cohesion: 0.07
Nodes (37): exit, mpsc, SongVideo, bind_port(), main(), print_headless_info(), Arc, Shared (+29 more)

### Community 40 - "widgets.rs"
Cohesion: 0.11
Nodes (44): PointerButton, alpha(), badge(), centered_block(), centered_label(), centered_row(), Field, icon_btn() (+36 more)

### Community 41 - "radio_panel.rs"
Cohesion: 0.09
Nodes (30): HistoryPanel, row(), HistoryEntry, Option, Ui, View, Action, card() (+22 more)

### Community 42 - "align.rs"
Cohesion: 0.15
Nodes (38): hashmap, Lines, a_shift_of_the_whole_song_is_found(), each_part_of_a_song_can_be_off_differently(), Found, good_lyrics_stay_as_they_are(), judge(), Letter (+30 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.13
Nodes (19): Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Arc, Context, CreationContext (+11 more)

### Community 44 - "lyrics/mod.rs"
Cohesion: 0.10
Nodes (36): Ordering, Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context (+28 more)

### Community 45 - ".search_tab"
Cohesion: 0.21
Nodes (13): list_height(), Option, Ui, candidate_row(), Ui, choice_btn(), divider(), Button (+5 more)

### Community 46 - "EngineHandle"
Cohesion: 0.17
Nodes (5): EngineHandle, FnOnce, Receiver, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "sing/files.rs"
Cohesion: 0.23
Nodes (21): all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), dir(), in_place(), installed() (+13 more)

### Community 48 - "Judge"
Cohesion: 0.18
Nodes (8): Judge, real_songs_score_against_their_guide_melody(), Iterator, Self, Tally, tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score(), Singing

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.18
Nodes (22): by_ai(), header(), lyrics_view(), Context, Option, RenderState, Self, Shared (+14 more)

### Community 54 - "Tape"
Cohesion: 0.16
Nodes (21): a_reader_gets_what_is_written_after_it_once(), a_slow_reader_goes_on_from_the_newest(), nowhere_survives_the_tape(), read(), readers_do_not_disturb_each_other(), AtomicU64, Box, Default (+13 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.11
Nodes (24): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+16 more)

### Community 56 - "media_session.rs"
Cohesion: 0.12
Nodes (26): MediaControlEvent, MediaControls, SeekDirection, Clock, handle(), Arc, CreationContext, Drop (+18 more)

### Community 57 - "sing.rs"
Cohesion: 0.18
Nodes (29): range, a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_openthai_ready(), ensure_separation_ready(), Entry, fetch() (+21 more)

### Community 58 - "mic.rs"
Cohesion: 0.13
Nodes (19): DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, MicList, open_stream(), Arc (+11 more)

### Community 59 - "midi/mod.rs"
Cohesion: 0.17
Nodes (26): a_damaged_file_is_an_error_and_never_a_panic(), check_real(), emk_and_ncn_read_alike(), MidiSong, names(), names_fall_back_to_the_info_and_then_the_file(), read(), read_file() (+18 more)

### Community 60 - "song"
Cohesion: 0.14
Nodes (26): blend(), ids(), is_backing_track(), lists_take_turns_without_repeats_or_sung_songs(), live_hits_have_songs_to_sing(), Recommend, recommend_loop(), Recommendations (+18 more)

### Community 61 - "loudness.rs"
Cohesion: 0.13
Nodes (16): a_reference_tone_measures_what_the_standard_says(), Biquad, k_weighting(), lufs_of(), measure(), Meter, Normalize, pieces_measure_the_same_as_the_whole() (+8 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.07
Nodes (65): Glyph, Mesh, a_translation_has_its_own_size_up_to_that_of_its_line(), a_translation_makes_room_under_its_line(), Bezier, Block, blocks(), breaks_cover_the_intro_marked_silences_and_long_gaps() (+57 more)

### Community 63 - "microphone.rs"
Cohesion: 0.14
Nodes (19): a_constant_offset_is_not_a_voice(), an_older_test_cannot_change_a_newer_one(), Ear, hear(), Hearing, live_microphone_hears(), Microphone, MicTest (+11 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.06
Nodes (45): ref_lucide_react, ref_react, App(), Tab, TABS, Banners(), Cover(), Meta() (+37 more)

### Community 65 - "Remote"
Cohesion: 0.08
Nodes (15): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+7 more)

### Community 66 - "pal"
Cohesion: 0.14
Nodes (51): RichText, beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group (+43 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.08
Nodes (46): a_clicked_suggestion_is_searched_for(), a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), key(), library() (+38 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "download.rs"
Cohesion: 0.17
Nodes (17): get, HeaderMap, router, an_interrupted_range_goes_on_where_it_stopped(), DownloadProgress, gated(), is_download_blocked_error(), is_retryable_download_error() (+9 more)

### Community 71 - "String"
Cohesion: 0.13
Nodes (27): From, String, clean_line(), tail_text(), Sheet, strip_ansi(), Collection, Deps (+19 more)

### Community 72 - "Value"
Cohesion: 0.14
Nodes (50): Value, a_radio_lists_its_songs_only(), a_radio_offers_styles_and_further_pages(), album(), answer(), appended(), arr(), Artist (+42 more)

### Community 73 - "Model"
Cohesion: 0.09
Nodes (16): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, Recommend (+8 more)

### Community 74 - ".spawn"
Cohesion: 0.42
Nodes (3): Ep, Self, spawn_child()

### Community 75 - "build.rs"
Cohesion: 0.35
Nodes (12): embed_windows_version(), env(), main(), modified(), npm(), Command, Option, Path (+4 more)

### Community 76 - "LyricLine"
Cohesion: 0.17
Nodes (23): BytesStart, attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync() (+15 more)

### Community 77 - "engine.rs"
Cohesion: 0.12
Nodes (25): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), EngineState, LoadedTrack, make_stretcher() (+17 more)

### Community 78 - "QrPanel"
Cohesion: 0.19
Nodes (15): check_row(), Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option (+7 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.11
Nodes (47): the_list_has_every_device_once_and_tells_them_apart(), the_switch_can_be_clicked_anywhere(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button(), device() (+39 more)

### Community 81 - "vite.config.ts"
Cohesion: 0.50
Nodes (3): ref_vite, ref_vite_plugin_singlefile, ref_vitejs_plugin_react

### Community 82 - "matching.rs"
Cohesion: 0.19
Nodes (17): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+9 more)

### Community 83 - "Resampler"
Cohesion: 0.36
Nodes (5): keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler, Iterator, Self, Vec

### Community 84 - "json"
Cohesion: 0.13
Nodes (23): off(), Found, Query, Vec, search(), json(), names(), RequestBuilder (+15 more)

### Community 85 - "installer/lyric_sync.rs"
Cohesion: 0.42
Nodes (8): ensure_lyric_sync_ready(), fetch(), Asset, CancellationToken, Option, Path, Shared, unpack()

### Community 86 - "egui"
Cohesion: 0.11
Nodes (18): egui, Screen, paint(), Context, Rect, handle_fullscreen(), idle(), Context (+10 more)

### Community 87 - "genie.rs"
Cohesion: 0.25
Nodes (13): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option (+5 more)

### Community 88 - "beat/worker.rs"
Cohesion: 0.15
Nodes (20): a_tone_lands_in_its_band(), Band, LogMel, main(), mel_bands(), mel_step(), Model, Arc (+12 more)

### Community 89 - "midi.rs"
Cohesion: 0.08
Nodes (42): Entry, Request, library_hint(), a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready() (+34 more)

### Community 90 - "sine"
Cohesion: 0.08
Nodes (43): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+35 more)

### Community 91 - "testing.rs"
Cohesion: 0.14
Nodes (16): unpacking_stops_at_the_limit(), refuses_a_song_of_hours(), chunk(), flat(), pack(), Parts, Arc, Drop (+8 more)

### Community 92 - "YuvPicture"
Cohesion: 0.19
Nodes (15): BindGroup, RenderPipeline, Sampler, converts_bt709_colours(), first_pixel(), render_state(), Drop, Option (+7 more)

### Community 93 - "view.rs"
Cohesion: 0.19
Nodes (25): Install, Deps, Server, CollectionView, dep_warning(), FailedView, HistoryView, install() (+17 more)

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "midi/lyrics.rs"
Cohesion: 0.14
Nodes (21): a_letter_is_sung_until_its_time(), a_line_starts_when_the_file_says(), blank_lines_and_outer_spaces_take_their_times_along(), decode_cp874(), is_mark(), lead_in(), Letter, letter_times() (+13 more)

### Community 96 - "recommend_panel.rs"
Cohesion: 0.21
Nodes (21): Action, both_layouts_fit_and_their_buttons_work(), click(), empty_note(), frame(), page(), pages_move_on_and_start_over(), RecommendPanel (+13 more)

### Community 97 - "scoring.rs"
Cohesion: 0.12
Nodes (22): at(), Board, finish(), only_songs_sung_to_the_end_get_a_card(), original_vocal(), report(), Arc, AtomicBool (+14 more)

### Community 98 - "EngineSnapshot"
Cohesion: 0.35
Nodes (11): EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), long_names_stay_inside_the_corner(), opacity(), paint(), Rect (+3 more)

### Community 99 - "output.rs"
Cohesion: 0.15
Nodes (27): Backend, Candidate, device_list(), find_device(), init_audio(), init_null_audio(), Message, next_route() (+19 more)

### Community 100 - "search"
Cohesion: 0.33
Nodes (6): Found, Option, Query, Vec, search(), unpack()

### Community 101 - "Producer"
Cohesion: 0.17
Nodes (12): ChunkSender, Producer, producer_loop(), Arc, AtomicBool, Drop, JoinHandle, Mutex (+4 more)

### Community 102 - "judge.rs"
Cohesion: 0.19
Nodes (21): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), band(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), leftover(), level(), melody() (+13 more)

### Community 103 - "PlayMode"
Cohesion: 0.08
Nodes (19): preparing_label(), Collection, LyricWord, Playlist, PlayMode, Arc, Instant, Into (+11 more)

### Community 104 - "thread"
Cohesion: 0.31
Nodes (9): Builder, KeepAwake, request(), Arc, Handle, Option, Shared, start() (+1 more)

### Community 105 - "sing/worker.rs"
Cohesion: 0.13
Nodes (26): Complex32, Environment, SessionBuilder, cpu_session(), end_with_app(), lower_priority(), main(), Mdx (+18 more)

### Community 106 - "Station"
Cohesion: 0.13
Nodes (20): a_song_in_the_queue_is_not_added_again(), is_queued(), live_radio_starts_and_changes_style(), only_its_maker_and_the_host_control_it(), Radio, RadioDto, Arc, AtomicU64 (+12 more)

### Community 107 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), encode(), every(), get(), is_visible(), load() (+10 more)

### Community 109 - "Smf"
Cohesion: 0.16
Nodes (16): a_track_that_claims_too_much_is_played_to_its_end(), byte(), Chunks, Event, length(), Option, Self, Vec (+8 more)

### Community 110 - "Retry"
Cohesion: 0.33
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.19
Nodes (20): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), render(), rms() (+12 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 114 - "duration"
Cohesion: 0.13
Nodes (15): deserialize, duration, mono(), ExactSizeIterator, T, Item, request(), Found (+7 more)

### Community 116 - "beats.rs"
Cohesion: 0.20
Nodes (16): beat_loop(), Job, next_job(), Arc, Handle, HashMap, Option, Planar (+8 more)

### Community 117 - "lyric_sync/mod.rs"
Cohesion: 0.15
Nodes (17): Models, Ear, guessed(), hints(), hints_are_short_phrases_from_around_the_part(), is_latin(), Language, lyrics() (+9 more)

### Community 118 - "parse_lrc"
Cohesion: 0.18
Nodes (14): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, escape(), parse() (+6 more)

### Community 119 - "AudioHost"
Cohesion: 0.21
Nodes (9): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, init_device_audio(), live_switching_between_devices(), locked(), Mutex, Receiver (+1 more)

### Community 120 - "emk.rs"
Cohesion: 0.23
Nodes (8): directory(), Info, Pack, Option, Range, Self, Vec, the_melody_is_on_channel_9_unless_said_otherwise()

### Community 121 - "echo.rs"
Cohesion: 0.21
Nodes (12): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+4 more)

### Community 122 - "show"
Cohesion: 0.21
Nodes (20): add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card(), Arc (+12 more)

### Community 123 - "Track"
Cohesion: 0.13
Nodes (14): BTreeSet, Beat, Beats, Mono, Now, Arc, AtomicBool, Mutex (+6 more)

### Community 124 - "translation.rs"
Cohesion: 0.17
Nodes (15): a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Language, Option (+7 more)

### Community 125 - "musixmatch.rs"
Cohesion: 0.26
Nodes (12): call(), found(), Found, Instant, Option, PathBuf, Query, Vec (+4 more)

### Community 126 - "ChildConn"
Cohesion: 0.12
Nodes (15): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+7 more)

### Community 127 - "client.rs"
Cohesion: 0.23
Nodes (9): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Fake, OsString, run(), threads(), client() (+1 more)

### Community 128 - "Option"
Cohesion: 0.16
Nodes (15): Ear, By, Ears, install(), installed(), Job, less_is_listened_to_while_little_is_separated(), next_job() (+7 more)

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (8): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 130 - "score.rs"
Cohesion: 0.15
Nodes (20): arc, instant, shared, card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps() (+12 more)

### Community 131 - "singing.rs"
Cohesion: 0.52
Nodes (6): paint(), Rect, Ui, View, show(), stays_inside_the_corner()

### Community 132 - "streams.rs"
Cohesion: 0.23
Nodes (18): load_saved_video_quality(), load_video_quality_from(), VideoQuality, live_video_stream_follows_quality(), is_decodable(), probe_open_range(), resolve_audio_stream(), resolve_song_stream() (+10 more)

### Community 133 - "EngineSource"
Cohesion: 0.18
Nodes (12): ChannelCount, SampleRate, a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, Error, Iterator, Self (+4 more)

### Community 134 - "Requests"
Cohesion: 0.24
Nodes (18): Requests, auto_queue_switch(), empty_queue(), item(), place_tag(), queue_row(), Color32, Option (+10 more)

### Community 135 - "TranslationSetting"
Cohesion: 0.53
Nodes (6): load_saved_translation(), load_translation_from(), save_translation(), save_translation_to(), translation_is_off_until_chosen_and_remembers_the_language(), TranslationSetting

### Community 136 - "Track"
Cohesion: 0.21
Nodes (9): Option, Writer, lyric_sync_loop(), Handle, HashMap, Shared, start_over(), Track (+1 more)

### Community 137 - "Tongue"
Cohesion: 0.27
Nodes (13): Asset, installed(), OpenThai, openthai_installed(), openthai_plan(), path(), plan(), remove() (+5 more)

### Community 138 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 139 - "phrases.rs"
Cohesion: 0.21
Nodes (14): a_line_is_what_was_sung_in_one_breath(), a_sentence_starts_a_line(), Ear, lines(), listen(), phrases_end_where_the_singer_breathes(), FnMut, Vec (+6 more)

### Community 140 - "Reactions"
Cohesion: 0.18
Nodes (9): cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec, VecDeque (+1 more)

### Community 141 - "VideoPlayer"
Cohesion: 0.22
Nodes (9): FrameWaker, PlayerCtl, Arc, AtomicBool, JoinHandle, Mutex, OnceLock, Session (+1 more)

### Community 142 - "auto_queue.rs"
Cohesion: 0.19
Nodes (11): auto_queue_loop(), AutoQueue, failed_and_doubled_songs_are_taken_out(), found(), it_follows_a_chosen_song_until_it_is_turned_off(), new_songs_take_turns_between_all_picked_ones(), AtomicBool, HashMap (+3 more)

### Community 143 - "History"
Cohesion: 0.19
Nodes (8): History, HistoryEntry, Option, PathBuf, SearchResult, Self, Song, Vec

### Community 144 - "Phrase"
Cohesion: 0.22
Nodes (8): BTreeMap, Phrase, Found, Listened, Letter, Vec, texts(), Work

### Community 145 - ".open_sink"
Cohesion: 0.38
Nodes (4): BufferSize, MixerDeviceSink, device_name(), Device

### Community 146 - "tunnel.rs"
Cohesion: 0.08
Nodes (40): ChildStderr, serialize, check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command() (+32 more)

### Community 147 - "Analysis"
Cohesion: 0.33
Nodes (6): Analysis, Arrived, Option, Range, the_part_being_sung_is_analysed_as_soon_as_it_is_there(), Window

### Community 148 - "beat_counter.rs"
Cohesion: 0.40
Nodes (9): paint(), Duration, Option, Rect, Song, Ui, View, show() (+1 more)

### Community 149 - "text.rs"
Cohesion: 0.14
Nodes (26): QueueItem, added_message(), artist_text(), cover_url(), fmt_time(), key_text(), link_kind(), LinkKind (+18 more)

### Community 150 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 151 - "soundfont.rs"
Cohesion: 0.80
Nodes (5): ensure_soundfont_ready(), install(), CancellationToken, PathBuf, Shared

### Community 152 - "YuvFrame"
Cohesion: 0.28
Nodes (3): Self, Vec, YuvFrame

### Community 153 - "search"
Cohesion: 0.36
Nodes (7): found(), line(), Found, Option, Query, Vec, search()

### Community 154 - "ActiveDecoder"
Cohesion: 0.38
Nodes (3): ActiveDecoder, Instant, Option

### Community 155 - ".new"
Cohesion: 0.52
Nodes (3): live_video_opens_and_follows_seeks(), slow_ffmpeg(), slow_stream_shows_a_picture_at_start_and_after_seeking()

### Community 156 - "LyricFont"
Cohesion: 0.40
Nodes (4): load_lyric_font_from(), load_saved_lyric_font(), save_lyric_font(), LyricFont

### Community 157 - "Known"
Cohesion: 0.47
Nodes (3): Known, name_key(), HashSet

### Community 159 - ".set_frame_waker"
Cohesion: 0.50
Nodes (3): Fn, Send, Sync

## Knowledge Gaps
- **71 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+66 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `server.rs`, `installer/mod.rs`, `player.rs`, `saved_settings_path`, `Filler`, `state/lyric_sync.rs`, `openthai.rs`, `Lyrics`, `super`, `Path`, `Client`, `youtube/mod.rs`, `Incoming`, `download_from_any`, `queue.rs`, `process.rs`, `SnapshotShared`, `Stems`, `GuiQueueItem`, `Config`, `Ytm`, `youtube_auth/mod.rs`, `video.rs`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `mpsc`, `widgets.rs`, `radio_panel.rs`, `gui/mod.rs`, `lyrics/mod.rs`, `.search_tab`, `EngineHandle`, `stage.rs`, `media_session.rs`, `sing.rs`, `mic.rs`, `midi/mod.rs`, `song`, `microphone.rs`, `Remote`, `pal`, `AddDialog`, `download.rs`, `Value`, `Model`, `.spawn`, `build.rs`, `LyricLine`, `QrPanel`, `sound_controls.rs`, `matching.rs`, `json`, `installer/lyric_sync.rs`, `genie.rs`, `beat/worker.rs`, `midi.rs`, `sine`, `testing.rs`, `view.rs`, `window.rs`, `midi/lyrics.rs`, `recommend_panel.rs`, `scoring.rs`, `EngineSnapshot`, `output.rs`, `search`, `PlayMode`, `sing/worker.rs`, `Station`, `browser.rs`, `Smf`, `Retry`, `render.rs`, `BlockResampler`, `duration`, `beats.rs`, `lyric_sync/mod.rs`, `parse_lrc`, `AudioHost`, `emk.rs`, `translation.rs`, `musixmatch.rs`, `ChildConn`, `client.rs`, `Option`, `score.rs`, `streams.rs`, `EngineSource`, `Requests`, `TranslationSetting`, `Track`, `phrases.rs`, `Reactions`, `VideoPlayer`, `auto_queue.rs`, `History`, `.open_sink`, `tunnel.rs`, `text.rs`, `.load_lyrics`, `soundfont.rs`, `search`, `ActiveDecoder`, `.new`, `LyricFont`, `Known`?**
  _High betweenness centrality (0.496) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `streams.rs`, `server.rs`, `installer/mod.rs`, `Track`, `TranslationSetting`, `Reactions`, `VideoPlayer`, `auto_queue.rs`, `History`, `super`, `Client`, `queue.rs`, `LyricFont`, `Config`, `youtube.rs`, `mpsc`, `EngineHandle`, `equalizer.rs`, `loudness.rs`, `microphone.rs`, `String`, `midi.rs`, `scoring.rs`?**
  _High betweenness centrality (0.032) - this node is a cross-community bridge._
- **Why does `Stems` connect `Stems` to `Option`, `scoring.rs`, `youtube.rs`, `Producer`, `download.rs`, `PlayMode`, `player.rs`, `EngineHandle`, `beats.rs`, `Incoming`, `midi.rs`, `queue.rs`, `loudness.rs`, `download_from_any`?**
  _High betweenness centrality (0.027) - this node is a cross-community bridge._
- **Are the 108 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 108 INFERRED edges - model-reasoned connections that need verification._
- **Are the 67 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 67 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _71 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12313725490196079 - nodes in this community are weakly interconnected._