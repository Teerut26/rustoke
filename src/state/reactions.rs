//! Cheers sent from phones, shown floating on the karaoke screens.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use super::Shared;
use super::queue::clean_name;
use crate::config;

/// How long a cheer stays on screen.
pub const REACTION_LIFE: Duration = Duration::from_secs(4);
/// One cheer per phone in this time.
const COOLDOWN: Duration = Duration::from_millis(900);
const MAX_ON_SCREEN: usize = 24;

/// Accepted kinds; the web page shows the same ones.
pub const KINDS: [&str; 5] = ["clap", "heart", "fire", "laugh", "party"];

#[derive(Clone, Debug)]
pub struct Reaction {
    pub seq: u64,
    pub kind: usize,
    pub name: String,
    pub born: Instant,
}

#[derive(Default)]
pub struct Reactions {
    live: VecDeque<Reaction>,
    last_sent: HashMap<String, Instant>,
    seq: u64,
    off: bool,
}

impl Reactions {
    pub fn new(enabled: bool) -> Self {
        Self {
            off: !enabled,
            ..Self::default()
        }
    }

    fn push(
        &mut self,
        client_id: &str,
        name: &str,
        kind: &str,
        now: Instant,
    ) -> Result<(), String> {
        if self.off {
            return Err("เจ้าภาพปิดการส่งอีโมจิอยู่".to_string());
        }
        let kind = KINDS
            .iter()
            .position(|k| *k == kind)
            .ok_or_else(|| "ไม่รู้จักอีโมจินี้".to_string())?;
        self.last_sent.retain(|_, at| now - *at < COOLDOWN);
        if self.last_sent.contains_key(client_id) {
            return Err("ส่งถี่เกินไป รอสักครู่".to_string());
        }
        self.last_sent.insert(client_id.to_string(), now);
        self.seq += 1;
        self.live.push_back(Reaction {
            seq: self.seq,
            kind,
            name: name.to_string(),
            born: now,
        });
        if self.live.len() > MAX_ON_SCREEN {
            self.live.pop_front();
        }
        Ok(())
    }

    fn alive(&mut self, now: Instant) -> Vec<Reaction> {
        self.live.retain(|r| now - r.born < REACTION_LIFE);
        self.live.iter().cloned().collect()
    }
}

impl Shared {
    pub fn react(&self, client_id: &str, raw_name: &str, kind: &str) -> Result<(), String> {
        let name = clean_name(raw_name);
        if client_id.is_empty() || name.is_empty() {
            return Err("กรุณาตั้งชื่อเล่นก่อนส่งอีโมจิ".to_string());
        }
        if self.inner.lock().unwrap().current.is_none() {
            return Err("ส่งเชียร์ได้ตอนมีเพลงกำลังเล่น".to_string());
        }
        self.reactions
            .lock()
            .unwrap()
            .push(client_id, &name, kind, Instant::now())
    }

    pub fn live_reactions(&self) -> Vec<Reaction> {
        self.reactions.lock().unwrap().alive(Instant::now())
    }

    pub fn reactions_enabled(&self) -> bool {
        !self.reactions.lock().unwrap().off
    }

    pub fn set_reactions_enabled(&self, on: bool) {
        {
            let mut reactions = self.reactions.lock().unwrap();
            reactions.off = !on;
            if !on {
                reactions.live.clear();
            }
        }
        if let Err(e) = config::save_reactions_off(!on) {
            eprintln!("[config] {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cheers_are_rate_limited_and_expire() {
        let mut r = Reactions::default();
        let start = Instant::now();
        r.push("a", "A", "clap", start).unwrap();
        assert!(r.push("a", "A", "heart", start).is_err());
        r.push("b", "B", "heart", start).unwrap();
        r.push("a", "A", "fire", start + COOLDOWN).unwrap();
        assert!(r.push("c", "C", "nope", start).is_err());
        assert_eq!(r.alive(start + COOLDOWN).len(), 3);
        assert_eq!(r.alive(start + REACTION_LIFE).len(), 1);
        r.off = true;
        assert!(r.push("d", "D", "clap", start).is_err());
    }
}
