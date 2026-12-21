# Graph Report - rustoke  (2026-12-22)

## Corpus Check
- 16 files · ~28,873 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 563 nodes · 1498 edges · 34 communities (12 shown, 22 thin omitted)
- Extraction: 99% EXTRACTED · 1% INFERRED · 0% AMBIGUOUS · INFERRED: 9 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a0494d75`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- audio.rs
- Shared
- gui.rs
- media.rs
- lyrics.rs
- server.rs
- Rustoke 🎤
- config.rs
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
1. `Shared` - 56 edges
2. `EngineHandle` - 22 edges
3. `EngineState` - 20 edges
4. `SearchResult` - 20 edges
5. `download_audio()` - 19 edges
6. `Song` - 18 edges
7. `State` - 17 edges
8. `AudioHost` - 16 edges
9. `bold()` - 16 edges
10. `RustokeApp` - 16 edges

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
Nodes (38): AtomicBool, AtomicU32, AtomicU64, Device, Drop, JoinHandle, AudioHost, build_stream() (+30 more)

### Community 1 - "Shared"
Cohesion: 0.05
Nodes (73): AsRef, F, FnOnce, Handle, HashMap, Notify, OnceLock, Semaphore (+65 more)

### Community 2 - "gui.rs"
Cohesion: 0.10
Nodes (56): App, Button, Color32, Context, egui, FontFamily, FontId, Frame (+48 more)

### Community 3 - "media.rs"
Cohesion: 0.13
Nodes (25): command, Output, check_dependencies(), CmdError, Deps, find_file_recursive(), CancellationToken, Duration (+17 more)

### Community 4 - "lyrics.rs"
Cohesion: 0.20
Nodes (21): deserialize, best_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title(), fetch_lyrics() (+13 more)

### Community 5 - "server.rs"
Cohesion: 0.17
Nodes (29): ApiError, Html, Query, api_install_cancel(), api_install_retry(), api_queue(), api_remove(), api_search() (+21 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.11
Nodes (18): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+10 more)

### Community 7 - "config.rs"
Cohesion: 0.13
Nodes (25): exit, I, mpsc, Config, defaults_are_sane(), help_text(), load_demucs_model_from(), load_saved_demucs_model() (+17 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "installer.rs"
Cohesion: 0.10
Nodes (54): R, app_data_dir(), cancel(), clean_line(), cloudflared_asset(), cloudflared_asset_is_known(), demucs_venv_dir(), ensure_demucs_diffq() (+46 more)

### Community 25 - "youtube.rs"
Cohesion: 0.13
Nodes (24): Fn, InnertubeError, PlayerResponse, Send, audio_ext_for_mime(), download_audio(), DownloadProgress, DownloadStage (+16 more)

### Community 33 - "youtube_auth.rs"
Cohesion: 0.08
Nodes (54): AtomicUsize, AxumState, IntoResponse, OAuth2ClientID, OAuth2Tokens, post, SessionOptions, describe_oauth_error() (+46 more)

## Knowledge Gaps
- **14 isolated node(s):** `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian`, `Windows (PowerShell)`, `ตัวเลือก CLI` (+9 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Shared` connect `Shared` to `audio.rs`, `youtube_auth.rs`, `media.rs`, `config.rs`, `installer.rs`?**
  _High betweenness centrality (0.160) - this node is a cross-community bridge._
- **Why does `State` connect `youtube_auth.rs` to `Shared`, `server.rs`?**
  _High betweenness centrality (0.092) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `audio.rs` to `Shared`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._
- **What connects `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian` to the rest of the system?**
  _14 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `audio.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08065268065268065 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.05330564209068882 - nodes in this community are weakly interconnected._
- **Should `gui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1048951048951049 - nodes in this community are weakly interconnected._