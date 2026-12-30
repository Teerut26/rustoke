//! Turns the model into exactly what React draws (mirrored in `web/src/types.ts`).

use serde::Serialize;

use crate::api::{NowPlaying, QueueItem, Radio, RadioStyle, SearchResult, Server, State};
use crate::model::{Model, RECOMMEND_SHOWN, Tone};
use crate::text::*;

#[derive(Serialize)]
pub struct View {
    user_name: String,
    offline: bool,
    dep_warning: Option<String>,
    install: Option<InstallView>,
    search: SearchView,
    now: Option<NowView>,
    cheers: bool,
    radio: Option<RadioView>,
    /// Another radio can be asked for now.
    can_start_radio: bool,
    queue: Vec<QueueView>,
    failed: Vec<FailedView>,
    history: Vec<HistoryView>,
    name_dialog: Option<NameDialog>,
    toast: Option<Toast>,
}

#[derive(Serialize)]
struct InstallView {
    installing: bool,
    message: String,
    progress: u8,
    error: String,
    busy: bool,
}

#[derive(Serialize)]
struct SearchView {
    query: String,
    submit_label: &'static str,
    busy: bool,
    is_url: bool,
    mode: String,
    mode_hint: String,
    /// The host has a MIDI library to offer.
    has_midi: bool,
    key: String,
    quota_left: Option<usize>,
    quota_limit: Option<usize>,
    status: Option<String>,
    status_tone: &'static str,
    /// Ask whether a pasted link means one song or its playlist.
    link_choice: bool,
    playlist: Option<PlaylistView>,
    results: Vec<ResultView>,
    kind: String,
    collections: Vec<CollectionView>,
    /// `None` at the end of the results, else "idle", "loading" or "failed".
    more: Option<&'static str>,
    spelling: Option<SpellingView>,
    /// Popular searches to pick from while typing.
    suggestions: Vec<String>,
    /// Only while nothing is searched.
    recommend: Option<RecommendView>,
    /// The results can be closed to see the recommended songs again.
    can_go_home: bool,
}

#[derive(Serialize)]
struct RecommendView {
    sections: Vec<RecommendSection>,
    /// There are more songs than the ones shown.
    can_shuffle: bool,
}

#[derive(Serialize)]
struct RecommendSection {
    title: &'static str,
    songs: Vec<ResultView>,
}

#[derive(Serialize)]
struct CollectionView {
    title: String,
    subtitle: String,
}

#[derive(Serialize)]
struct SpellingView {
    query: String,
    applied: bool,
}

#[derive(Serialize)]
struct PlaylistView {
    title: String,
    count: usize,
    truncated: bool,
    /// Opened from search results that can be gone back to.
    can_go_back: bool,
    /// Songs "add all" would still try.
    remaining: usize,
}

#[derive(Serialize)]
struct ResultView {
    video_id: String,
    cover: Option<String>,
    title: String,
    meta: Vec<String>,
    /// "add", "added" (can be added again), "full" or "adding".
    button: &'static str,
}

#[derive(Serialize)]
struct NowView {
    id: String,
    cover: Option<String>,
    title: String,
    meta: Vec<String>,
    is_mine: bool,
    mode: String,
    duration: String,
    paused: bool,
    /// Loaded, so that it can be paused.
    ready: bool,
    /// How it sounds. Only for the owner of the playing song.
    remote: Option<RemoteView>,
}

#[derive(Serialize)]
struct RemoteView {
    key: String,
    speed: String,
    vocal: Option<String>,
    vocal_label: &'static str,
    lyrics: Option<String>,
}

#[derive(Serialize)]
struct RadioView {
    cover: Option<String>,
    title: String,
    meta: Vec<String>,
    hint: &'static str,
    /// It can be stopped and changed from this phone.
    is_mine: bool,
    styles: Vec<RadioStyle>,
}

#[derive(Serialize)]
struct QueueView {
    id: String,
    cover: Option<String>,
    title: String,
    meta: Vec<String>,
    status: String,
    status_tone: &'static str,
    working: bool,
    progress: Option<u8>,
    is_mine: bool,
    movable: bool,
    can_up: bool,
    can_down: bool,
    removing: bool,
}

#[derive(Serialize)]
struct FailedView {
    id: String,
    title: String,
    error: String,
    removing: bool,
}

#[derive(Serialize)]
struct HistoryView {
    cover: Option<String>,
    title: String,
    meta: Vec<String>,
}

#[derive(Serialize)]
struct NameDialog {
    title: &'static str,
    initial: String,
    error: String,
    can_cancel: bool,
}

#[derive(Serialize)]
struct Toast {
    id: u32,
    message: String,
    error: bool,
}

pub fn view(m: &Model) -> View {
    let empty = State::default();
    let data = m.data.as_ref().unwrap_or(&empty);
    View {
        user_name: m.name.clone(),
        offline: m.offline,
        dep_warning: dep_warning(&data.server),
        install: install(&data.server, m.install_busy),
        search: search(m),
        now: data.now_playing.as_ref().map(now),
        cheers: data.now_playing.is_some() && data.reactions_enabled,
        radio: data.radio.as_ref().map(radio),
        can_start_radio: !m.starting_radio,
        queue: data.queue.iter().map(|item| queue_item(m, item)).collect(),
        failed: data
            .my_failed
            .iter()
            .map(|f| FailedView {
                id: f.id.clone(),
                title: f.title.clone(),
                error: if f.error.is_empty() {
                    "เพิ่มเพลงไม่สำเร็จ".to_string()
                } else {
                    f.error.clone()
                },
                removing: m.removing.contains(&f.id),
            })
            .collect(),
        history: data
            .history
            .iter()
            .map(|song| HistoryView {
                cover: cover_url(&song.video_id),
                title: song.title.clone(),
                meta: parts([
                    artist_text(&song.artist, &song.mode),
                    song.owner_name.clone(),
                    mode_text(&song.mode),
                    key_text(song.key),
                ]),
            })
            .collect(),
        name_dialog: m.name_dialog.as_ref().map(|error| {
            let named = !m.name.is_empty();
            NameDialog {
                title: if named {
                    "เปลี่ยนชื่อเล่น"
                } else {
                    "คุณชื่ออะไร?"
                },
                initial: m.name.clone(),
                error: error.clone(),
                can_cancel: named,
            }
        }),
        toast: m.toast.as_ref().map(|(message, error, id)| Toast {
            id: *id,
            message: message.clone(),
            error: *error,
        }),
    }
}

fn dep_warning(server: &Server) -> Option<String> {
    let deps = &server.deps;
    if !deps.checked {
        return None;
    }
    let mut messages = Vec::new();
    if deps.separation == Some(false) {
        messages.push("เครื่องหลักยังไม่มีตัวตัดเสียงร้อง — เพลงจะมีเสียงร้องต้นฉบับจนกว่าจะติดตั้งเสร็จ");
    }
    if deps.cloudflared == Some(false) && !server.tunnel_status.contains("ปิด") {
        messages.push("เครื่องหลักยังไม่พร้อม: ไม่พบ cloudflared — เปิด Cloudflare Quick Tunnel ไม่ได้");
    }
    (!messages.is_empty()).then(|| messages.join(" · "))
}

fn install(server: &Server, busy: bool) -> Option<InstallView> {
    let install = &server.install;
    let installing = install.status == "installing";
    if !installing && install.status != "failed" {
        return None;
    }
    let fallback = if installing {
        "กำลังติดตั้งอัตโนมัติ..."
    } else {
        "ติดตั้งอัตโนมัติไม่สำเร็จ"
    };
    Some(InstallView {
        installing,
        message: install
            .message
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| fallback.to_string()),
        progress: install.progress.unwrap_or(0.0).clamp(0.0, 100.0).round() as u8,
        error: install.error.clone().unwrap_or_default(),
        busy,
    })
}

fn search(m: &Model) -> SearchView {
    let in_results = m.playlist.is_none();
    let is_url = !m.is_midi() && looks_like_url(&m.query);
    let left = m.pending_left();
    SearchView {
        query: m.query.clone(),
        submit_label: if m.adding {
            "กำลังเพิ่ม..."
        } else if m.searching {
            "กำลังค้นหา..."
        } else if is_url && link_kind(&m.query) == LinkKind::Playlist {
            "ดูเพลงใน playlist"
        } else if is_url {
            "เพิ่มจากลิงก์"
        } else {
            "ค้นหา"
        },
        busy: m.adding || m.searching,
        is_url,
        mode: m.mode.clone(),
        mode_hint: mode_hint(&m.mode, m.midi_songs()),
        has_midi: m.midi_songs() > 0,
        key: signed(m.key),
        quota_left: left,
        quota_limit: m.data.as_ref().map(|d| d.me.limit),
        status: m.search_status.as_ref().map(|(s, _)| s.clone()),
        status_tone: match m.search_status.as_ref().map(|(_, t)| *t) {
            Some(Tone::Ok) => "ok",
            Some(Tone::Error) => "error",
            _ => "info",
        },
        link_choice: m.link_choice.is_some(),
        kind: m.kind.clone(),
        collections: m
            .collections
            .iter()
            .filter(|_| in_results)
            .map(|c| CollectionView {
                title: c.title.clone(),
                subtitle: c.subtitle.clone(),
            })
            .collect(),
        more: m.more.as_ref().filter(|_| in_results).map(|_| {
            if m.more_failed {
                "failed"
            } else if m.loading_more {
                "loading"
            } else {
                "idle"
            }
        }),
        spelling: m
            .spelling
            .as_ref()
            .filter(|_| in_results)
            .map(|s| SpellingView {
                query: s.query.clone(),
                applied: s.applied,
            }),
        // A search cannot be started while busy, so none is offered.
        suggestions: if m.adding || m.searching {
            Vec::new()
        } else {
            m.suggestions.clone()
        },
        playlist: m.playlist.as_ref().map(|list| PlaylistView {
            title: list.title.clone(),
            count: m.results.len(),
            truncated: list.truncated,
            can_go_back: !m.collections.is_empty(),
            remaining: if left == Some(0) {
                0
            } else {
                m.results
                    .iter()
                    .filter(|r| !m.added.contains(&r.video_id))
                    .count()
            },
        }),
        results: m.results.iter().map(|r| result(m, r, &m.mode)).collect(),
        recommend: m.shows_recommend().then(|| recommend(m)),
        can_go_home: m.lists_results() && !m.is_midi() && m.has_recommend(),
    }
}

fn result(m: &Model, r: &SearchResult, mode: &str) -> ResultView {
    ResultView {
        video_id: r.video_id.clone(),
        cover: cover_url(&r.video_id),
        title: r.title.clone(),
        meta: parts([
            artist_text(&r.artist, mode),
            r.duration_secs
                .filter(|d| *d > 0.0)
                .map(fmt_time)
                .unwrap_or_default(),
        ]),
        button: if m.pending_left() == Some(0) {
            "full"
        } else if m.adding {
            "adding"
        } else if m.added.contains(&r.video_id) {
            "added"
        } else {
            "add"
        },
    }
}

fn recommend(m: &Model) -> RecommendView {
    let lists = [
        ("คล้ายเพลงที่เคยร้อง", &m.recommend.similar),
        ("เพลงฮิตตอนนี้", &m.recommend.hits),
    ];
    RecommendView {
        can_shuffle: lists.iter().any(|(_, list)| list.len() > RECOMMEND_SHOWN),
        sections: lists
            .into_iter()
            .filter(|(_, list)| !list.is_empty())
            .map(|(title, list)| RecommendSection {
                title,
                songs: m
                    .recommend_shown(list)
                    .into_iter()
                    .map(|song| result(m, song, "karaoke"))
                    .collect(),
            })
            .collect(),
    }
}

fn now(np: &NowPlaying) -> NowView {
    let midi = np.mode == MIDI;
    NowView {
        id: np.id.clone(),
        cover: cover_url(&np.video_id),
        title: np.title.clone(),
        meta: parts([
            artist_text(&np.artist, &np.mode),
            owner_text(&np.owner_name),
        ]),
        is_mine: np.is_mine,
        mode: mode_text(&np.mode),
        duration: if np.duration_secs > 0.0 {
            fmt_time(np.duration_secs)
        } else {
            String::new()
        },
        paused: np.paused,
        ready: np.ready,
        remote: np.is_mine.then(|| RemoteView {
            key: signed(np.key),
            speed: format!("{:.2}x", np.speed),
            vocal: np.cuts_vocals.then(|| {
                match np.vocal_pending && np.vocal_percent == 0 && !midi {
                    true => "กำลังตัด…".to_string(),
                    false => format!("{}%", np.vocal_percent),
                }
            }),
            // A MIDI file has no singer; the control is for its guide melody.
            vocal_label: if midi {
                "ทำนองนำ"
            } else {
                "เสียงร้องนำ"
            },
            lyrics: np
                .synced_lyrics
                .then(|| format!("{} วิ", signed(np.lyrics_offset_ms as f64 / 1000.0))),
        }),
    }
}

fn radio(radio: &Radio) -> RadioView {
    RadioView {
        cover: cover_url(&radio.video_id),
        title: radio.title.clone(),
        meta: parts([
            radio.artist.clone(),
            format!("เลือกโดย {}", radio.owner_name),
        ]),
        hint: if radio.failed {
            "หาเพลงมาเติมไม่สำเร็จ จะลองใหม่เอง"
        } else {
            "เติมเพลงแนวเดียวกันให้เรื่อย ๆ · เพลงที่คนเลือกได้เล่นก่อนเสมอ"
        },
        is_mine: radio.is_mine,
        styles: radio.styles.clone(),
    }
}

fn queue_item(m: &Model, item: &QueueItem) -> QueueView {
    let midi = item.mode == MIDI;
    let (label, tone) = match item.status.as_str() {
        "ready" => ("พร้อมเล่น", "ready"),
        "downloading" if midi => ("กำลังเตรียมเสียง", "working"),
        "downloading" => ("กำลังโหลด", "working"),
        "queued" | "" => ("รอคิว", "queued"),
        other => (other, "queued"),
    };
    let working = tone == "working";
    let mut status = label.to_string();
    let progress = item.progress_pct.filter(|_| item.status == "downloading");
    if let Some(pct) = progress {
        status.push_str(&format!(" {pct}%"));
    }
    if let Some(pct) = item
        .progress_pct
        .filter(|_| item.status == "ready" && !midi)
    {
        status.push_str(&format!(" · ตัดเสียงร้อง {pct}%"));
    }
    if let Some(secs) = item.elapsed_secs.filter(|_| working) {
        status.push_str(&format!(" · {}", fmt_time(secs as f64)));
    }
    QueueView {
        id: item.id.clone(),
        cover: cover_url(&item.video_id),
        title: item.title.clone(),
        meta: parts([
            artist_text(&item.artist, &item.mode),
            owner_text(&item.owner_name),
            mode_text(&item.mode),
            item.duration_secs
                .filter(|d| *d > 0.0)
                .map(fmt_time)
                .unwrap_or_default(),
            key_text(item.key),
            if item.play_next {
                "เล่นถัดไป"
            } else {
                ""
            }
            .to_string(),
        ]),
        status,
        status_tone: tone,
        working,
        progress,
        is_mine: item.is_mine,
        movable: item.can_up || item.can_down,
        can_up: item.can_up,
        can_down: item.can_down,
        removing: m.removing.contains(&item.id),
    }
}
