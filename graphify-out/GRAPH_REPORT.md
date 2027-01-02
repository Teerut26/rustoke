# Graph Report - rustoke  (2027-01-02)

## Corpus Check
- 166 files · ~167,204 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3918 nodes · 11216 edges · 137 communities (130 shown, 7 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 774 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ac9e5c95`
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
- media_session.rs
- rustoke
- setup
- mic.rs
- auto_queue.rs
- align.rs
- output.rs
- translate.rs
- LyricStyle
- Path
- thai.rs
- duration
- consumer.rs
- SongStatus
- parse_lrc
- download_from_any
- queue.rs
- process.rs
- SnapshotShared
- search
- PlayMode
- Config
- .search
- youtube_auth/mod.rs
- video.rs
- tests.rs
- youtube.rs
- or_cancelled
- paths.rs
- .open_video_streams
- widgets.rs
- youtube/mod.rs
- Lyrics
- gui/mod.rs
- LyricsDialog
- RadioPage
- EngineHandle
- main.rs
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
- song
- translation.rs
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
- vite.config.ts
- matching.rs
- Resampler
- super
- installer/lyric_sync.rs
- Incoming
- genie.rs
- search
- midi.rs
- decode_stream
- testing.rs
- state/lyric_sync.rs
- beat/worker.rs
- window.rs
- midi/lyrics.rs
- recommend_panel.rs
- scoring.rs
- Stems
- Switcher
- deps.rs
- produce_chunk
- judge.rs
- ThemeChoice
- TranslationSetting
- sing/worker.rs
- Station
- browser.rs
- query
- Smf
- Retry
- render.rs
- ref:stylesheet:web/src/styles.css
- BlockResampler
- Language
- ref_react_dom
- beats.rs
- search
- AudioHost
- emk.rs
- echo.rs
- egui
- ChildConn
- pitch.rs
- score.rs
- singing.rs
- translation_cache.rs
- media.rs
- util.rs
- Requests
- radio_panel.rs
- .load_lyrics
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
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/lyrics.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`
- 5-file cycle: `src/installer/sing.rs -> src/midi/mod.rs -> src/midi/library.rs -> src/midi/testing.rs -> src/model.rs -> src/installer/sing.rs`

## Communities (137 total, 7 thin omitted)

### Community 0 - "library.rs"
Cohesion: 0.12
Nodes (41): bare(), Cache, cache_key(), Cached, closeness(), codes(), emk(), emk_names() (+33 more)

### Community 1 - "Shared"
Cohesion: 0.05
Nodes (28): AsyncMutex, Semaphore, detect_local_ip(), Arc, AtomicBool, AtomicUsize, CancellationToken, Default (+20 more)

### Community 2 - "player_bar.rs"
Cohesion: 0.13
Nodes (34): Slider, a_guide_melody_is_never_being_removed(), Bar, column(), control_row(), cuts_vocals(), gain_slider(), plays_midi() (+26 more)

### Community 3 - "config.rs"
Cohesion: 0.10
Nodes (50): load_saved_auto_queue(), load_saved_beat_counter_off(), load_saved_lyric_sync_off(), load_saved_midi_folder(), load_saved_reactions_off(), load_saved_score_secs(), load_saved_scoring_off(), load_saved_soundfont() (+42 more)

### Community 4 - "cover.rs"
Cohesion: 0.07
Nodes (45): BindGroup, Key, RenderPipeline, Sampler, Covers, covers_are_square(), decode(), download() (+37 more)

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

### Community 10 - "media_session.rs"
Cohesion: 0.12
Nodes (26): MediaControlEvent, MediaControls, SeekDirection, Clock, handle(), Arc, CreationContext, Drop (+18 more)

### Community 12 - "setup"
Cohesion: 0.08
Nodes (44): FontDefinitions, FontFamily, RangeInclusive, a_translation_has_its_own_size_up_to_that_of_its_line(), controls(), percent(), Context, Id (+36 more)

### Community 13 - "mic.rs"
Cohesion: 0.13
Nodes (19): DeviceDescription, automatic_device(), built_in_likeness(), device_name(), Mic, MicList, open_stream(), Arc (+11 more)

### Community 14 - "auto_queue.rs"
Cohesion: 0.12
Nodes (23): auto_queue_loop(), AutoQueue, failed_and_doubled_songs_are_taken_out(), Filler, found(), it_follows_a_chosen_song_until_it_is_turned_off(), live_queue_is_filled_and_topped_up(), new_songs_take_turns_between_all_picked_ones() (+15 more)

### Community 15 - "align.rs"
Cohesion: 0.26
Nodes (24): a_shift_of_the_whole_song_is_found(), each_part_of_a_song_can_be_off_differently(), Found, good_lyrics_stay_as_they_are(), judge(), Letter, line_times(), lyrics_of_another_song_are_left_alone() (+16 more)

### Community 16 - "output.rs"
Cohesion: 0.19
Nodes (17): Backend, Candidate, device_list(), Message, next_route(), null_info(), NullOutput, OutputStatus (+9 more)

### Community 17 - "translate.rs"
Cohesion: 0.20
Nodes (21): Answer, ask_google(), ask_unison(), batches(), batches_keep_scripts_apart_and_stay_small(), by_source(), is_han(), is_hangul() (+13 more)

### Community 18 - "LyricStyle"
Cohesion: 0.11
Nodes (13): load_lyric_font_from(), load_lyric_style_from(), load_saved_lyric_font(), load_saved_lyric_style(), LyricLayout, LyricLook, LyricPreset, LyricStyle (+5 more)

### Community 19 - "Path"
Cohesion: 0.22
Nodes (20): MicDevice, OutputDevice, load_equalizer_from(), load_microphone_from(), load_output_device_from(), load_queue_limit_from(), load_saved_equalizer(), load_saved_microphone() (+12 more)

### Community 20 - "thai.rs"
Cohesion: 0.27
Nodes (9): json, credit(), has_thai(), only_the_song_is_named_in_thai(), Option, Range, SearchResult, thai_title() (+1 more)

### Community 21 - "duration"
Cohesion: 0.13
Nodes (15): deserialize, duration, mono(), ExactSizeIterator, T, Item, request(), Found (+7 more)

### Community 22 - "consumer.rs"
Cohesion: 0.15
Nodes (24): assert_nowhere(), assert_plays_from(), AudioChunk, AudioConsumer, chunk(), fed_by_hand(), fill(), frames_are_written_for_any_channel_count() (+16 more)

### Community 23 - "SongStatus"
Cohesion: 0.18
Nodes (4): Into, Option, Self, SongStatus

### Community 24 - "parse_lrc"
Cohesion: 0.39
Nodes (6): clean_lyric_text(), parse_basic_lrc(), parse_lrc(), parse_timestamp_tag(), Option, Vec

### Community 25 - "download_from_any"
Cohesion: 0.16
Nodes (24): backoff(), check_cancelled(), download_audio(), download_from_any(), fetch_file(), fetch_segment(), fetch_segments(), or_cancelled() (+16 more)

### Community 26 - "queue.rs"
Cohesion: 0.15
Nodes (24): announces_the_song_that_will_really_play(), check_owner(), clean_name(), failed_songs_are_not_in_round_robin_or_picked(), Inner, inner_with(), is_prep_turn(), next_ready_song_is_on_stage_as_soon_as_the_last_one_ends() (+16 more)

### Community 27 - "process.rs"
Cohesion: 0.12
Nodes (29): E, ExitStatus, IntoIterator, InstallError, Self, Download, extract_archive(), failed() (+21 more)

### Community 28 - "SnapshotShared"
Cohesion: 0.12
Nodes (11): load_f32(), load_f64(), monotonic_secs(), AtomicBool, AtomicU32, AtomicU64, EqGains, Mutex (+3 more)

### Community 29 - "search"
Cohesion: 0.33
Nodes (6): Found, Option, Query, Vec, search(), unpack()

### Community 30 - "PlayMode"
Cohesion: 0.30
Nodes (6): PlayMode, clip_or(), Arc, SearchResult, Self, Shared

### Community 31 - "Config"
Cohesion: 0.16
Nodes (13): I, Config, defaults_are_sane(), env_value(), help_text(), load_separation_model_from(), parse_headless_no_tunnel(), parse_port() (+5 more)

### Community 32 - ".search"
Cohesion: 0.50
Nodes (3): Found, Query, Vec

### Community 33 - "youtube_auth/mod.rs"
Cohesion: 0.06
Nodes (52): AxumState, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, device_poll_and_refresh_against_mock(), live_request_device_code(), load_initial_state() (+44 more)

### Community 34 - "video.rs"
Cohesion: 0.05
Nodes (53): FrameWaker, ActiveDecoder, broken_video_is_reported_after_one_retry(), Decoder, FrameFormat, live_video_opens_and_follows_seeks(), OpeningVideo, Picture (+45 more)

### Community 35 - "tests.rs"
Cohesion: 0.08
Nodes (43): call(), found(), Found, Instant, Option, PathBuf, Query, Vec (+35 more)

### Community 36 - "youtube.rs"
Cohesion: 0.06
Nodes (50): AcquireError, AsRef, P, shared, acquire(), check_cancelled(), fmt_dur(), fmt_size() (+42 more)

### Community 37 - "or_cancelled"
Cohesion: 0.29
Nodes (11): ensure_ffmpeg_ready(), ffmpeg_url(), gunzip(), install(), Arc, CancellationToken, Path, Shared (+3 more)

### Community 38 - "paths.rs"
Cohesion: 0.23
Nodes (17): cloudflared_asset(), cloudflared_asset_is_known(), install(), CancellationToken, Shared, app_data_dir(), env_dir(), exe() (+9 more)

### Community 39 - ".open_video_streams"
Cohesion: 0.09
Nodes (27): SongVideo, a_song_cut_off_while_playing_is_downloaded_again(), director_loop(), NotStarted, Arc, FnOnce, From, Future (+19 more)

### Community 40 - "widgets.rs"
Cohesion: 0.10
Nodes (45): PointerButton, candidate_row(), Ui, badge(), centered_row(), Field, fmt_time(), icon_tab() (+37 more)

### Community 41 - "youtube/mod.rs"
Cohesion: 0.13
Nodes (29): InnertubeError, extracts_playlist_ids_from_urls(), fetch_player_response(), fetch_video(), is_login_error(), is_valid_video_id(), is_youtube_url(), live_playlist_lists_songs() (+21 more)

### Community 42 - "Lyrics"
Cohesion: 0.13
Nodes (14): Collection, Lyrics, LyricWord, Playlist, Arc, Instant, PathBuf, Track (+6 more)

### Community 43 - "gui/mod.rs"
Cohesion: 0.13
Nodes (20): Fade, fades_in_once_per_page(), Option, Page, repaint_delay(), Arc, Context, CreationContext (+12 more)

### Community 44 - "LyricsDialog"
Cohesion: 0.10
Nodes (34): Action, Busy, LyricsDialog, LyricsTarget, Msg, Arc, Context, Future (+26 more)

### Community 45 - "RadioPage"
Cohesion: 0.14
Nodes (15): max_playlist_songs, live_radio_and_hits(), live_search_pages_corrects_and_opens_lists(), live_suggestions(), RadioPage, RadioStyle, Option, Playlist (+7 more)

### Community 46 - "EngineHandle"
Cohesion: 0.13
Nodes (8): controls_are_not_blocked_by_the_waiting_producer(), EngineHandle, Arc, FnOnce, Receiver, Self, the_guide_melody_has_a_level_of_its_own(), the_next_song_keeps_the_levels_chosen_on_the_desktop()

### Community 47 - "main.rs"
Cohesion: 0.30
Nodes (11): exit, bind_port(), main(), print_headless_info(), Arc, Shared, TcpListener, UnboundedReceiver (+3 more)

### Community 48 - "Judge"
Cohesion: 0.18
Nodes (8): Judge, real_songs_score_against_their_guide_melody(), Iterator, Self, Tally, tells_about_the_last_seconds_while_the_song_goes_on(), too_little_singing_gives_no_score(), Singing

### Community 49 - "build-linux.sh"
Cohesion: 0.50
Nodes (3): APPIMAGE_EXTRACT_AND_RUN, LDAI_OUTPUT, build-linux.sh script

### Community 50 - "stage.rs"
Cohesion: 0.25
Nodes (19): header(), lyrics_view(), Context, Option, RenderState, Self, Shared, Song (+11 more)

### Community 54 - "Tape"
Cohesion: 0.16
Nodes (21): a_reader_gets_what_is_written_after_it_once(), a_slow_reader_goes_on_from_the_newest(), nowhere_survives_the_tape(), read(), readers_do_not_disturb_each_other(), AtomicU64, Box, Default (+13 more)

### Community 55 - "equalizer.rs"
Cohesion: 0.12
Nodes (24): Recent, a_band_is_heard_at_its_gain_below_the_headroom(), a_broken_sample_is_forgotten(), a_change_is_complete_in_a_moment(), a_full_scale_tone_never_clips(), a_low_sample_rate_leaves_the_high_bands_out(), assert_gain(), Band (+16 more)

### Community 56 - "GuiQueueItem"
Cohesion: 0.12
Nodes (30): EngineSnapshot, appears_for_the_last_seconds(), engine(), is_fading(), opacity(), paint(), Rect, Ui (+22 more)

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
Cohesion: 0.12
Nodes (29): blend(), ids(), is_backing_track(), Known, lists_take_turns_without_repeats_or_sung_songs(), live_hits_have_songs_to_sing(), name_key(), Recommend (+21 more)

### Community 61 - "translation.rs"
Cohesion: 0.19
Nodes (14): a_translation_of_replaced_lyrics_is_dropped(), cache_dir(), keep(), next_song(), Arc, Duration, Option, PathBuf (+6 more)

### Community 62 - "karaoke.rs"
Cohesion: 0.06
Nodes (78): Glyph, hashmap, Mesh, blurred(), Entry, full_uv(), gaussian(), gaussian_spreads_evenly_and_keeps_the_total() (+70 more)

### Community 63 - "microphone.rs"
Cohesion: 0.14
Nodes (19): a_constant_offset_is_not_a_voice(), an_older_test_cannot_change_a_newer_one(), Ear, hear(), Hearing, live_microphone_hears(), Microphone, MicTest (+11 more)

### Community 64 - "SearchTab.tsx"
Cohesion: 0.06
Nodes (45): ref_lucide_react, ref_react, App(), Tab, TABS, Banners(), Cover(), Meta() (+37 more)

### Community 65 - "Remote"
Cohesion: 0.08
Nodes (16): Cell, Function, Rc, RefCell, App, is_picked_video(), Refresh, Remote (+8 more)

### Community 66 - "pal"
Cohesion: 0.14
Nodes (50): RichText, beat_section(), change_translation(), cheers_section(), drawn(), equalizer_section(), every_tab_can_be_picked_and_fits_the_panel(), Group (+42 more)

### Community 67 - "devDependencies"
Cohesion: 0.07
Nodes (29): lucide-react, react, react-dom, @types/react, @types/react-dom, typescript, vite, vite-plugin-singlefile (+21 more)

### Community 68 - "AddDialog"
Cohesion: 0.07
Nodes (51): Output, a_clicked_suggestion_is_searched_for(), a_failed_page_waits_for_a_click(), Action, AddDialog, album(), albums_open_and_lead_back_and_everything_fits(), key() (+43 more)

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
Cohesion: 0.06
Nodes (77): Value, between(), between_finds_page_values(), CallError, network_error(), Error, Instant, Mutex (+69 more)

### Community 73 - "Model"
Cohesion: 0.09
Nodes (16): Model, PlaylistInfo, Collection, Default, HashSet, Into, Option, Recommend (+8 more)

### Community 74 - "Client"
Cohesion: 0.11
Nodes (21): Spawn, a_failing_cpu_worker_is_restarted_once_a_segment(), a_failing_gpu_is_replaced_by_the_cpu(), another_model_needs_another_worker(), Client, Conn, Ep, Fake (+13 more)

### Community 75 - "build.rs"
Cohesion: 0.35
Nodes (12): embed_windows_version(), env(), main(), modified(), npm(), Command, Option, Path (+4 more)

### Community 76 - "LyricLine"
Cohesion: 0.17
Nodes (23): BytesStart, attribute(), HeadTranslations, line_from_pieces(), one_line(), Paragraph, parse_pieces(), parse_richsync() (+15 more)

### Community 77 - "engine.rs"
Cohesion: 0.12
Nodes (23): a_little_vocal_ahead_does_not_make_the_singer_come_and_go(), a_separated_vocal_follows_its_level_from_the_first_note(), a_vocal_separated_while_playing_is_used_at_once(), copy_planar(), EngineState, LoadedTrack, make_stretcher(), pitch_ratio() (+15 more)

### Community 78 - "QrPanel"
Cohesion: 0.19
Nodes (15): check_row(), Link, Link<'a>, qr_image_has_quiet_zone_and_finder_pattern(), qr_pixels(), QrPanel, ColorImage, Option (+7 more)

### Community 79 - "sound_controls.rs"
Cohesion: 0.12
Nodes (40): plays_on_the_best_device_there_is(), the_list_has_every_device_once_and_tells_them_apart(), a_change_is_saved_once_when_the_mouse_is_released(), a_missing_device_is_explained(), band_slider(), bands(), device(), device_list() (+32 more)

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
Cohesion: 0.13
Nodes (24): off(), Found, Query, Vec, search(), json(), names(), RequestBuilder (+16 more)

### Community 85 - "installer/lyric_sync.rs"
Cohesion: 0.50
Nodes (7): ensure_lyric_sync_ready(), fetch(), Asset, CancellationToken, Path, Shared, unpack()

### Community 86 - "Incoming"
Cohesion: 0.12
Nodes (18): AsyncFnOnce, Condvar, End, an_unreadable_file_ends_the_download(), decode_into(), receive(), a_failed_download_is_an_error_after_what_arrived(), a_reader_waits_for_parts_in_any_order() (+10 more)

### Community 87 - "genie.rs"
Cohesion: 0.25
Nodes (13): unescape(), link_text(), page(), parse_duration(), parse_lyrics(), parse_search(), Found, Option (+5 more)

### Community 88 - "search"
Cohesion: 0.36
Nodes (7): found(), line(), Found, Option, Query, Vec, search()

### Community 89 - "midi.rs"
Cohesion: 0.08
Nodes (27): Entry, mpsc, library_hint(), Control, everyone_can_pause_and_skip_but_only_the_owner_can_adjust(), Self, Song, Shared (+19 more)

### Community 90 - "decode_stream"
Cohesion: 0.15
Nodes (24): CodecParameters, Fft, OpusDecoder, Packet, any_channel_count_becomes_stereo(), Codec, decode_stream(), failed() (+16 more)

### Community 91 - "testing.rs"
Cohesion: 0.16
Nodes (14): chunk(), flat(), pack(), Parts, Arc, Drop, Path, PathBuf (+6 more)

### Community 92 - "state/lyric_sync.rs"
Cohesion: 0.06
Nodes (63): BTreeMap, Models, Asset, installed(), plan(), remove(), PathBuf, words() (+55 more)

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
Cohesion: 0.21
Nodes (21): Action, both_layouts_fit_and_their_buttons_work(), click(), empty_note(), frame(), page(), pages_move_on_and_start_over(), RecommendPanel (+13 more)

### Community 97 - "scoring.rs"
Cohesion: 0.12
Nodes (22): at(), Board, finish(), only_songs_sung_to_the_end_get_a_card(), original_vocal(), report(), Arc, AtomicBool (+14 more)

### Community 98 - "Stems"
Cohesion: 0.06
Nodes (50): ordering, Model, Option, a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate(), a_part_of_the_vocal_is_there_once_all_of_it_is_made(), a_song_can_be_used_while_it_arrives(), cross_fade(), Guide (+42 more)

### Community 99 - "Switcher"
Cohesion: 0.21
Nodes (10): BufferSize, MixerDeviceSink, device_name(), find_device(), Playing, Route, Device, Host (+2 more)

### Community 100 - "deps.rs"
Cohesion: 0.43
Nodes (7): check_and_publish(), dependency_check_task(), refresh_dependencies(), Arc, Deps, Option, Shared

### Community 101 - "produce_chunk"
Cohesion: 0.25
Nodes (10): ChunkSender, produce_chunk(), Produced, Producer, producer_loop(), AtomicBool, Drop, JoinHandle (+2 more)

### Community 102 - "judge.rs"
Cohesion: 0.18
Nodes (22): a_loud_song_hides_the_singer_only_when_it_is_far_too_loud(), band(), follows_the_key_and_ignores_the_guide(), good_singer(), good_singing_scores_high_and_wrong_notes_low(), leftover(), level(), melody() (+14 more)

### Community 103 - "ThemeChoice"
Cohesion: 0.33
Nodes (3): load_saved_theme(), load_theme_from(), ThemeChoice

### Community 104 - "TranslationSetting"
Cohesion: 0.53
Nodes (6): load_saved_translation(), load_translation_from(), save_translation(), save_translation_to(), translation_is_off_until_chosen_and_remembers_the_language(), TranslationSetting

### Community 105 - "sing/worker.rs"
Cohesion: 0.13
Nodes (26): Complex32, Environment, SessionBuilder, cpu_session(), end_with_app(), lower_priority(), main(), Mdx (+18 more)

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
Cohesion: 0.42
Nodes (5): a_broken_device_is_tried_less_and_less_often(), Retry, retry_wait(), Duration, Instant

### Community 111 - "render.rs"
Cohesion: 0.18
Nodes (21): level(), limit(), loudness(), play(), play_sample(), plays_the_melody_apart_and_in_the_mix(), refuses_a_song_of_hours(), render() (+13 more)

### Community 113 - "BlockResampler"
Cohesion: 0.27
Nodes (9): Async, BlockResampler, converted(), drops_what_the_device_cannot_play(), keeps_pitch_and_level_without_clicks_between_blocks(), FnOnce, Self, Vec (+1 more)

### Community 114 - "Language"
Cohesion: 0.19
Nodes (11): answers_are_matched_line_by_line(), ask(), ask_blocking(), Language, read_answer(), HashMap, Option, Self (+3 more)

### Community 116 - "beats.rs"
Cohesion: 0.20
Nodes (16): beat_loop(), beats_that_are_heard_soon_are_found_first(), Job, next_job(), Arc, Handle, HashMap, Option (+8 more)

### Community 118 - "search"
Cohesion: 0.36
Nodes (8): escape(), parse(), results_are_read(), Found, Query, Vec, search(), tag()

### Community 119 - "AudioHost"
Cohesion: 0.23
Nodes (10): MutexGuard, a_silent_host_remembers_the_choice(), AudioHost, init_audio(), init_device_audio(), init_null_audio(), live_switching_between_devices(), locked() (+2 more)

### Community 120 - "emk.rs"
Cohesion: 0.23
Nodes (9): directory(), Info, Pack, Option, Range, Self, Vec, the_melody_is_on_channel_9_unless_said_otherwise() (+1 more)

### Community 121 - "echo.rs"
Cohesion: 0.21
Nodes (12): C, cancel(), find_delay(), Frames, Arc, Option, RealToComplex, Self (+4 more)

### Community 122 - "egui"
Cohesion: 0.08
Nodes (39): egui, Screen, paint(), Context, Rect, add_here(), install_card(), missing_dependencies() (+31 more)

### Community 126 - "ChildConn"
Cohesion: 0.13
Nodes (14): BufReader, BufWriter, ChildStdin, ChildStdout, ChildConn, Arc, Child, Drop (+6 more)

### Community 129 - "pitch.rs"
Cohesion: 0.26
Nodes (8): distance(), finds_notes_of_low_and_high_voices(), Note, PitchFinder, Arc, ComplexToReal, Option, Self

### Community 130 - "score.rs"
Cohesion: 0.15
Nodes (20): arc, instant, card(), compliment(), counted(), counts_up_to_the_points(), everything_fits_and_nothing_overlaps_or_jumps(), icons_have_glyphs() (+12 more)

### Community 131 - "singing.rs"
Cohesion: 0.52
Nodes (6): paint(), Rect, Ui, View, show(), stays_inside_the_corner()

### Community 136 - "translation_cache.rs"
Cohesion: 0.42
Nodes (10): Lines, file(), keeps_what_is_used_and_fits(), load(), Option, Path, PathBuf, store() (+2 more)

### Community 137 - "media.rs"
Cohesion: 0.36
Nodes (7): check_dependencies(), CmdError, Deps, CancellationToken, Duration, run_command(), stdio

### Community 138 - "util.rs"
Cohesion: 0.29
Nodes (4): find_file(), Option, Path, PathBuf

### Community 140 - "Requests"
Cohesion: 0.20
Nodes (20): Requests, auto_queue_switch(), empty_queue(), item(), place_tag(), queue_row(), Color32, Option (+12 more)

### Community 141 - "radio_panel.rs"
Cohesion: 0.09
Nodes (30): HistoryPanel, row(), HistoryEntry, Option, Ui, View, Action, card() (+22 more)

### Community 144 - ".load_lyrics"
Cohesion: 0.42
Nodes (4): FnOnce, Option, Song, Shared

### Community 145 - "EngineSource"
Cohesion: 0.16
Nodes (12): ChannelCount, SampleRate, a_busy_consumer_is_silence_instead_of_a_wait(), EngineSource, Feed, Error, Iterator, Self (+4 more)

### Community 146 - "tunnel.rs"
Cohesion: 0.15
Nodes (25): ChildStderr, a_link_is_shown_while_it_works(), a_link_works_only_when_this_app_answers(), check_link(), End, extract_cloudflare_url(), is_error_line(), live_link_works() (+17 more)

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
- **70 isolated node(s):** `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN`, `LDAI_OUTPUT`, `build-macos.sh script` (+65 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `String` connect `String` to `library.rs`, `Shared`, `player_bar.rs`, `config.rs`, `server.rs`, `installer/mod.rs`, `media_session.rs`, `setup`, `mic.rs`, `auto_queue.rs`, `output.rs`, `translate.rs`, `LyricStyle`, `Path`, `thai.rs`, `duration`, `SongStatus`, `parse_lrc`, `download_from_any`, `queue.rs`, `process.rs`, `SnapshotShared`, `search`, `PlayMode`, `Config`, `.search`, `youtube_auth/mod.rs`, `video.rs`, `tests.rs`, `youtube.rs`, `or_cancelled`, `paths.rs`, `.open_video_streams`, `widgets.rs`, `youtube/mod.rs`, `Lyrics`, `gui/mod.rs`, `LyricsDialog`, `RadioPage`, `EngineHandle`, `main.rs`, `stage.rs`, `GuiQueueItem`, `sing.rs`, `midi/mod.rs`, `song`, `translation.rs`, `microphone.rs`, `Remote`, `pal`, `AddDialog`, `download.rs`, `Value`, `Model`, `Client`, `build.rs`, `LyricLine`, `QrPanel`, `sound_controls.rs`, `matching.rs`, `super`, `installer/lyric_sync.rs`, `Incoming`, `genie.rs`, `search`, `midi.rs`, `decode_stream`, `testing.rs`, `state/lyric_sync.rs`, `beat/worker.rs`, `window.rs`, `midi/lyrics.rs`, `recommend_panel.rs`, `scoring.rs`, `Stems`, `Switcher`, `ThemeChoice`, `TranslationSetting`, `sing/worker.rs`, `Station`, `browser.rs`, `Smf`, `Retry`, `render.rs`, `BlockResampler`, `Language`, `beats.rs`, `search`, `AudioHost`, `emk.rs`, `egui`, `ChildConn`, `score.rs`, `media.rs`, `Requests`, `radio_panel.rs`, `.load_lyrics`, `EngineSource`, `tunnel.rs`, `view.rs`, `soundfont.rs`?**
  _High betweenness centrality (0.526) - this node is a cross-community bridge._
- **Why does `SnapshotShared` connect `SnapshotShared` to `produce_chunk`, `String`, `EngineHandle`, `output.rs`, `EngineSource`, `consumer.rs`, `Tape`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Why does `Shared` connect `Shared` to `scoring.rs`, `video.rs`, `youtube.rs`, `String`, `installer/mod.rs`, `ThemeChoice`, `Client`, `.open_video_streams`, `TranslationSetting`, `RadioPage`, `EngineHandle`, `auto_queue.rs`, `LyricStyle`, `equalizer.rs`, `midi.rs`, `queue.rs`, `microphone.rs`, `Config`?**
  _High betweenness centrality (0.025) - this node is a cross-community bridge._
- **Are the 106 inferred relationships involving `pal()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`pal()` has 106 INFERRED edges - model-reasoned connections that need verification._
- **Are the 65 inferred relationships involving `text()` (e.g. with `.collection_row()` and `.contents()`) actually correct?**
  _`text()` has 65 INFERRED edges - model-reasoned connections that need verification._
- **What connects `rustoke`, `build-linux.sh script`, `APPIMAGE_EXTRACT_AND_RUN` to the rest of the system?**
  _70 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `library.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12313725490196079 - nodes in this community are weakly interconnected._