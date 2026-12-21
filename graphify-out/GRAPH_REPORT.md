# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 16 files · ~34,660 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 641 nodes · 1872 edges · 34 communities (12 shown, 22 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS · INFERRED: 9 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `647c49c6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- audio.rs
- Shared
- gui.rs
- config.rs
- lyrics.rs
- server.rs
- Rustoke 🎤
- media.rs
- push-tag.sh
- installer.rs
- align
- rustoke
- arc
- asyncbufreadext
- bufreader
- devicetrait
- fromsample
- get
- hosttrait
- layout
- margin
- options
- ordering
- path
- pathbuf
- youtube.rs
- richtext
- router
- sampleformat
- sizedsample
- streamtrait
- stroke
- vec2
- youtube_auth.rs

## God Nodes (most connected - your core abstractions)
1. `Shared` - 60 edges
2. `EngineHandle` - 22 edges
3. `RustokeApp` - 21 edges
4. `download_audio()` - 21 edges
5. `EngineState` - 20 edges
6. `install_sherpa_runtime()` - 20 edges
7. `SearchResult` - 20 edges
8. `install_sherpa_model()` - 19 edges
9. `Song` - 19 edges
10. `bold()` - 18 edges

## Surprising Connections (you probably didn't know these)
- `legacy_cookies_path()` --calls--> `app_data_dir()`  [INFERRED]
  src/youtube_auth.rs → src/installer.rs
- `tokens_path()` --calls--> `app_data_dir()`  [INFERRED]
  src/youtube_auth.rs → src/installer.rs
- `download_audio()` --calls--> `run_command()`  [INFERRED]
  src/youtube.rs → src/media.rs
- `Shared` --references--> `EngineHandle`  [EXTRACTED]
  src/state.rs → src/audio.rs
- `RustokeApp` --references--> `AudioHost`  [EXTRACTED]
  src/gui.rs → src/audio.rs

## Import Cycles
- None detected.

## Communities (34 total, 22 thin omitted)

### Community 0 - "audio.rs"
Cohesion: 0.08
Nodes (38): AtomicBool, AtomicU32, Device, Drop, JoinHandle, AudioHost, build_stream(), decode_wav_stereo() (+30 more)

### Community 1 - "Shared"
Cohesion: 0.05
Nodes (70): AsRef, F, Handle, HashMap, Notify, OnceLock, Semaphore, serialize (+62 more)

### Community 2 - "gui.rs"
Cohesion: 0.09
Nodes (66): App, Button, Color32, Context, egui, FontDefinitions, FontFamily, FontId (+58 more)

### Community 3 - "config.rs"
Cohesion: 0.11
Nodes (27): exit, I, mpsc, Config, defaults_are_sane(), help_text(), load_demucs_model_from(), load_saved_demucs_model() (+19 more)

### Community 4 - "lyrics.rs"
Cohesion: 0.14
Nodes (31): deserialize, best_from_items(), candidates_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title() (+23 more)

### Community 5 - "server.rs"
Cohesion: 0.18
Nodes (29): ApiError, Html, Query, api_install_cancel(), api_install_retry(), api_queue(), api_remove(), api_search() (+21 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.11
Nodes (18): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+10 more)

### Community 7 - "media.rs"
Cohesion: 0.14
Nodes (26): command, Output, check_dependencies(), CmdError, Deps, find_file_recursive(), CancellationToken, Duration (+18 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "installer.rs"
Cohesion: 0.08
Nodes (78): SherpaModel, app_data_dir(), cancel(), clean_line(), cloudflared_asset(), cloudflared_asset_is_known(), demucs_venv_dir(), download_file() (+70 more)

### Community 25 - "youtube.rs"
Cohesion: 0.13
Nodes (41): Fn, HeaderMap, InnertubeError, PlayerResponse, Send, audio_ext_for_mime(), download_audio(), download_range_once() (+33 more)

### Community 33 - "youtube_auth.rs"
Cohesion: 0.07
Nodes (54): AtomicUsize, AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, describe_oauth_error() (+46 more)

## Knowledge Gaps
- **15 isolated node(s):** `rustoke`, `LyricsAction`, `ฟีเจอร์`, `Ubuntu / Debian`, `Windows (PowerShell)` (+10 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Shared` connect `Shared` to `audio.rs`, `config.rs`, `server.rs`, `media.rs`, `installer.rs`?**
  _High betweenness centrality (0.141) - this node is a cross-community bridge._
- **Why does `State` connect `server.rs` to `Shared`, `youtube_auth.rs`?**
  _High betweenness centrality (0.073) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `audio.rs` to `Shared`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **What connects `rustoke`, `LyricsAction`, `ฟีเจอร์` to the rest of the system?**
  _15 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `audio.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08065268065268065 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.05486327448944271 - nodes in this community are weakly interconnected._
- **Should `gui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09074074074074075 - nodes in this community are weakly interconnected._