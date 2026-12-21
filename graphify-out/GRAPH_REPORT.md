# Graph Report - rustoke  (2026-12-21)

## Corpus Check
- 15 files · ~28,272 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 544 nodes · 1493 edges · 34 communities (11 shown, 23 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS · INFERRED: 7 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `13abb1e1`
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
- post
- richtext
- router
- sampleformat
- sizedsample
- streamtrait
- stroke
- vec2
- youtube_auth.rs

## God Nodes (most connected - your core abstractions)
1. `Shared` - 52 edges
2. `EngineHandle` - 22 edges
3. `EngineState` - 20 edges
4. `State` - 20 edges
5. `SearchResult` - 19 edges
6. `run_login()` - 17 edges
7. `AudioHost` - 16 edges
8. `Config` - 16 edges
9. `bold()` - 16 edges
10. `RustokeApp` - 16 edges

## Surprising Connections (you probably didn't know these)
- `cookies_path()` --calls--> `app_data_dir()`  [INFERRED]
  src/youtube_auth.rs → src/installer.rs
- `tokens_path()` --calls--> `app_data_dir()`  [INFERRED]
  src/youtube_auth.rs → src/installer.rs
- `Shared` --references--> `EngineHandle`  [EXTRACTED]
  src/state.rs → src/audio.rs
- `RustokeApp` --references--> `AudioHost`  [EXTRACTED]
  src/gui.rs → src/audio.rs
- `run_pipeline()` --references--> `Config`  [EXTRACTED]
  src/state.rs → src/config.rs

## Import Cycles
- None detected.

## Communities (34 total, 23 thin omitted)

### Community 0 - "audio.rs"
Cohesion: 0.08
Nodes (39): AtomicBool, AtomicU32, AtomicU64, Device, Drop, JoinHandle, AudioHost, build_stream() (+31 more)

### Community 1 - "Shared"
Cohesion: 0.06
Nodes (62): F, FnOnce, Handle, Instant, Notify, OnceLock, Semaphore, serialize (+54 more)

### Community 2 - "gui.rs"
Cohesion: 0.11
Nodes (54): App, Button, Color32, Context, egui, FontFamily, FontId, Frame (+46 more)

### Community 3 - "media.rs"
Cohesion: 0.12
Nodes (34): command, Output, Config, Default, check_dependencies(), CmdError, cookie_args_are_optional(), Deps (+26 more)

### Community 4 - "lyrics.rs"
Cohesion: 0.20
Nodes (21): deserialize, best_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title(), fetch_lyrics() (+13 more)

### Community 5 - "server.rs"
Cohesion: 0.17
Nodes (30): ApiError, Html, api_install_cancel(), api_install_retry(), api_queue(), api_remove(), api_search(), api_state() (+22 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.11
Nodes (18): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+10 more)

### Community 7 - "config.rs"
Cohesion: 0.14
Nodes (22): exit, I, mpsc, defaults_are_sane(), help_text(), load_demucs_model_from(), load_saved_demucs_model(), parse_headless_no_tunnel() (+14 more)

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "installer.rs"
Cohesion: 0.11
Nodes (50): R, app_data_dir(), cancel(), clean_line(), cloudflared_asset(), cloudflared_asset_is_known(), demucs_venv_dir(), extract_tgz() (+42 more)

### Community 33 - "youtube_auth.rs"
Cohesion: 0.06
Nodes (75): AtomicUsize, AxumHeaderMap, Form, HeaderMap, IntoResponse, Response, absorb_cookies(), clean_field() (+67 more)

## Knowledge Gaps
- **14 isolated node(s):** `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian`, `Windows (PowerShell)`, `ตัวเลือก CLI` (+9 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Shared` connect `Shared` to `audio.rs`, `installer.rs`, `media.rs`, `server.rs`?**
  _High betweenness centrality (0.157) - this node is a cross-community bridge._
- **Why does `State` connect `server.rs` to `Shared`, `youtube_auth.rs`?**
  _High betweenness centrality (0.106) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `audio.rs` to `Shared`?**
  _High betweenness centrality (0.082) - this node is a cross-community bridge._
- **What connects `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian` to the rest of the system?**
  _14 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `audio.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07869742198100407 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.05964912280701754 - nodes in this community are weakly interconnected._
- **Should `gui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10962301587301587 - nodes in this community are weakly interconnected._