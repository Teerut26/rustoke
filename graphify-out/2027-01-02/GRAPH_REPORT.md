# Graph Report - rustoke  (2027-01-02)

## Corpus Check
- 167 files · ~173,610 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 4008 nodes · 11509 edges · 148 communities (141 shown, 7 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 794 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `78736fe3`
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
- ThemeChoice
- auto_queue.rs
- state/lyric_sync.rs
- SearchKind
- translate.rs
- LyricStyle
- Path
- main.rs
- duration
- consumer.rs
- youtube/mod.rs
- Incoming
- download_from_any
- queue.rs
- process.rs
- SnapshotShared
- Stems
- Track
- Config
- Ytm
- Shared
- video.rs
- tests.rs
- youtube.rs
- install
- paths.rs
- .open_video_streams
- widgets.rs
- GuiQueueItem
- align.rs
- gui/mod.rs
- lyrics/mod.rs
- pal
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
- youtube_auth/mod.rs
- genie.rs
- oauth.rs
- midi.rs
- decode_stream
- testing.rs
- lyric_sync/mod.rs
- Language
- window.rs
- midi/lyrics.rs
- recommend_panel.rs
- scoring.rs
- PlayMode
- Switcher
- deps.rs
- Producer
- judge.rs
- Lyrics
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
- tokens.rs
- ref_react_dom
- beats.rs
- phrases.rs
- parse_lrc
- AudioHost
- emk.rs
- echo.rs
- show
- Analysis
- thai.rs
- musixmatch.rs
- ChildConn
- client.rs
- beat_counter.rs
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
- search
- NullOutput
- row
- Known
- .search
- output.rs
- tunnel.rs
- view.rs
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
- `songs()` --references--> `Value`  [EXTRACTED]
  web/wasm/src/tests.rs → src/midi/emk.rs
- `router()` --calls--> `post()`  [INFERRED]
  src/server.rs → web/wasm/src/browser.rs

## Import Cycles
- 1-file cycle: `src/beat/worker.rs -> src/beat/worker.rs`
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

## Communities (148 total, 7 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (41): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+33 more)

### Community 1 - "Shared"
Cohesion: 0.04
Nodes (28): AsyncMutex, Semaphore, detect_local_ip(), Arc, AtomicBool, AtomicUsize, CancellationToken, Default (+20 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.15
Nodes (30): a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi(), popup_above() (+22 more)

### Community 3 - "config.rs"
Cohesion: 0.09
Nodes (53): load_saved_auto_queue(), load_saved_beat_counter_off(), load_saved_lyric_sync_off(), load_saved_lyric_writing_off(), load_saved_midi_folder(), load_saved_reactions_off(), load_saved_score_secs(), load_saved_scoring_off() (+45 more)

### Community 4 - "cover.rs"
Cohesion: 0.07
Nodes (46): arc, BindGroup, Key, RenderPipeline, Sampler, Covers, covers_are_square(), decode() (+38 more)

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
Cohesion: 0.20
Nodes (26): Part, a_bar_cut_short_starts_a_new_one(), around(), beats_of(), best_bar(), centre(), count(), even() (+18 more)

### Community 10 - "player.rs"
Cohesion: 0.15
Nodes (17): audio_format(), Failure, hls_audio_and_segments_are_found(), hls_audio_playlist(), hls_segments(), Job, live_every_route_gives_the_whole_song(), pick_audio() (+9 more)

### Community 12 - "setup"
Cohesion: 0.09
Nodes (43): FontDefinitions, FontFamily, RangeInclusive, every_letter_gets_its_own_glyphs(), controls(), percent(), Context, Id (+35 more)

### Community 13 - "ThemeChoice"
Cohesion: 0.33
Nodes (3): load_saved_theme(), load_theme_from(), ThemeChoice

### Community 14 - "auto_queue.rs"
Cohesion: 0.12
Nodes (24): auto_queue_loop(), AutoQueue, failed_and_doubled_songs_are_taken_out(), Filler, found(), it_follows_a_chosen_song_until_it_is_turned_off(), live_queue_is_filled_and_topped_up(), new_songs_take_turns_between_all_picked_ones() (+16 more)

### Community 15 - "state/lyric_sync.rs"
Cohesion: 0.09
Nodes (51): BTreeMap, Builder, Ear, KeepAwake, request(), Arc, Handle, Option (+43 more)

### Community 16 - "SearchKind"
Cohesion: 0.14
Nodes (16): max_playlist_songs, SearchKind, live_radio_and_hits(), live_search_pages_corrects_and_opens_lists(), live_suggestions(), RadioPage, RadioStyle, Option (+8 more)

### Community 17 - "translate.rs"
Cohesion: 0.19
Nodes (23): Answer, answers_are_matched_line_by_line(), ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small(), by_source(), is_han() (+15 more)

### Community 18 - "LyricStyle"
Cohesion: 0.13
Nodes (13): load_lyric_font_from(), load_lyric_style_from(), load_saved_lyric_font(), load_saved_lyric_style(), LyricLayout, LyricLook, LyricPreset, LyricStyle (+5 more)

### Community 19 - "Path"
Cohesion: 0.29
Nodes (14): load_microphone_from(), load_output_device_from(), load_queue_limit_from(), load_saved_microphone(), load_saved_output_device(), path_value(), Option, Path (+6 more)

### Community 20 - "main.rs"
Cohesion: 0.30
Nodes (11): exit, bind_port(), main(), print_headless_info(), Arc, Shared, TcpListener, UnboundedReceiver (+3 more)

### Community 21 - "duration"
Cohesion: 0.19
Nodes (11): deserialize, duration, Item, request(), Found, Option, Query, Vec (+3 more)

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (24): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+16 more)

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
Cohesion: 0.05
Nodes (67): AcquireError, AsRef, MixerDeviceSink, P, Output, acquire(), check_cancelled(), fmt_dur() (+59 more)

### Community 27 - "process.rs"
Cohesion: 0.11
Nodes (32): E, ExitStatus, IntoIterator, InstallError, Self, Download, extract_archive(), failed() (+24 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (11): load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU32, AtomicU64, EqGains, Mutex (+3 more)

### Community 29 - "Stems"
Cohesion: 0.08
Nodes (34): Model, Option, a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_part_of_the_vocal_is_there_once_all_of_it_is_made(), a_song_can_be_used_while_it_arrives(), cross_fade(), Guide, Length (+26 more)

### Community 30 - "Track"
Cohesion: 0.13
Nodes (14): BTreeSet, Beat, Beats, Mono, Now, Arc, AtomicBool, Mutex (+6 more)

### Community 31 - "Config"
Cohesion: 0.13
Nodes (16): I, Config, defaults_are_sane(), env_value(), help_text(), load_equalizer_from(), load_saved_equalizer(), load_separation_model_from() (+8 more)

### Community 32 - "Ytm"
Cohesion: 0.21
Nodes (10): between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex, Option (+2 more)

### Community 33 - "Shared"
Cohesion: 0.19
Nodes (9): Phase, Arc, Innertube, Option, Self, Shared, State, superseding_a_login_cancels_it() (+1 more)

### Community 34 - "video.rs"
Cohesion: 0.05
Nodes (53): FrameWaker, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture (+45 more)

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

### Community 39 - ".open_video_streams"
Cohesion: 0.09
Nodes (27): SongVideo, a_song_cut_off_while_playing_is_downloaded_again(), director_loop(), NotStarted, Arc, FnOnce, From, Future (+19 more)

### Community 40 - "widgets.rs"
Cohesion: 0.09
Nodes (56): mpsc, PointerButton, RichText, Slider, Action, candidate_row(), Ui, alpha() (+48 more)

### Community 41 - "GuiQueueItem"
Cohesion: 0.08
Nodes (43): LyricsTarget, Option, Requests, auto_queue_switch(), empty_queue(), item(), place_tag(), queue_row() (+35 more)

### Community 42 - "align.rs"
Cohesion: 0.26
Nodes (26): a_shift_of_the_whole_song_is_found(), each_part_of_a_song_can_be_off_differently(), Found, good_lyrics_stay_as_they_are(), judge(), Letter, line_times(), lyrics_of_another_song_are_left_alone() (+18 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.13
Nodes (19): Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Arc, Context, CreationContext (+11 more)

### Community 44 - "lyrics/mod.rs"
Cohesion: 0.10
Nodes (33): Ordering, Busy, LyricsDialog, Msg, Arc, Context, Future, Into (+25 more)

### Community 45 - "pal"
Cohesion: 0.30
Nodes (11): list_height(), Option, Ui, pal(), choice_btn(), primary_btn(), Button, Into (+3 more)

### Community 46 - "EngineHandle"
Cohesion: 0.15
Nodes (6): EngineHandle, Arc, FnOnce, Receiver, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "sing/files.rs"
Cohesion: 0.25
Nodes (20): all_in_place(), Asset, beat_installed(), beat_model_path(), beat_plan(), dir(), in_place(), installed() (+12 more)

### Community 48 - "Judge"
Cohesion: 0.18
Nodes (8): Judge, real_songs_score_against_their_guide_melody(), Iterator, Self, Tally, tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score(), Singing

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.21
Nodes (22): by_ai(), header(), lyrics_view(), Context, Option, RenderState, Self, Shared (+14 more)

### Community 54 - "Tape"
Cohesion: 0.17
Nodes (21): a_reader_gets_what_is_written_after_it_once(), a_slow_reader_goes_on_from_the_newest(), nowhere_survives_the_tape(), read(), readers_do_not_disturb_each_other(), AtomicU64, Box, Default (+13 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.11
Nodes (24): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+16 more)

### Community 56 - "media_session.rs"
Cohesion: 0.06
Nodes (52): MediaControlEvent, MediaControls, SeekDirection, EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), opacity() (+44 more)

### Community 57 - "sing.rs"
Cohesion: 0.19
Nodes (28): range, a_file_is_read_out_of_a_zip_by_its_ranges(), data_offset(), ensure_beat_ready(), ensure_separation_ready(), Entry, fetch(), fetch_entry() (+20 more)

### Community 58 - "proto.rs"
Cohesion: 0.24
Nodes (22): Request, a_request_and_its_vocal_round_trip(), bad(), errors_and_cut_off_pipes_are_errors(), read_error(), read_ready(), read_request(), read_samples() (+14 more)

### Community 59 - "midi/mod.rs"
Cohesion: 0.18
Nodes (24): a_damaged_file_is_an_error_and_never_a_panic(), check_real(), emk_and_ncn_read_alike(), MidiSong, names(), names_fall_back_to_the_info_and_then_the_file(), read(), read_file() (+16 more)

### Community 60 - "song"
Cohesion: 0.13
Nodes (27): blend(), ids(), is_backing_track(), lists_take_turns_without_repeats_or_sung_songs(), live_hits_have_songs_to_sing(), Recommend, recommend_loop(), Recommendations (+19 more)

### Community 61 - "translation.rs"
Cohesion: 0.17
Nodes (15): a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Language, Option (+7 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.05
Nodes (90): Fonts, FontsView, Glyph, Mesh, blurred(), Cache, Entry, full_uv() (+82 more)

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
Nodes (45): beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group, group_tabs() (+37 more)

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
Cohesion: 0.19
Nodes (10): Spawn, Client, Conn, Ep, Box, Model, Self, Send (+2 more)

### Community 75 - "build.rs"
Cohesion: 0.35
Nodes (12): embed_windows_version(), env(), main(), modified(), npm(), Command, Option, Path (+4 more)

### Community 76 - "LyricLine"
Cohesion: 0.17
Nodes (23): BytesStart, attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync() (+15 more)

### Community 77 - "engine.rs"
Cohesion: 0.11
Nodes (27): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), controls_are_not_blocked_by_the_waiting_producer(), copy_planar(), EngineState, LoadedTrack, make_stretcher() (+19 more)

### Community 78 - "egui"
Cohesion: 0.08
Nodes (33): egui, Screen, paint(), Context, Rect, check_row(), Link, Link<'a> (+25 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.12
Nodes (41): the_switch_can_be_clicked_anywhere(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), button(), device(), device_list() (+33 more)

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
Cohesion: 0.11
Nodes (29): Found, Query, Vec, search(), Found, Option, Query, Vec (+21 more)

### Community 85 - "installer/lyric_sync.rs"
Cohesion: 0.42
Nodes (8): ensure_lyric_sync_ready(), fetch(), Asset, CancellationToken, Option, Path, Shared, unpack()

### Community 86 - "youtube_auth/mod.rs"
Cohesion: 0.14
Nodes (17): AxumState, post, SessionOptions, mock_token(), MockState, AtomicUsize, CancellationToken, IntoResponse (+9 more)

### Community 87 - "genie.rs"
Cohesion: 0.25
Nodes (13): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option (+5 more)

### Community 88 - "oauth.rs"
Cohesion: 0.26
Nodes (14): OAuth2ClientID, device_poll_and_refresh_against_mock(), live_request_device_code(), describe_oauth_error(), DeviceCode, poll_device_token(), refresh_access_token(), RefreshFailure (+6 more)

### Community 89 - "midi.rs"
Cohesion: 0.07
Nodes (31): Entry, instant, shared, library_hint(), check_soundfont(), Midi, MidiStatus, real_songs_go_from_the_folder_to_ready() (+23 more)

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "testing.rs"
Cohesion: 0.16
Nodes (14): chunk(), flat(), pack(), Parts, Arc, Drop, Path, PathBuf (+6 more)

### Community 92 - "lyric_sync/mod.rs"
Cohesion: 0.14
Nodes (18): Models, Ear, guessed(), hints(), hints_are_short_phrases_from_around_the_part(), is_latin(), Language, lyrics() (+10 more)

### Community 93 - "Language"
Cohesion: 0.21
Nodes (9): ask(), ask_blocking(), Language, HashMap, Option, Self, shipped(), Translation (+1 more)

### Community 94 - "window.rs"
Cohesion: 0.27
Nodes (11): Adapter, DeviceType, Renderer, open(), pick_adapter(), rank(), Arc, Option (+3 more)

### Community 95 - "midi/lyrics.rs"
Cohesion: 0.13
Nodes (22): a_letter_is_sung_until_its_time(), a_line_starts_when_the_file_says(), blank_lines_and_outer_spaces_take_their_times_along(), decode_cp874(), is_mark(), lead_in(), Letter, letter_times() (+14 more)

### Community 96 - "recommend_panel.rs"
Cohesion: 0.21
Nodes (21): Action, both_layouts_fit_and_their_buttons_work(), click(), empty_note(), frame(), page(), pages_move_on_and_start_over(), RecommendPanel (+13 more)

### Community 97 - "scoring.rs"
Cohesion: 0.12
Nodes (22): at(), Board, finish(), only_songs_sung_to_the_end_get_a_card(), original_vocal(), report(), Arc, AtomicBool (+14 more)

### Community 98 - "PlayMode"
Cohesion: 0.17
Nodes (4): PlayMode, Into, Option, Self

### Community 99 - "Switcher"
Cohesion: 0.22
Nodes (16): device_list(), find_device(), init_audio(), init_null_audio(), Message, null_info(), OutputDevice, OutputStatus (+8 more)

### Community 100 - "deps.rs"
Cohesion: 0.43
Nodes (7): check_and_publish(), dependency_check_task(), refresh_dependencies(), Arc, Deps, Option, Shared

### Community 101 - "Producer"
Cohesion: 0.31
Nodes (8): ChunkSender, Producer, producer_loop(), AtomicBool, Drop, JoinHandle, Mutex, Option

### Community 102 - "judge.rs"
Cohesion: 0.18
Nodes (22): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), band(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), leftover(), level(), melody() (+14 more)

### Community 103 - "Lyrics"
Cohesion: 0.11
Nodes (16): Collection, Heard, Lyrics, LyricWord, Playlist, Arc, Instant, PathBuf (+8 more)

### Community 104 - "control.rs"
Cohesion: 0.22
Nodes (6): Control, everyone_can_pause_and_skip_but_only_the_owner_can_adjust(), Self, Song, Shared, shift()

### Community 105 - "sing/worker.rs"
Cohesion: 0.07
Nodes (42): Complex32, Environment, SessionBuilder, a_tone_lands_in_its_band(), LogMel, main(), mel_step(), Model (+34 more)

### Community 106 - "Station"
Cohesion: 0.12
Nodes (21): serialize, a_song_in_the_queue_is_not_added_again(), is_queued(), live_radio_starts_and_changes_style(), only_its_maker_and_the_host_control_it(), Radio, RadioDto, Arc (+13 more)

### Community 107 - "browser.rs"
Cohesion: 0.20
Nodes (18): RequestInit, after(), confirm(), encode(), every(), get(), is_visible(), load() (+10 more)

### Community 109 - "Smf"
Cohesion: 0.15
Nodes (18): Option, take(), a_track_that_claims_too_much_is_played_to_its_end(), byte(), Chunks, Event, length(), Option (+10 more)

### Community 110 - "Retry"
Cohesion: 0.36
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.18
Nodes (21): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), refuses_a_song_of_hours(), render() (+13 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 114 - "tokens.rs"
Cohesion: 0.25
Nodes (12): OAuth2Tokens, load_initial_state(), old_tokens_file_without_client_fields_still_loads(), legacy_cookies_path(), load_tokens(), remove_auth_files(), restrict_permissions(), Option (+4 more)

### Community 116 - "beats.rs"
Cohesion: 0.20
Nodes (16): beat_loop(), beats_that_are_heard_soon_are_found_first(), Job, next_job(), Arc, Handle, HashMap, Option (+8 more)

### Community 117 - "phrases.rs"
Cohesion: 0.23
Nodes (13): a_line_is_what_was_sung_in_one_breath(), a_sentence_starts_a_line(), Ear, lines(), Phrase, phrases_end_where_the_singer_breathes(), Vec, sound() (+5 more)

### Community 118 - "parse_lrc"
Cohesion: 0.18
Nodes (14): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec, escape(), parse() (+6 more)

### Community 119 - "AudioHost"
Cohesion: 0.20
Nodes (8): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, init_device_audio(), live_switching_between_devices(), locked(), Receiver, T

### Community 120 - "emk.rs"
Cohesion: 0.23
Nodes (9): directory(), Info, Pack, Option, Range, Self, Vec, the_melody_is_on_channel_9_unless_said_otherwise() (+1 more)

### Community 121 - "echo.rs"
Cohesion: 0.21
Nodes (12): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+4 more)

### Community 122 - "show"
Cohesion: 0.21
Nodes (20): add_here(), install_card(), missing_dependencies(), next_song(), notice_card(), notices(), option_card(), Arc (+12 more)

### Community 123 - "Analysis"
Cohesion: 0.33
Nodes (6): Analysis, Arrived, Option, Range, the_part_being_sung_is_analysed_as_soon_as_it_is_there(), Window

### Community 124 - "thai.rs"
Cohesion: 0.27
Nodes (9): json, credit(), has_thai(), only_the_song_is_named_in_thai(), Option, Range, SearchResult, thai_title() (+1 more)

### Community 125 - "musixmatch.rs"
Cohesion: 0.26
Nodes (12): call(), found(), Found, Instant, Option, PathBuf, Query, Vec (+4 more)

### Community 126 - "ChildConn"
Cohesion: 0.12
Nodes (15): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+7 more)

### Community 127 - "client.rs"
Cohesion: 0.23
Nodes (9): a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Fake, OsString, run(), threads(), client() (+1 more)

### Community 128 - "beat_counter.rs"
Cohesion: 0.40
Nodes (9): paint(), Duration, Option, Rect, Song, Ui, View, show() (+1 more)

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (8): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 130 - "score.rs"
Cohesion: 0.18
Nodes (18): card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps(), icons_have_glyphs(), is_animating(), paint() (+10 more)

### Community 131 - "singing.rs"
Cohesion: 0.52
Nodes (6): paint(), Rect, Ui, View, show(), stays_inside_the_corner()

### Community 132 - "Tongue"
Cohesion: 0.42
Nodes (8): Asset, installed(), plan(), remove(), Option, PathBuf, words(), Tongue

### Community 133 - "EngineSource"
Cohesion: 0.19
Nodes (10): ChannelCount, SampleRate, a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, Iterator, Self, source() (+2 more)

### Community 134 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 135 - "TranslationSetting"
Cohesion: 0.53
Nodes (6): load_saved_translation(), load_translation_from(), save_translation(), save_translation_to(), translation_is_off_until_chosen_and_remembers_the_language(), TranslationSetting

### Community 136 - "translation_cache.rs"
Cohesion: 0.36
Nodes (12): hashmap, Lines, file(), keeps_what_is_used_and_fits(), load(), Language, Option, Path (+4 more)

### Community 137 - "media.rs"
Cohesion: 0.36
Nodes (7): check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command(), stdio

### Community 138 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 139 - "search"
Cohesion: 0.36
Nodes (7): found(), line(), Found, Option, Query, Vec, search()

### Community 140 - "NullOutput"
Cohesion: 0.33
Nodes (7): Backend, NullOutput, Arc, AtomicBool, Drop, JoinHandle, Sender

### Community 141 - "row"
Cohesion: 0.36
Nodes (7): HistoryPanel, row(), HistoryEntry, Option, Ui, View, RowClick

### Community 142 - "Known"
Cohesion: 0.47
Nodes (3): Known, name_key(), HashSet

### Community 143 - ".search"
Cohesion: 0.50
Nodes (3): Found, Query, Vec

### Community 145 - "output.rs"
Cohesion: 0.22
Nodes (10): BufferSize, Candidate, device_name(), next_route(), Playing, Route, Device, Error (+2 more)

### Community 146 - "tunnel.rs"
Cohesion: 0.15
Nodes (25): ChildStderr, a_link_is_shown_while_it_works(), a_link_works_only_when_this_app_answers(), check_link(), End, extract_cloudflare_url(), is_error_line(), live_link_works() (+17 more)

### Community 149 - "view.rs"
Cohesion: 0.11
Nodes (47): added_message(), artist_text(), cover_url(), fmt_time(), key_text(), link_kind(), LinkKind, mode_hint() (+39 more)

### Community 151 - "soundfont.rs"
Cohesion: 0.80
Nodes (5): ensure_soundfont_ready(), install(), CancellationToken, PathBuf, Shared

## Knowledge Gaps
- **71 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+66 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `server.rs`, `installer/mod.rs`, `player.rs`, `ThemeChoice`, `auto_queue.rs`, `state/lyric_sync.rs`, `SearchKind`, `translate.rs`, `LyricStyle`, `Path`, `main.rs`, `duration`, `youtube/mod.rs`, `Incoming`, `download_from_any`, `queue.rs`, `process.rs`, `SnapshotShared`, `Stems`, `Config`, `Ytm`, `Shared`, `video.rs`, `tests.rs`, `youtube.rs`, `install`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `GuiQueueItem`, `gui/mod.rs`, `lyrics/mod.rs`, `pal`, `EngineHandle`, `stage.rs`, `media_session.rs`, `sing.rs`, `midi/mod.rs`, `song`, `translation.rs`, `microphone.rs`, `Remote`, `text`, `AddDialog`, `download.rs`, `Value`, `Model`, `Client`, `build.rs`, `LyricLine`, `egui`, `sound_controls.rs`, `matching.rs`, `super`, `installer/lyric_sync.rs`, `youtube_auth/mod.rs`, `genie.rs`, `oauth.rs`, `midi.rs`, `decode_stream`, `testing.rs`, `lyric_sync/mod.rs`, `Language`, `window.rs`, `midi/lyrics.rs`, `recommend_panel.rs`, `scoring.rs`, `PlayMode`, `Switcher`, `Lyrics`, `control.rs`, `sing/worker.rs`, `Station`, `browser.rs`, `Smf`, `Retry`, `render.rs`, `BlockResampler`, `tokens.rs`, `beats.rs`, `phrases.rs`, `parse_lrc`, `AudioHost`, `emk.rs`, `thai.rs`, `musixmatch.rs`, `ChildConn`, `client.rs`, `score.rs`, `EngineSource`, `.load_lyrics`, `TranslationSetting`, `media.rs`, `search`, `Known`, `.search`, `output.rs`, `tunnel.rs`, `view.rs`, `soundfont.rs`?**
  _High betweenness centrality (0.501) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `Producer`, `EngineSource`, `String`, `EngineHandle`, `output.rs`, `consumer.rs`, `Tape`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `scoring.rs`, `video.rs`, `youtube.rs`, `String`, `installer/mod.rs`, `.open_video_streams`, `Client`, `TranslationSetting`, `ThemeChoice`, `EngineHandle`, `auto_queue.rs`, `SearchKind`, `LyricStyle`, `equalizer.rs`, `midi.rs`, `queue.rs`, `microphone.rs`, `Config`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Are the 107 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 107 INFERRED edges - model-reasoned connections that need verification._
- **Are the 66 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 66 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _71 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12313725490196079 - nodes in this community are weakly interconnected._