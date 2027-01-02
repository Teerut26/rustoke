# Graph Report - rustoke  (2027-01-02)

## Corpus Check
- 166 files · ~167,422 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3921 nodes · 11226 edges · 140 communities (131 shown, 9 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 774 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5e6dbdbb`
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
- pal
- auto_queue.rs
- Track
- output.rs
- translate.rs
- LyricStyle
- read_settings
- streams.rs
- Item
- consumer.rs
- YuvPicture
- Stems
- download_from_any
- queue.rs
- process.rs
- SnapshotShared
- test_song
- PlayMode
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
- youtube/mod.rs
- Lyrics
- gui/mod.rs
- LyricsDialog
- VideoPlayer
- EngineHandle
- Reactions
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
- song
- translation.rs
- karaoke.rs
- microphone.rs
- SearchTab.tsx
- Remote
- text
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
- egui
- sound_controls.rs
- rustoke-remote
- vite.config.ts
- matching.rs
- Resampler
- super
- installer/lyric_sync.rs
- Incoming
- genie.rs
- Analysis
- midi.rs
- decode_stream
- testing.rs
- align.rs
- beat/worker.rs
- window.rs
- midi/lyrics.rs
- recommend_panel.rs
- scoring.rs
- stems.rs
- Switcher
- deps.rs
- Producer
- judge.rs
- musixmatch.rs
- control.rs
- sing/worker.rs
- Station
- browser.rs
- query
- Smf
- Retry
- render.rs
- ref:stylesheet:web/src/styles.css
- BlockResampler
- .from_code
- ref_react_dom
- beats.rs
- Session
- search
- AudioHost
- emk.rs
- echo.rs
- show
- beat_counter.rs
- YuvFrame
- result_of
- ChildConn
- .set_frame_waker
- pitch.rs
- score.rs
- singing.rs
- translation_cache.rs
- media.rs
- util.rs
- GuiQueueItem
- EngineSource
- tunnel.rs
- view.rs
- thread
- soundfont.rs

## God Nodes (most connected - your core abstractions)
1. `pal()` - 110 edges
2. `text()` - 83 edges
3. `Value` - 82 edges
4. `Shared` - 77 edges
5. `Stems` - 68 edges
6. `AddDialog` - 62 edges
7. `Client` - 59 edges
8. `EngineHandle` - 45 edges
9. `saved_settings_path()` - 43 edges
10. `heading()` - 42 edges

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

## Communities (140 total, 9 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (42): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+34 more)

### Community 1 - "Shared"
Cohesion: 0.04
Nodes (34): AsyncMutex, Semaphore, load_saved_theme(), load_saved_video_quality(), load_theme_from(), load_video_quality_from(), ThemeChoice, detect_local_ip() (+26 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.14
Nodes (33): Slider, a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi() (+25 more)

### Community 3 - "config.rs"
Cohesion: 0.11
Nodes (45): load_saved_auto_queue(), load_saved_beat_counter_off(), load_saved_equalizer(), load_saved_lyric_sync_off(), load_saved_reactions_off(), load_saved_score_secs(), load_saved_scoring_off(), load_saved_stage_qr() (+37 more)

### Community 4 - "cover.rs"
Cohesion: 0.11
Nodes (30): Key, Covers, covers_are_square(), decode(), download(), Entry, install(), make_room() (+22 more)

### Community 5 - "server.rs"
Cohesion: 0.07
Nodes (63): ApiError, max_playlist_songs, SearchKind, api_collection(), api_control(), api_install_cancel(), api_install_retry(), api_ping() (+55 more)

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
Cohesion: 0.15
Nodes (17): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+9 more)

### Community 12 - "setup"
Cohesion: 0.09
Nodes (40): FontDefinitions, FontFamily, RangeInclusive, every_letter_gets_its_own_glyphs(), controls(), percent(), Context, Id (+32 more)

### Community 13 - "pal"
Cohesion: 0.20
Nodes (14): mpsc, library_hint(), list_height(), Option, Ui, Action, candidate_row(), Option (+6 more)

### Community 14 - "auto_queue.rs"
Cohesion: 0.12
Nodes (23): auto_queue_loop(), AutoQueue, failed_and_doubled_songs_are_taken_out(), Filler, found(), it_follows_a_chosen_song_until_it_is_turned_off(), live_queue_is_filled_and_topped_up(), new_songs_take_turns_between_all_picked_ones() (+15 more)

### Community 15 - "Track"
Cohesion: 0.13
Nodes (14): BTreeSet, Beat, Beats, Mono, Now, Arc, AtomicBool, Mutex (+6 more)

### Community 16 - "output.rs"
Cohesion: 0.19
Nodes (17): Backend, Candidate, device_list(), Message, next_route(), null_info(), NullOutput, OutputStatus (+9 more)

### Community 17 - "translate.rs"
Cohesion: 0.16
Nodes (29): Answer, answers_are_matched_line_by_line(), ask(), ask_blocking(), ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small() (+21 more)

### Community 18 - "LyricStyle"
Cohesion: 0.11
Nodes (13): load_lyric_font_from(), load_lyric_style_from(), load_saved_lyric_font(), load_saved_lyric_style(), LyricLayout, LyricLook, LyricPreset, LyricStyle (+5 more)

### Community 19 - "read_settings"
Cohesion: 0.14
Nodes (30): OutputDevice, load_equalizer_from(), load_microphone_from(), load_output_device_from(), load_queue_limit_from(), load_saved_microphone(), load_saved_midi_folder(), load_saved_output_device() (+22 more)

### Community 20 - "streams.rs"
Cohesion: 0.09
Nodes (36): duration, exit, json, bind_port(), main(), print_headless_info(), Arc, Shared (+28 more)

### Community 21 - "Item"
Cohesion: 0.31
Nodes (8): deserialize, Item, request(), Found, Option, Query, Vec, search()

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (24): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+16 more)

### Community 23 - "YuvPicture"
Cohesion: 0.19
Nodes (15): BindGroup, RenderPipeline, Sampler, converts_bt709_colours(), first_pixel(), render_state(), Drop, Option (+7 more)

### Community 24 - "Stems"
Cohesion: 0.17
Nodes (10): Length, AtomicBool, AtomicUsize, Model, Mutex, OnceLock, Option, RwLock (+2 more)

### Community 25 - "download_from_any"
Cohesion: 0.16
Nodes (24): backoff(), check_cancelled(), download_audio(), download_from_any(), fetch_file(), fetch_segment(), fetch_segments(), or_cancelled() (+16 more)

### Community 26 - "queue.rs"
Cohesion: 0.05
Nodes (70): BTreeMap, ordering, a_shift_by_hand_from_before_is_replaced_without_a_jump(), apply(), follow(), is_timed(), Job, largest_move() (+62 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (33): E, ExitStatus, IntoIterator, Output, InstallError, Self, Download, extract_archive() (+25 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (12): instant, load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU32, AtomicU64, EqGains (+4 more)

### Community 29 - "test_song"
Cohesion: 0.19
Nodes (10): a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_song_can_be_used_while_it_arrives(), FnOnce, PathBuf, Self, StereoFrame, T, test_song() (+2 more)

### Community 31 - "Config"
Cohesion: 0.18
Nodes (11): I, Config, defaults_are_sane(), env_value(), help_text(), parse_headless_no_tunnel(), parse_port(), parse_port_flag() (+3 more)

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
Cohesion: 0.07
Nodes (46): AcquireError, arc, AsRef, P, shared, FnOnce, Option, Song (+38 more)

### Community 37 - "install"
Cohesion: 0.42
Nodes (8): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared

### Community 38 - "paths.rs"
Cohesion: 0.21
Nodes (18): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared, app_data_dir(), env_dir(), exe() (+10 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.09
Nodes (27): SongVideo, a_song_cut_off_while_playing_is_downloaded_again(), director_loop(), NotStarted, Arc, FnOnce, From, Future (+19 more)

### Community 40 - "widgets.rs"
Cohesion: 0.11
Nodes (48): PointerButton, alpha(), badge(), centered_block(), centered_label(), centered_row(), choice_btn(), Field (+40 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (29): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+21 more)

### Community 42 - "Lyrics"
Cohesion: 0.10
Nodes (17): Translation, Collection, Lyrics, LyricWord, Playlist, Arc, Instant, Option (+9 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.10
Nodes (24): Screen, Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Arc, Context (+16 more)

### Community 44 - "LyricsDialog"
Cohesion: 0.10
Nodes (34): Busy, LyricsDialog, Msg, Arc, Context, Future, Into, Receiver (+26 more)

### Community 45 - "VideoPlayer"
Cohesion: 0.18
Nodes (12): FrameWaker, live_video_opens_and_follows_seeks(), PlayerCtl, Arc, AtomicBool, JoinHandle, Mutex, OnceLock (+4 more)

### Community 46 - "EngineHandle"
Cohesion: 0.14
Nodes (7): controls_are_not_blocked_by_the_waiting_producer(), EngineHandle, Arc, FnOnce, Receiver, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "Reactions"
Cohesion: 0.18
Nodes (9): cheers_are_rate_limited_and_expire(), Reaction, Reactions, HashMap, Instant, Self, Vec, VecDeque (+1 more)

### Community 48 - "Judge"
Cohesion: 0.18
Nodes (8): Judge, real_songs_score_against_their_guide_melody(), Iterator, Self, Tally, tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score(), Singing

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.22
Nodes (21): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+13 more)

### Community 54 - "Tape"
Cohesion: 0.17
Nodes (21): a_reader_gets_what_is_written_after_it_once(), a_slow_reader_goes_on_from_the_newest(), nowhere_survives_the_tape(), read(), readers_do_not_disturb_each_other(), AtomicU64, Box, Default (+13 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.11
Nodes (24): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+16 more)

### Community 56 - "media_session.rs"
Cohesion: 0.06
Nodes (54): MediaControlEvent, MediaControls, SeekDirection, EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), long_names_stay_inside_the_corner() (+46 more)

### Community 57 - "sing.rs"
Cohesion: 0.19
Nodes (28): range, a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry() (+20 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "midi/mod.rs"
Cohesion: 0.16
Nodes (26): Sheet, a_damaged_file_is_an_error_and_never_a_panic(), check_real(), emk_and_ncn_read_alike(), MidiSong, names(), names_fall_back_to_the_info_and_then_the_file(), read() (+18 more)

### Community 60 - "song"
Cohesion: 0.12
Nodes (28): blend(), ids(), is_backing_track(), Known, lists_take_turns_without_repeats_or_sung_songs(), live_hits_have_songs_to_sing(), name_key(), Recommend (+20 more)

### Community 61 - "translation.rs"
Cohesion: 0.19
Nodes (14): a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option, PathBuf (+6 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.06
Nodes (81): Glyph, hashmap, Html, Mesh, blurred(), Entry, full_uv(), gaussian() (+73 more)

### Community 63 - "microphone.rs"
Cohesion: 0.07
Nodes (42): DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, MicDevice, MicList, mono() (+34 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.06
Nodes (45): ref_lucide_react, ref_react, App(), Tab, TABS, Banners(), Cover(), Meta() (+37 more)

### Community 65 - "Remote"
Cohesion: 0.08
Nodes (15): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+7 more)

### Community 66 - "text"
Cohesion: 0.14
Nodes (45): RichText, beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group (+37 more)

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
Cohesion: 0.14
Nodes (30): Install, From, String, clean_line(), tail_text(), strip_ansi(), Collection, Deps (+22 more)

### Community 72 - "Value"
Cohesion: 0.14
Nodes (50): Value, a_radio_lists_its_songs_only(), a_radio_offers_styles_and_further_pages(), album(), answer(), appended(), arr(), Artist (+42 more)

### Community 73 - "Model"
Cohesion: 0.09
Nodes (16): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, Recommend (+8 more)

### Community 74 - "Client"
Cohesion: 0.12
Nodes (19): Spawn, a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Client, Conn, Ep, Fake (+11 more)

### Community 75 - "build.rs"
Cohesion: 0.35
Nodes (12): embed_windows_version(), env(), main(), modified(), npm(), Command, Option, Path (+4 more)

### Community 76 - "LyricLine"
Cohesion: 0.15
Nodes (25): BytesStart, line(), attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces() (+17 more)

### Community 77 - "engine.rs"
Cohesion: 0.11
Nodes (26): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), copy_planar(), EngineState, LoadedTrack, make_stretcher(), pitch_ratio() (+18 more)

### Community 78 - "egui"
Cohesion: 0.10
Nodes (28): egui, paint(), Context, Rect, check_row(), Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern() (+20 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.11
Nodes (43): plays_on_the_best_device_there_is(), the_list_has_every_device_once_and_tells_them_apart(), the_switch_can_be_clicked_anywhere(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button() (+35 more)

### Community 81 - "vite.config.ts"
Cohesion: 0.50
Nodes (3): ref_vite, ref_vite_plugin_singlefile, ref_vitejs_plugin_react

### Community 82 - "matching.rs"
Cohesion: 0.19
Nodes (17): clean_artist(), clean_titles(), clean_youtube_title(), contains_either(), Fit, normalize(), other_songs_are_not_taken_for_the_wanted_one(), Query (+9 more)

### Community 83 - "Resampler"
Cohesion: 0.36
Nodes (5): keeps_time_and_pitch_and_drops_what_is_too_high(), Resampler, Iterator, Self, Vec

### Community 84 - "super"
Cohesion: 0.07
Nodes (41): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, Found, Query (+33 more)

### Community 85 - "installer/lyric_sync.rs"
Cohesion: 0.50
Nodes (7): ensure_lyric_sync_ready(), fetch(), Asset, CancellationToken, Path, Shared, unpack()

### Community 86 - "Incoming"
Cohesion: 0.12
Nodes (18): AsyncFnOnce, Condvar, End, an_unreadable_file_ends_the_download(), decode_into(), receive(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order() (+10 more)

### Community 87 - "genie.rs"
Cohesion: 0.25
Nodes (13): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option (+5 more)

### Community 88 - "Analysis"
Cohesion: 0.33
Nodes (6): Analysis, Arrived, Option, Range, the_part_being_sung_is_analysed_as_soon_as_it_is_there(), Window

### Community 89 - "midi.rs"
Cohesion: 0.15
Nodes (15): check_soundfont(), Midi, real_songs_go_from_the_folder_to_ready(), Arc, CancellationToken, Mutex, Option, Path (+7 more)

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "testing.rs"
Cohesion: 0.13
Nodes (19): refuses_a_song_of_hours(), a_track_that_claims_too_much_is_played_to_its_end(), what_makes_no_sound_does_not_make_the_song_longer(), chunk(), cursor(), flat(), pack(), Parts (+11 more)

### Community 92 - "align.rs"
Cohesion: 0.10
Nodes (44): Models, a_shift_of_the_whole_song_is_found(), each_part_of_a_song_can_be_off_differently(), Found, good_lyrics_stay_as_they_are(), judge(), Letter, line_times() (+36 more)

### Community 93 - "beat/worker.rs"
Cohesion: 0.17
Nodes (16): a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model, Arc, OsString, Path (+8 more)

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "midi/lyrics.rs"
Cohesion: 0.16
Nodes (20): a_letter_is_sung_until_its_time(), a_line_starts_when_the_file_says(), blank_lines_and_outer_spaces_take_their_times_along(), decode_cp874(), is_mark(), lead_in(), Letter, letter_times() (+12 more)

### Community 96 - "recommend_panel.rs"
Cohesion: 0.20
Nodes (21): Action, both_layouts_fit_and_their_buttons_work(), click(), empty_note(), frame(), page(), pages_move_on_and_start_over(), RecommendPanel (+13 more)

### Community 97 - "scoring.rs"
Cohesion: 0.12
Nodes (22): at(), Board, finish(), only_songs_sung_to_the_end_get_a_card(), original_vocal(), report(), Arc, AtomicBool (+14 more)

### Community 98 - "stems.rs"
Cohesion: 0.13
Nodes (15): Model, Option, a_part_of_the_vocal_is_there_once_all_of_it_is_made(), cross_fade(), Guide, Live, read_frames(), regions_are_made_from_the_playing_position_on() (+7 more)

### Community 99 - "Switcher"
Cohesion: 0.21
Nodes (10): BufferSize, MixerDeviceSink, device_name(), find_device(), Playing, Route, Device, Host (+2 more)

### Community 100 - "deps.rs"
Cohesion: 0.43
Nodes (7): check_and_publish(), dependency_check_task(), refresh_dependencies(), Arc, Deps, Option, Shared

### Community 101 - "Producer"
Cohesion: 0.31
Nodes (8): ChunkSender, Producer, producer_loop(), AtomicBool, Drop, JoinHandle, Mutex, Option

### Community 102 - "judge.rs"
Cohesion: 0.20
Nodes (21): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), band(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), leftover(), level(), melody() (+13 more)

### Community 103 - "musixmatch.rs"
Cohesion: 0.26
Nodes (12): call(), found(), Found, Instant, Option, PathBuf, Query, Vec (+4 more)

### Community 104 - "control.rs"
Cohesion: 0.24
Nodes (6): Control, everyone_can_pause_and_skip_but_only_the_owner_can_adjust(), Self, Song, Shared, shift()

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
Cohesion: 0.15
Nodes (15): byte(), Chunks, Chunks<'a>, Event, length(), Iterator, Option, Self (+7 more)

### Community 110 - "Retry"
Cohesion: 0.42
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.19
Nodes (20): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), render(), rms() (+12 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 116 - "beats.rs"
Cohesion: 0.20
Nodes (16): beat_loop(), beats_that_are_heard_soon_are_found_first(), Job, next_job(), Arc, Handle, HashMap, Option (+8 more)

### Community 117 - "Session"
Cohesion: 0.33
Nodes (3): ActiveDecoder, Instant, Session

### Community 118 - "search"
Cohesion: 0.36
Nodes (8): escape(), parse(), results_are_read(), Found, Query, Vec, search(), tag()

### Community 119 - "AudioHost"
Cohesion: 0.23
Nodes (10): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, init_audio(), init_device_audio(), init_null_audio(), live_switching_between_devices(), locked() (+2 more)

### Community 120 - "emk.rs"
Cohesion: 0.21
Nodes (9): directory(), Info, Pack, Option, Range, Self, Vec, the_melody_is_on_channel_9_unless_said_otherwise() (+1 more)

### Community 121 - "echo.rs"
Cohesion: 0.21
Nodes (12): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+4 more)

### Community 122 - "show"
Cohesion: 0.21
Nodes (20): add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card(), Arc (+12 more)

### Community 123 - "beat_counter.rs"
Cohesion: 0.40
Nodes (9): paint(), Duration, Option, Rect, Song, Ui, View, show() (+1 more)

### Community 124 - "YuvFrame"
Cohesion: 0.28
Nodes (3): Self, Vec, YuvFrame

### Community 125 - "result_of"
Cohesion: 0.50
Nodes (3): Entry, result_of(), SearchResult

### Community 126 - "ChildConn"
Cohesion: 0.12
Nodes (15): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+7 more)

### Community 127 - ".set_frame_waker"
Cohesion: 0.50
Nodes (3): Fn, Send, Sync

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (8): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 130 - "score.rs"
Cohesion: 0.18
Nodes (18): card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps(), icons_have_glyphs(), is_animating(), paint() (+10 more)

### Community 131 - "singing.rs"
Cohesion: 0.52
Nodes (6): paint(), Rect, Ui, View, show(), stays_inside_the_corner()

### Community 136 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

### Community 137 - "media.rs"
Cohesion: 0.31
Nodes (8): serialize, check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command(), stdio

### Community 138 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 141 - "GuiQueueItem"
Cohesion: 0.07
Nodes (54): HistoryPanel, row(), HistoryEntry, Option, Ui, View, LyricsTarget, Requests (+46 more)

### Community 145 - "EngineSource"
Cohesion: 0.16
Nodes (12): ChannelCount, SampleRate, a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, Error, Iterator, Self (+4 more)

### Community 146 - "tunnel.rs"
Cohesion: 0.10
Nodes (44): ChildStderr, all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), in_place(), installed() (+36 more)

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
- **70 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+65 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `server.rs`, `installer/mod.rs`, `player.rs`, `pal`, `auto_queue.rs`, `Track`, `output.rs`, `translate.rs`, `LyricStyle`, `read_settings`, `streams.rs`, `Item`, `download_from_any`, `queue.rs`, `process.rs`, `SnapshotShared`, `test_song`, `Config`, `Ytm`, `youtube_auth/mod.rs`, `video.rs`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `Lyrics`, `gui/mod.rs`, `LyricsDialog`, `VideoPlayer`, `EngineHandle`, `Reactions`, `stage.rs`, `media_session.rs`, `sing.rs`, `midi/mod.rs`, `song`, `translation.rs`, `microphone.rs`, `Remote`, `text`, `AddDialog`, `download.rs`, `Value`, `Model`, `Client`, `build.rs`, `LyricLine`, `engine.rs`, `egui`, `sound_controls.rs`, `matching.rs`, `super`, `installer/lyric_sync.rs`, `Incoming`, `genie.rs`, `midi.rs`, `decode_stream`, `testing.rs`, `align.rs`, `beat/worker.rs`, `window.rs`, `midi/lyrics.rs`, `recommend_panel.rs`, `scoring.rs`, `stems.rs`, `Switcher`, `musixmatch.rs`, `control.rs`, `sing/worker.rs`, `Station`, `browser.rs`, `Smf`, `Retry`, `render.rs`, `BlockResampler`, `beats.rs`, `Session`, `search`, `AudioHost`, `emk.rs`, `result_of`, `ChildConn`, `score.rs`, `media.rs`, `GuiQueueItem`, `EngineSource`, `tunnel.rs`, `view.rs`, `soundfont.rs`?**
  _High betweenness centrality (0.525) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `Producer`, `String`, `EngineHandle`, `output.rs`, `EngineSource`, `consumer.rs`, `Tape`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `scoring.rs`, `config.rs`, `youtube.rs`, `server.rs`, `String`, `installer/mod.rs`, `.open_video_streams`, `Client`, `VideoPlayer`, `EngineHandle`, `auto_queue.rs`, `Reactions`, `LyricStyle`, `equalizer.rs`, `midi.rs`, `queue.rs`, `microphone.rs`, `Config`?**
  _High betweenness centrality (0.031) - this node is a cross-community bridge._
- **Are the 106 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 106 INFERRED edges - model-reasoned connections that need verification._
- **Are the 65 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 65 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _70 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1191553544494721 - nodes in this community are weakly interconnected._