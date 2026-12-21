# Graph Report - rustoke  (2026-12-21)

## Corpus Check
- 12 files · ~16,638 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 3 file(s) not represented in the graph (top: .ttf 2, (none) 1)

## Summary
- 315 nodes · 691 edges · 12 communities (10 shown, 2 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 14 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- audio.rs
- state.rs
- gui.rs
- media.rs
- lyrics.rs
- server.rs
- Rustoke 🎤
- tunnel.rs
- config.rs
- SongStatus
- RustokeApp
- rustoke

## God Nodes (most connected - your core abstractions)
1. `Shared` - 50 edges
2. `EngineHandle` - 19 edges
3. `SongStatus` - 17 edges
4. `EngineState` - 15 edges
5. `Config` - 14 edges
6. `AudioHost` - 13 edges
7. `stage()` - 13 edges
8. `run_pipeline()` - 13 edges
9. `StateDto` - 13 edges
10. `Lyrics` - 12 edges

## Surprising Connections (you probably didn't know these)
- `api_state()` --references--> `StateDto`  [INFERRED]
  src/server.rs → src/state.rs
- `Shared` --references--> `EngineHandle`  [EXTRACTED]
  src/state.rs → src/audio.rs
- `RustokeApp` --references--> `AudioHost`  [EXTRACTED]
  src/gui.rs → src/audio.rs
- `main()` --calls--> `init_audio()`  [EXTRACTED]
  src/main.rs → src/audio.rs
- `run_pipeline()` --references--> `Config`  [EXTRACTED]
  src/state.rs → src/config.rs

## Import Cycles
- None detected.

## Communities (12 total, 2 thin omitted)

### Community 0 - "audio.rs"
Cohesion: 0.05
Nodes (25): AudioHost, build_stream(), cloudflare_url_parsing(), decode_wav_stereo(), EngineHandle, EngineState, extract_cloudflare_url(), init_audio() (+17 more)

### Community 1 - "state.rs"
Cohesion: 0.09
Nodes (32): wav_duration_secs(), Song, CANCELLED_MSG, Cmd, Skip, DepsDto, detect_local_ip(), director_loop() (+24 more)

### Community 2 - "gui.rs"
Cohesion: 0.10
Nodes (34): EngineSnapshot, alpha(), badge(), BG, bold(), bold_family(), BORDER, CARD (+26 more)

### Community 3 - "media.rs"
Cohesion: 0.13
Nodes (22): Config, ansi_is_stripped(), check_dependencies(), CmdError, Cancelled, Failed, NotFound, Spawn (+14 more)

### Community 4 - "lyrics.rs"
Cohesion: 0.15
Nodes (20): best_from_items(), choose_best_prefers_synced_and_duration(), clean_artist(), clean_lyric_text(), clean_titles(), clean_youtube_title(), fetch_lyrics(), live_fetch_yellow_has_synced_lyrics() (+12 more)

### Community 5 - "server.rs"
Cohesion: 0.17
Nodes (15): api_queue(), api_remove(), api_search(), api_state(), ApiError, bad_request(), ErrResp, index() (+7 more)

### Community 6 - "Rustoke 🎤"
Cohesion: 0.11
Nodes (18): HTTP API (ใช้โดยเว็บรีโมต), Rustoke 🎤, Ubuntu / Debian, Windows (PowerShell), การทำงานโดยสรุป, การทดสอบ, คิวและความเป็นธรรม, ช่องโหว่/ข้อควรระวัง (+10 more)

### Community 7 - "tunnel.rs"
Cohesion: 0.15
Nodes (6): main(), wait_for_signal(), router(), dependency_check_task(), set_status(), tunnel_loop()

### Community 8 - "config.rs"
Cohesion: 0.21
Nodes (8): DEFAULT_PORT, DEFAULT_QUEUE_LIMIT, DEFAULT_SEARCH_LIMIT, defaults_are_sane(), help_text(), MAX_SONG_DURATION_SECS, parse_headless_no_tunnel(), parse_port_flag()

### Community 9 - "SongStatus"
Cohesion: 0.18
Nodes (7): SongStatus, Downloading, Failed, FetchingLyrics, Queued, Ready, Separating

## Knowledge Gaps
- **12 isolated node(s):** `rustoke`, `Cancelled`, `Timeout`, `NotFound`, `Spawn` (+7 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 86 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Shared` connect `state.rs` to `audio.rs`, `gui.rs`, `media.rs`, `server.rs`, `tunnel.rs`, `RustokeApp`?**
  _High betweenness centrality (0.221) - this node is a cross-community bridge._
- **What connects `rustoke`, `Cancelled`, `Timeout` to the rest of the system?**
  _12 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `audio.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05472636815920398 - nodes in this community are weakly interconnected._
- **Why does `EngineHandle` connect `audio.rs` to `state.rs`?**
  _High betweenness centrality (0.114) - this node is a cross-community bridge._
- **Should `state.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08563134978229318 - nodes in this community are weakly interconnected._
- **Why does `SongStatus` connect `SongStatus` to `state.rs`, `gui.rs`, `lyrics.rs`?**
  _High betweenness centrality (0.064) - this node is a cross-community bridge._
- **Should `gui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09608843537414966 - nodes in this community are weakly interconnected._