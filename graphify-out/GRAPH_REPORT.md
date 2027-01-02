# Graph Report - rustoke  (2027-01-02)

## Corpus Check
- 167 files · ~172,666 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3988 nodes · 11453 edges · 151 communities (141 shown, 10 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 793 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e1f941a8`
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
- auto_queue.rs
- state/lyric_sync.rs
- RadioPage
- translate.rs
- LyricStyle
- Path
- main.rs
- duration
- consumer.rs
- .paint
- Stems
- download.rs
- queue.rs
- process.rs
- SnapshotShared
- stems.rs
- karaoke.rs
- Config
- Ytm
- youtube_auth/mod.rs
- video.rs
- tests.rs
- youtube.rs
- install
- paths.rs
- .open_video_streams
- widgets.rs
- radio_panel.rs
- align.rs
- gui/mod.rs
- LyricsDialog
- mic.rs
- EngineHandle
- Reactions
- Judge
- build-linux.sh
- stage.rs
- build-macos.sh
- version.sh
- Tape
- equalizer.rs
- GuiQueueItem
- sing.rs
- proto.rs
- midi/mod.rs
- recommend.rs
- translation.rs
- .paint_sung
- microphone.rs
- SearchTab.tsx
- Remote
- pal
- devDependencies
- AddDialog
- compilerOptions
- egui
- String
- parse.rs
- Model
- Client
- build.rs
- timing.rs
- engine.rs
- QrPanel
- sound_controls.rs
- rustoke-remote
- vite.config.ts
- matching.rs
- Item
- super
- installer/lyric_sync.rs
- History
- genie.rs
- LyricLine
- midi.rs
- decode_stream
- testing.rs
- lyric_sync/mod.rs
- beat/worker.rs
- window.rs
- midi/lyrics.rs
- recommend_panel.rs
- scoring.rs
- .store
- Switcher
- deps.rs
- Producer
- judge.rs
- Lyrics
- mpsc
- sing/worker.rs
- Station
- browser.rs
- query
- Smf
- Retry
- render.rs
- ref:stylesheet:web/src/styles.css
- BlockResampler
- blur.rs
- ref_react_dom
- beats.rs
- phrases.rs
- search
- AudioHost
- emk.rs
- echo.rs
- show
- Phrase
- thai.rs
- result_of
- ChildConn
- client.rs
- .new
- pitch.rs
- score.rs
- singing.rs
- Tongue
- EngineSource
- .load_lyrics
- TranslationSetting
- translation_cache.rs
- media.rs
- util.rs
- TempDir
- .open_sink
- truncated
- .search_midi
- sing/mod.rs
- serve
- output.rs
- tunnel.rs
- .spawn_bg
- view.rs
- thread
- soundfont.rs

## God Nodes (most connected - your core abstractions)
1. `pal()` - 111 edges
2. `text()` - 84 edges
3. `Value` - 82 edges
4. `Shared` - 79 edges
5. `Stems` - 68 edges
6. `AddDialog` - 62 edges
7. `Client` - 59 edges
8. `EngineHandle` - 45 edges
9. `saved_settings_path()` - 45 edges
10. `heading()` - 43 edges

## Surprising Connections (you probably didn't know these)
- `midi_sections_fit_and_say_what_was_found()` --calls--> `shown()`  [INFERRED]
  src/gui/settings_panel.rs → web/wasm/src/tests.rs
- `encode()` --references--> `String`  [EXTRACTED]
  web/wasm/src/browser.rs → src/installer/mod.rs
- `found()` --calls--> `shown()`  [INFERRED]
  src/lyrics/providers/musixmatch.rs → web/wasm/src/tests.rs
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs
- `device_poll_and_refresh_against_mock()` --calls--> `post()`  [INFERRED]
  src/youtube_auth/mod.rs → web/wasm/src/browser.rs

## Import Cycles
- 1-file cycle: `src/beat/worker.rs -> src/beat/worker.rs`
- 1-file cycle: `src/state/midi.rs -> src/state/midi.rs`
- 2-file cycle: `src/gui/mod.rs -> src/gui/recommend_panel.rs -> src/gui/mod.rs`
- 2-file cycle: `src/gui/fade.rs -> src/gui/mod.rs -> src/gui/fade.rs`
- 2-file cycle: `src/config.rs -> src/state/translation.rs -> src/config.rs`
- 2-file cycle: `src/state/auto_queue.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 2-file cycle: `src/audio/consumer.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 2-file cycle: `src/audio/engine.rs -> src/audio/snapshot.rs -> src/audio/engine.rs`
- 2-file cycle: `src/lyrics/translate.rs -> src/model.rs -> src/lyrics/translate.rs`
- 3-file cycle: `src/gui/add_dialog.rs -> src/gui/recommend_panel.rs -> src/gui/mod.rs -> src/gui/add_dialog.rs`
- 3-file cycle: `src/state/auto_queue.rs -> src/state/radio.rs -> src/state/queue.rs -> src/state/auto_queue.rs`
- 3-file cycle: `src/audio/consumer.rs -> src/audio/snapshot.rs -> src/audio/engine.rs -> src/audio/consumer.rs`
- 3-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/model.rs -> src/installer/sing.rs`
- 4-file cycle: `src/config.rs -> src/state/translation.rs -> src/state/queue.rs -> src/state/auto_queue.rs -> src/config.rs`
- 4-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/library.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/lyrics.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`

## Communities (151 total, 10 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (41): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+33 more)

### Community 1 - "Shared"
Cohesion: 0.05
Nodes (20): AsyncMutex, Semaphore, LyricFont, ThemeChoice, AtomicBool, AtomicUsize, CancellationToken, Deps (+12 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.13
Nodes (34): Slider, a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi() (+26 more)

### Community 3 - "config.rs"
Cohesion: 0.14
Nodes (27): save_auto_queue(), save_beat_counter_off(), save_lyric_font(), save_lyric_style(), save_lyric_style_to(), save_lyric_sync_off(), save_lyric_writing_off(), save_queue_limit() (+19 more)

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

### Community 10 - "player.rs"
Cohesion: 0.15
Nodes (17): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+9 more)

### Community 12 - "setup"
Cohesion: 0.14
Nodes (21): FontDefinitions, FontFamily, a_translation_has_its_own_size_up_to_that_of_its_line(), begin_frame(), bold_family(), choice_sets_the_colours(), configure_fonts(), latin_font_precedes_icon_font() (+13 more)

### Community 13 - "saved_settings_path"
Cohesion: 0.09
Nodes (33): load_lyric_font_from(), load_lyric_style_from(), load_saved_auto_queue(), load_saved_beat_counter_off(), load_saved_equalizer(), load_saved_lyric_font(), load_saved_lyric_style(), load_saved_lyric_sync_off() (+25 more)

### Community 14 - "auto_queue.rs"
Cohesion: 0.11
Nodes (26): auto_queue_loop(), AutoQueue, failed_and_doubled_songs_are_taken_out(), Filler, found(), it_follows_a_chosen_song_until_it_is_turned_off(), live_queue_is_filled_and_topped_up(), new_songs_take_turns_between_all_picked_ones() (+18 more)

### Community 15 - "state/lyric_sync.rs"
Cohesion: 0.21
Nodes (26): a_shift_by_hand_from_before_is_replaced_without_a_jump(), a_song_without_lyrics_gets_what_is_heard(), follow(), length(), less_is_listened_to_while_little_is_separated(), lines_already_shown_stay_and_the_rest_moves(), lyric_sync_loop(), lyrics() (+18 more)

### Community 16 - "RadioPage"
Cohesion: 0.14
Nodes (15): max_playlist_songs, live_radio_and_hits(), live_search_pages_corrects_and_opens_lists(), live_suggestions(), RadioPage, RadioStyle, Option, Playlist (+7 more)

### Community 17 - "translate.rs"
Cohesion: 0.13
Nodes (31): Answer, answers_are_matched_line_by_line(), ask(), ask_blocking(), ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small() (+23 more)

### Community 18 - "LyricStyle"
Cohesion: 0.12
Nodes (25): RangeInclusive, controls(), percent(), Context, Id, Ui, View, sample() (+17 more)

### Community 19 - "Path"
Cohesion: 0.24
Nodes (17): load_equalizer_from(), load_microphone_from(), load_output_device_from(), load_queue_limit_from(), load_saved_microphone(), load_saved_output_device(), path_value(), Option (+9 more)

### Community 20 - "main.rs"
Cohesion: 0.30
Nodes (11): exit, bind_port(), main(), print_headless_info(), Arc, Shared, TcpListener, UnboundedReceiver (+3 more)

### Community 21 - "duration"
Cohesion: 0.32
Nodes (7): deserialize, duration, request(), Found, Query, Vec, search()

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (24): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+16 more)

### Community 23 - ".paint"
Cohesion: 0.16
Nodes (16): a_translation_makes_room_under_its_line(), Block, Laid, layout(), percent(), Arc, Fn, Option (+8 more)

### Community 24 - "Stems"
Cohesion: 0.15
Nodes (12): Guide, Length, AtomicBool, AtomicUsize, Model, Mutex, OnceLock, Option (+4 more)

### Community 25 - "download.rs"
Cohesion: 0.06
Nodes (59): AsyncFnOnce, Condvar, End, get, HeaderMap, router, an_interrupted_range_goes_on_where_it_stopped(), an_unreadable_file_ends_the_download() (+51 more)

### Community 26 - "queue.rs"
Cohesion: 0.05
Nodes (66): AcquireError, AsRef, ordering, P, PlayMode, acquire(), check_cancelled(), fmt_dur() (+58 more)

### Community 27 - "process.rs"
Cohesion: 0.12
Nodes (30): E, ExitStatus, IntoIterator, MixerDeviceSink, Output, InstallError, Self, Download (+22 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (11): load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU32, AtomicU64, EqGains, Mutex (+3 more)

### Community 29 - "stems.rs"
Cohesion: 0.17
Nodes (17): a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_part_of_the_vocal_is_there_once_all_of_it_is_made(), a_song_can_be_used_while_it_arrives(), cross_fade(), Live, read_frames(), FnOnce, Path (+9 more)

### Community 30 - "karaoke.rs"
Cohesion: 0.17
Nodes (26): Glyph, blocks(), breaks_cover_the_intro_marked_silences_and_long_gaps(), dots_count_down_to_the_first_line_and_after_breaks(), every_letter_gets_its_own_glyphs(), every_style_draws_the_whole_song(), galley_key(), is_letter() (+18 more)

### Community 31 - "Config"
Cohesion: 0.17
Nodes (12): I, Config, defaults_are_sane(), env_value(), help_text(), load_separation_model_from(), parse_headless_no_tunnel(), parse_port() (+4 more)

### Community 32 - "Ytm"
Cohesion: 0.21
Nodes (10): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+2 more)

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (52): AxumState, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code(), load_initial_state() (+44 more)

### Community 34 - "video.rs"
Cohesion: 0.05
Nodes (53): FrameWaker, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture (+45 more)

### Community 35 - "tests.rs"
Cohesion: 0.13
Nodes (30): a_full_quota_disables_results(), a_playable_song_shows_how_much_of_its_vocal_is_removed(), a_radio_is_shown_and_controlled_by_its_maker(), a_removed_library_falls_back_to_karaoke(), a_sung_song_is_asked_for_as_it_was(), added_songs_can_be_added_again(), an_opened_album_hides_the_results_behind_it(), download_status_shows_progress_and_time() (+22 more)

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
Cohesion: 0.10
Nodes (51): PointerButton, candidate_row(), Ui, alpha(), bold(), badge(), centered_block(), centered_label() (+43 more)

### Community 41 - "radio_panel.rs"
Cohesion: 0.13
Nodes (21): Action, card(), frame(), RadioPanel, RadioSeed, Arc, Context, From (+13 more)

### Community 42 - "align.rs"
Cohesion: 0.08
Nodes (45): a_shift_of_the_whole_song_is_found(), each_part_of_a_song_can_be_off_differently(), Found, good_lyrics_stay_as_they_are(), judge(), Letter, line_times(), lyrics_of_another_song_are_left_alone() (+37 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.14
Nodes (19): Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Arc, Context, CreationContext (+11 more)

### Community 44 - "LyricsDialog"
Cohesion: 0.09
Nodes (37): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+29 more)

### Community 45 - "mic.rs"
Cohesion: 0.13
Nodes (20): DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, mono(), open_stream(), Arc (+12 more)

### Community 46 - "EngineHandle"
Cohesion: 0.15
Nodes (6): EngineHandle, Arc, FnOnce, Receiver, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "Reactions"
Cohesion: 0.18
Nodes (9): cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec, VecDeque (+1 more)

### Community 48 - "Judge"
Cohesion: 0.18
Nodes (7): Judge, real_songs_score_against_their_guide_melody(), Iterator, Self, Tally, tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score()

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.19
Nodes (23): by_ai(), header(), lyrics_view(), Context, Option, RenderState, Self, Shared (+15 more)

### Community 54 - "Tape"
Cohesion: 0.17
Nodes (21): a_reader_gets_what_is_written_after_it_once(), a_slow_reader_goes_on_from_the_newest(), nowhere_survives_the_tape(), read(), readers_do_not_disturb_each_other(), AtomicU64, Box, Default (+13 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.11
Nodes (24): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+16 more)

### Community 56 - "GuiQueueItem"
Cohesion: 0.06
Nodes (56): MediaControlEvent, MediaControls, SeekDirection, EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), long_names_stay_inside_the_corner() (+48 more)

### Community 57 - "sing.rs"
Cohesion: 0.19
Nodes (28): range, a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry() (+20 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "midi/mod.rs"
Cohesion: 0.18
Nodes (24): a_damaged_file_is_an_error_and_never_a_panic(), check_real(), emk_and_ncn_read_alike(), MidiSong, names(), names_fall_back_to_the_info_and_then_the_file(), read(), read_file() (+16 more)

### Community 60 - "recommend.rs"
Cohesion: 0.12
Nodes (26): blend(), ids(), is_backing_track(), Known, lists_take_turns_without_repeats_or_sung_songs(), live_hits_have_songs_to_sing(), name_key(), Recommend (+18 more)

### Community 61 - "translation.rs"
Cohesion: 0.19
Nodes (14): a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option, PathBuf (+6 more)

### Community 62 - ".paint_sung"
Cohesion: 0.15
Nodes (22): Mesh, Bezier, count_levels(), filled_mesh(), lerp(), Letter, letter_lift(), letter_wave() (+14 more)

### Community 63 - "microphone.rs"
Cohesion: 0.12
Nodes (23): MicDevice, MicList, Vec, test_result(), a_constant_offset_is_not_a_voice(), an_older_test_cannot_change_a_newer_one(), Ear, hear() (+15 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.06
Nodes (45): ref_lucide_react, ref_react, App(), Tab, TABS, Banners(), Cover(), Meta() (+37 more)

### Community 65 - "Remote"
Cohesion: 0.08
Nodes (15): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+7 more)

### Community 66 - "pal"
Cohesion: 0.14
Nodes (50): RichText, check_row(), beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel() (+42 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.05
Nodes (79): InnertubeError, a_clicked_suggestion_is_searched_for(), a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), key() (+71 more)

### Community 69 - "compilerOptions"
Cohesion: 0.10
Nodes (19): dom, dom.iterable, es2022, src, vite/client, compilerOptions, isolatedModules, jsx (+11 more)

### Community 70 - "egui"
Cohesion: 0.11
Nodes (18): egui, Screen, paint(), Context, Rect, handle_fullscreen(), idle(), Context (+10 more)

### Community 71 - "String"
Cohesion: 0.14
Nodes (30): Install, From, String, clean_line(), tail_text(), strip_ansi(), Collection, Deps (+22 more)

### Community 72 - "parse.rs"
Cohesion: 0.11
Nodes (50): is_valid_video_id(), a_radio_lists_its_songs_only(), a_radio_offers_styles_and_further_pages(), album(), answer(), appended(), arr(), Artist (+42 more)

### Community 73 - "Model"
Cohesion: 0.09
Nodes (16): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, Recommend (+8 more)

### Community 74 - "Client"
Cohesion: 0.19
Nodes (10): Spawn, Client, Conn, Ep, Box, Model, Self, Send (+2 more)

### Community 75 - "build.rs"
Cohesion: 0.35
Nodes (12): embed_windows_version(), env(), main(), modified(), npm(), Command, Option, Path (+4 more)

### Community 76 - "timing.rs"
Cohesion: 0.17
Nodes (22): BytesStart, attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync() (+14 more)

### Community 77 - "engine.rs"
Cohesion: 0.11
Nodes (27): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), EngineState, LoadedTrack, make_stretcher() (+19 more)

### Community 78 - "QrPanel"
Cohesion: 0.20
Nodes (14): Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option, Rect (+6 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.12
Nodes (40): the_list_has_every_device_once_and_tells_them_apart(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button(), device(), device_list() (+32 more)

### Community 81 - "vite.config.ts"
Cohesion: 0.50
Nodes (3): ref_vite, ref_vite_plugin_singlefile, ref_vitejs_plugin_react

### Community 82 - "matching.rs"
Cohesion: 0.19
Nodes (17): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+9 more)

### Community 83 - "Item"
Cohesion: 0.17
Nodes (10): Item, Option, Chunks<'a>, Iterator, keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler, Iterator, Self (+2 more)

### Community 84 - "super"
Cohesion: 0.08
Nodes (42): Found, Query, Vec, search(), Found, Option, Query, Vec (+34 more)

### Community 85 - "installer/lyric_sync.rs"
Cohesion: 0.42
Nodes (8): ensure_lyric_sync_ready(), fetch(), Asset, CancellationToken, Option, Path, Shared, unpack()

### Community 86 - "History"
Cohesion: 0.15
Nodes (10): FnOnce, Send, History, HistoryEntry, Option, PathBuf, SearchResult, Self (+2 more)

### Community 87 - "genie.rs"
Cohesion: 0.25
Nodes (13): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option (+5 more)

### Community 88 - "LyricLine"
Cohesion: 0.20
Nodes (15): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, attach_translations(), get() (+7 more)

### Community 89 - "midi.rs"
Cohesion: 0.15
Nodes (17): instant, shared, check_soundfont(), Midi, MidiStatus, real_songs_go_from_the_folder_to_ready(), Arc, CancellationToken (+9 more)

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "testing.rs"
Cohesion: 0.16
Nodes (14): chunk(), flat(), pack(), Parts, Arc, Drop, Path, PathBuf (+6 more)

### Community 92 - "lyric_sync/mod.rs"
Cohesion: 0.14
Nodes (18): Models, Ear, guessed(), hints(), hints_are_short_phrases_from_around_the_part(), is_latin(), Language, lyrics() (+10 more)

### Community 93 - "beat/worker.rs"
Cohesion: 0.17
Nodes (16): a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model, Arc, OsString, Path (+8 more)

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

### Community 98 - ".store"
Cohesion: 0.33
Nodes (3): regions_are_made_from_the_playing_position_on(), Planar, Range

### Community 99 - "Switcher"
Cohesion: 0.19
Nodes (17): device_list(), find_device(), init_audio(), init_device_audio(), Message, OutputDevice, OutputStatus, Playing (+9 more)

### Community 100 - "deps.rs"
Cohesion: 0.43
Nodes (7): check_and_publish(), dependency_check_task(), refresh_dependencies(), Arc, Deps, Option, Shared

### Community 101 - "Producer"
Cohesion: 0.31
Nodes (8): ChunkSender, Producer, producer_loop(), AtomicBool, Drop, JoinHandle, Mutex, Option

### Community 102 - "judge.rs"
Cohesion: 0.20
Nodes (21): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), band(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), leftover(), level(), melody() (+13 more)

### Community 103 - "Lyrics"
Cohesion: 0.17
Nodes (9): Lyrics, apply(), largest_move(), retimed(), Language, Option, Self, Task (+1 more)

### Community 104 - "mpsc"
Cohesion: 0.20
Nodes (7): mpsc, Control, everyone_can_pause_and_skip_but_only_the_owner_can_adjust(), Self, Song, Shared, shift()

### Community 105 - "sing/worker.rs"
Cohesion: 0.15
Nodes (23): Complex32, Environment, SessionBuilder, cpu_session(), end_with_app(), lower_priority(), main(), Mdx (+15 more)

### Community 106 - "Station"
Cohesion: 0.13
Nodes (19): is_queued(), live_radio_starts_and_changes_style(), only_its_maker_and_the_host_control_it(), Radio, RadioDto, Arc, AtomicU64, FnOnce (+11 more)

### Community 107 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), encode(), every(), get(), is_visible(), load() (+10 more)

### Community 109 - "Smf"
Cohesion: 0.15
Nodes (18): Option, take(), a_track_that_claims_too_much_is_played_to_its_end(), byte(), Chunks, Event, length(), Option (+10 more)

### Community 110 - "Retry"
Cohesion: 0.46
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.18
Nodes (21): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), refuses_a_song_of_hours(), render() (+13 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 114 - "blur.rs"
Cohesion: 0.21
Nodes (14): hashmap, blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total(), render(), ColorImage (+6 more)

### Community 116 - "beats.rs"
Cohesion: 0.20
Nodes (16): beat_loop(), beats_that_are_heard_soon_are_found_first(), Job, next_job(), Arc, Handle, HashMap, Option (+8 more)

### Community 117 - "phrases.rs"
Cohesion: 0.24
Nodes (12): a_line_is_what_was_sung_in_one_breath(), a_sentence_starts_a_line(), Ear, lines(), phrases_end_where_the_singer_breathes(), Vec, sound(), starts_sentence() (+4 more)

### Community 118 - "search"
Cohesion: 0.36
Nodes (8): escape(), parse(), results_are_read(), Found, Query, Vec, search(), tag()

### Community 119 - "AudioHost"
Cohesion: 0.16
Nodes (14): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, Backend, live_switching_between_devices(), locked(), NullOutput, Arc (+6 more)

### Community 120 - "emk.rs"
Cohesion: 0.23
Nodes (9): directory(), Info, Pack, Option, Range, Self, Vec, the_melody_is_on_channel_9_unless_said_otherwise() (+1 more)

### Community 121 - "echo.rs"
Cohesion: 0.21
Nodes (12): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+4 more)

### Community 122 - "show"
Cohesion: 0.21
Nodes (20): add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card(), Arc (+12 more)

### Community 123 - "Phrase"
Cohesion: 0.24
Nodes (9): BTreeMap, Ear, Phrase, Found, Job, Listened, Letter, Vec (+1 more)

### Community 124 - "thai.rs"
Cohesion: 0.27
Nodes (9): json, credit(), has_thai(), only_the_song_is_named_in_thai(), Option, Range, SearchResult, thai_title() (+1 more)

### Community 125 - "result_of"
Cohesion: 0.50
Nodes (3): Entry, result_of(), SearchResult

### Community 126 - "ChildConn"
Cohesion: 0.12
Nodes (15): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+7 more)

### Community 127 - "client.rs"
Cohesion: 0.23
Nodes (9): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Fake, OsString, run(), threads(), client() (+1 more)

### Community 128 - ".new"
Cohesion: 0.21
Nodes (8): detect_local_ip(), Arc, Default, Instant, Option, Self, TunnelState, UnboundedSender

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (8): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 130 - "score.rs"
Cohesion: 0.18
Nodes (18): card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps(), icons_have_glyphs(), is_animating(), paint() (+10 more)

### Community 131 - "singing.rs"
Cohesion: 0.46
Nodes (7): paint(), Rect, Ui, View, show(), stays_inside_the_corner(), Singing

### Community 132 - "Tongue"
Cohesion: 0.42
Nodes (8): Asset, installed(), plan(), remove(), Option, PathBuf, words(), Tongue

### Community 133 - "EngineSource"
Cohesion: 0.27
Nodes (4): ChannelCount, SampleRate, EngineSource, Iterator

### Community 134 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 135 - "TranslationSetting"
Cohesion: 0.43
Nodes (7): load_saved_translation(), load_translation_from(), save_translation(), save_translation_to(), translation_is_off_until_chosen_and_remembers_the_language(), Language, TranslationSetting

### Community 136 - "translation_cache.rs"
Cohesion: 0.41
Nodes (11): Lines, file(), keeps_what_is_used_and_fits(), load(), Language, Option, Path, PathBuf (+3 more)

### Community 137 - "media.rs"
Cohesion: 0.31
Nodes (8): serialize, check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command(), stdio

### Community 138 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 139 - "TempDir"
Cohesion: 0.38
Nodes (4): Drop, PathBuf, Self, TempDir

### Community 140 - ".open_sink"
Cohesion: 0.60
Nodes (3): BufferSize, device_name(), Device

### Community 141 - "truncated"
Cohesion: 0.12
Nodes (32): HistoryPanel, row(), HistoryEntry, Option, Ui, View, Requests, auto_queue_switch() (+24 more)

### Community 144 - "serve"
Cohesion: 0.67
Nodes (3): FnMut, Planar, serve()

### Community 145 - "output.rs"
Cohesion: 0.23
Nodes (12): a_busy_consumer_is_silence_instead_of_a_wait(), Candidate, Feed, init_null_audio(), next_route(), null_info(), Error, Self (+4 more)

### Community 146 - "tunnel.rs"
Cohesion: 0.09
Nodes (45): ChildStderr, all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), dir(), in_place() (+37 more)

### Community 149 - "view.rs"
Cohesion: 0.11
Nodes (47): added_message(), artist_text(), cover_url(), fmt_time(), key_text(), link_kind(), LinkKind, mode_hint() (+39 more)

### Community 150 - "thread"
Cohesion: 0.31
Nodes (9): Builder, KeepAwake, request(), Arc, Handle, Option, Shared, start() (+1 more)

### Community 151 - "soundfont.rs"
Cohesion: 0.80
Nodes (5): ensure_soundfont_ready(), install(), CancellationToken, PathBuf, Shared

## Knowledge Gaps
- **71 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+66 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `cover.rs`, `server.rs`, `installer/mod.rs`, `player.rs`, `saved_settings_path`, `auto_queue.rs`, `state/lyric_sync.rs`, `RadioPage`, `translate.rs`, `Path`, `main.rs`, `duration`, `download.rs`, `queue.rs`, `process.rs`, `SnapshotShared`, `stems.rs`, `Config`, `Ytm`, `youtube_auth/mod.rs`, `video.rs`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `radio_panel.rs`, `align.rs`, `gui/mod.rs`, `LyricsDialog`, `mic.rs`, `EngineHandle`, `Reactions`, `stage.rs`, `GuiQueueItem`, `sing.rs`, `midi/mod.rs`, `recommend.rs`, `translation.rs`, `microphone.rs`, `Remote`, `pal`, `AddDialog`, `parse.rs`, `Model`, `Client`, `build.rs`, `timing.rs`, `QrPanel`, `sound_controls.rs`, `matching.rs`, `Item`, `super`, `installer/lyric_sync.rs`, `History`, `genie.rs`, `LyricLine`, `midi.rs`, `decode_stream`, `testing.rs`, `lyric_sync/mod.rs`, `beat/worker.rs`, `window.rs`, `midi/lyrics.rs`, `recommend_panel.rs`, `scoring.rs`, `.store`, `Switcher`, `Lyrics`, `mpsc`, `sing/worker.rs`, `Station`, `browser.rs`, `Smf`, `Retry`, `render.rs`, `BlockResampler`, `beats.rs`, `phrases.rs`, `search`, `AudioHost`, `emk.rs`, `Phrase`, `thai.rs`, `result_of`, `ChildConn`, `client.rs`, `.new`, `score.rs`, `.load_lyrics`, `TranslationSetting`, `media.rs`, `.open_sink`, `truncated`, `.search_midi`, `output.rs`, `tunnel.rs`, `view.rs`, `soundfont.rs`?**
  _High betweenness centrality (0.495) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `Producer`, `String`, `EngineHandle`, `output.rs`, `consumer.rs`, `Tape`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Why does `drawn()` connect `pal` to `setup`, `String`?**
  _High betweenness centrality (0.021) - this node is a cross-community bridge._
- **Are the 107 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 107 INFERRED edges - model-reasoned connections that need verification._
- **Are the 66 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 66 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _71 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12313725490196079 - nodes in this community are weakly interconnected._