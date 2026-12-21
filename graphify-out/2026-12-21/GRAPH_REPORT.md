# Graph Report - rustoke  (2026-12-21)

## Corpus Check
- 13 files · ~17,698 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 329 nodes · 768 edges · 33 communities (10 shown, 23 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS · INFERRED: 2 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f903d750`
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
- Lyrics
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
1. `Shared` - 50 edges
2. `EngineHandle` - 20 edges
3. `EngineState` - 19 edges
4. `AudioHost` - 16 edges
5. `Config` - 16 edges
6. `stage()` - 15 edges
7. `StateDto` - 14 edges
8. `Lyrics` - 13 edges
9. `Song` - 13 edges
10. `SearchResult` - 13 edges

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
- None detected.

## Communities (33 total, 23 thin omitted)

### Community 0 - "audio.rs"
Cohesion: 0.08
Nodes (35): AtomicBool, Device, Drop, JoinHandle, AudioHost, build_stream(), decode_wav_stereo(), EngineHandle (+27 more)

### Community 1 - "Shared"
Cohesion: 0.09
Nodes (50): FnOnce, HashMap, Instant, Notify, Semaphore, serialize, SearchResult, Cmd (+42 more)

### Community 2 - "gui.rs"
Cohesion: 0.16
Nodes (32): App, Color32, Context, egui, FontFamily, FontId, Frame, EngineSnapshot (+24 more)

### Community 3 - "media.rs"
Cohesion: 0.09
Nodes (39): Duration, exit, I, mpsc, Output, Config, defaults_are_sane(), help_text() (+31 more)

### Community 4 - "lyrics.rs"
Cohesion: 0.20
Nodes (21): deserialize, best_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title(), fetch_lyrics() (+13 more)

### Community 5 - "server.rs"
Cohesion: 0.16
Nodes (27): ApiError, Html, Into, Json, Query, api_queue(), api_remove(), api_search() (+19 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.11
Nodes (18): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+10 more)

### Community 7 - "tunnel.rs"
Cohesion: 0.32
Nodes (7): command, Arc, Option, String, set_status(), tunnel_loop(), stdio

### Community 8 - "push-tag.sh"
Cohesion: 0.70
Nodes (4): fail(), semver_sort(), push-tag.sh script, ver_gt()

### Community 9 - "Lyrics"
Cohesion: 0.22
Nodes (8): LyricLine, Lyrics, Option, PathBuf, String, Vec, Song, SongStatus

## Knowledge Gaps
- **14 isolated node(s):** `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian`, `Windows (PowerShell)`, `ตัวเลือก CLI` (+9 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Shared` connect `Shared` to `audio.rs`, `gui.rs`, `media.rs`, `server.rs`, `tunnel.rs`, `Lyrics`?**
  _High betweenness centrality (0.241) - this node is a cross-community bridge._
- **Why does `EngineHandle` connect `audio.rs` to `Shared`?**
  _High betweenness centrality (0.137) - this node is a cross-community bridge._
- **Why does `Config` connect `media.rs` to `Shared`?**
  _High betweenness centrality (0.076) - this node is a cross-community bridge._
- **What connects `rustoke`, `ฟีเจอร์`, `Ubuntu / Debian` to the rest of the system?**
  _14 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `audio.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08007013442431327 - nodes in this community are weakly interconnected._
- **Should `Shared` be split into smaller, more focused modules?**
  _Cohesion score 0.08531468531468532 - nodes in this community are weakly interconnected._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09158186864014801 - nodes in this community are weakly interconnected._