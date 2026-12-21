# Graph Report - rustoke  (2026-12-21)

## Corpus Check
- 14 files · ~20,975 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 397 nodes · 985 edges · 33 communities (10 shown, 23 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS · INFERRED: 3 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f00c1232`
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
1. `Shared` - 74 edges
2. `EngineHandle` - 20 edges
3. `EngineState` - 19 edges
4. `AudioHost` - 16 edges
5. `Config` - 16 edges
6. `install_cloudflared()` - 16 edges
7. `stage()` - 15 edges
8. `install_demucs()` - 14 edges
9. `StateDto` - 14 edges
10. `run_streaming()` - 13 edges

## Surprising Connections (you probably didn't know these)
- `Shared` --references--> `EngineHandle`  [EXTRACTED]
  src/state.rs → src/audio.rs
- `RustokeApp` --references--> `AudioHost`  [EXTRACTED]
  src/gui.rs → src/audio.rs
- `run_pipeline()` --references--> `Config`  [EXTRACTED]
  src/state.rs → src/config.rs
- `Shared` --references--> `Config`  [EXTRACTED]
  src/state.rs → src/config.rs
- `RustokeApp` --references--> `Shared`  [EXTRACTED]
  src/gui.rs → src/state.rs

## Import Cycles
- 2-file cycle: `src/installer.rs -> src/state.rs -> src/installer.rs`

## Communities (33 total, 23 thin omitted)

### Community 0 - "audio.rs"
Cohesion: 0.08
Nodes (35): AtomicBool, Device, Drop, JoinHandle, AudioHost, build_stream(), decode_wav_stereo(), EngineHandle (+27 more)

### Community 1 - "Shared"
Cohesion: 0.06
Nodes (62): F, FnOnce, Handle, HashMap, Instant, Notify, OnceLock, Semaphore (+54 more)

### Community 2 - "gui.rs"
Cohesion: 0.16
Nodes (32): App, Color32, Context, egui, FontFamily, FontId, Frame, EngineSnapshot (+24 more)

### Community 3 - "media.rs"
Cohesion: 0.11
Nodes (35): I, Output, Config, defaults_are_sane(), help_text(), parse_headless_no_tunnel(), parse_port_flag(), Default (+27 more)

### Community 4 - "lyrics.rs"
Cohesion: 0.20
Nodes (21): deserialize, best_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title(), fetch_lyrics() (+13 more)

### Community 5 - "server.rs"
Cohesion: 0.13
Nodes (33): ApiError, exit, Html, Into, Json, mpsc, Query, main() (+25 more)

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
Cohesion: 0.10
Nodes (49): R, serialize, app_data_dir(), clean_line(), cloudflared_asset(), cloudflared_asset_is_known(), demucs_venv_dir(), extract_tgz() (+41 more)

## Knowledge Gaps
- **14 isolated node(s):** `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian`, `Windows (PowerShell)`, `ตัวเลือก CLI` (+9 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Shared` connect `Shared` to `audio.rs`, `gui.rs`, `media.rs`, `server.rs`, `tunnel.rs`, `installer.rs`?**
  _High betweenness centrality (0.332) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `audio.rs` to `Shared`?**
  _High betweenness centrality (0.114) - this node is a cross-community bridge._
- **Why does `Config` connect `media.rs` to `Shared`?**
  _High betweenness centrality (0.071) - this node is a cross-community bridge._
- **What connects `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian` to the rest of the system?**
  _14 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `audio.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08007013442431327 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.05982905982905983 - nodes in this community are weakly interconnected._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10685249709639953 - nodes in this community are weakly interconnected._