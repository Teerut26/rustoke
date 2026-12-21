# Graph Report - rustoke  (2026-12-21)

## Corpus Check
- 14 files · ~22,015 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 416 nodes · 1054 edges · 33 communities (10 shown, 23 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS · INFERRED: 5 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2d86f4a2`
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
- tunnel.rs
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

## God Nodes (most connected - your core abstractions)
1. `Shared` - 76 edges
2. `EngineHandle` - 20 edges
3. `EngineState` - 19 edges
4. `SearchResult` - 19 edges
5. `AudioHost` - 16 edges
6. `Config` - 16 edges
7. `install_cloudflared()` - 16 edges
8. `stage()` - 15 edges
9. `Song` - 15 edges
10. `install_demucs()` - 14 edges

## Surprising Connections (you probably didn't know these)
- `Shared` --references--> `EngineHandle`  [EXTRACTED]
  src/state.rs → src/audio.rs
- `RustokeApp` --references--> `AudioHost`  [EXTRACTED]
  src/gui.rs → src/audio.rs
- `run_pipeline()` --references--> `Config`  [EXTRACTED]
  src/state.rs → src/config.rs
- `Shared` --references--> `Config`  [EXTRACTED]
  src/state.rs → src/config.rs
- `AddMsg` --references--> `SearchResult`  [EXTRACTED]
  src/gui.rs → src/model.rs

## Import Cycles
- 2-file cycle: `src/installer.rs -> src/state.rs -> src/installer.rs`

## Communities (33 total, 23 thin omitted)

### Community 0 - "audio.rs"
Cohesion: 0.08
Nodes (35): AtomicBool, Device, Drop, JoinHandle, AudioHost, build_stream(), decode_wav_stereo(), EngineHandle (+27 more)

### Community 1 - "Shared"
Cohesion: 0.07
Nodes (57): F, FnOnce, Handle, HashMap, Instant, Notify, OnceLock, Semaphore (+49 more)

### Community 2 - "gui.rs"
Cohesion: 0.10
Nodes (44): App, Color32, Context, egui, FontFamily, FontId, Frame, HashSet (+36 more)

### Community 3 - "media.rs"
Cohesion: 0.11
Nodes (34): I, Output, Config, defaults_are_sane(), help_text(), parse_headless_no_tunnel(), parse_port_flag(), Default (+26 more)

### Community 4 - "lyrics.rs"
Cohesion: 0.12
Nodes (27): deserialize, best_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title(), fetch_lyrics() (+19 more)

### Community 5 - "server.rs"
Cohesion: 0.13
Nodes (33): ApiError, exit, Html, Json, mpsc, Query, main(), wait_for_signal() (+25 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.11
Nodes (18): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+10 more)

### Community 7 - "tunnel.rs"
Cohesion: 0.32
Nodes (7): command, Arc, Option, String, set_status(), tunnel_loop(), stdio

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "installer.rs"
Cohesion: 0.11
Nodes (48): R, app_data_dir(), clean_line(), cloudflared_asset(), cloudflared_asset_is_known(), demucs_venv_dir(), extract_tgz(), find_file_named() (+40 more)

## Knowledge Gaps
- **14 isolated node(s):** `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian`, `Windows (PowerShell)`, `ตัวเลือก CLI` (+9 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Shared` connect `Shared` to `audio.rs`, `gui.rs`, `media.rs`, `server.rs`, `tunnel.rs`, `installer.rs`?**
  _High betweenness centrality (0.329) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `audio.rs` to `Shared`?**
  _High betweenness centrality (0.107) - this node is a cross-community bridge._
- **Why does `Config` connect `media.rs` to `Shared`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **What connects `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian` to the rest of the system?**
  _14 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `audio.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08007013442431327 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.0707618187292984 - nodes in this community are weakly interconnected._
- **Should `gui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.103424178895877 - nodes in this community are weakly interconnected._