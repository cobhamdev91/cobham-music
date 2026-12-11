//! The play queue: pure data and rules, no I/O, so it is easy to test.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::api::Item;

/// How playback behaves at the end of a song or queue.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

impl RepeatMode {
    /// Cycles `Off -> All -> One -> Off`.
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

/// Ordered list of queued tracks with current cursor, repeat and shuffle state.
pub struct Queue {
    items: Vec<Item>,
    current: Option<usize>,
    history: Vec<usize>,
    shuffle: bool,
    repeat: RepeatMode,
    rng: u64,
}

impl Default for Queue {
    fn default() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0x9e37_79b9_7f4a_7c15, |d| d.as_nanos() as u64);
        Self::with_seed(seed)
    }
}

impl Queue {
    /// Creates a queue with an explicit PRNG seed for deterministic tests.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            items: Vec::new(),
            current: None,
            history: Vec::new(),
            shuffle: false,
            repeat: RepeatMode::Off,
            rng: seed.max(1),
        }
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    pub fn current(&self) -> Option<&Item> {
        self.current.and_then(|i| self.items.get(i))
    }

    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    pub fn set_shuffle(&mut self, on: bool) {
        self.shuffle = on;
    }

    pub fn repeat(&self) -> RepeatMode {
        self.repeat
    }

    pub fn set_repeat(&mut self, mode: RepeatMode) {
        self.repeat = mode;
    }

    /// Up to `limit` tracks coming after the current one, for preview cards.
    pub fn upcoming(&self, limit: usize) -> &[Item] {
        let Some(cur) = self.current else {
            return &[];
        };
        let from = (cur + 1).min(self.items.len());
        let to = (from + limit).min(self.items.len());
        &self.items[from..to]
    }

    /// Replaces the queue with the playable `items` and selects the one that
    /// was at `start` in the original list.
    pub fn replace(&mut self, items: &[Item], start: usize) -> Option<&Item> {
        let skipped = items[..start.min(items.len())]
            .iter()
            .filter(|i| !i.playable())
            .count();
        self.items = items.iter().filter(|i| i.playable()).cloned().collect();
        self.history.clear();
        self.current = if self.items.is_empty() {
            None
        } else {
            Some(start.saturating_sub(skipped).min(self.items.len() - 1))
        };
        self.current()
    }

    /// Appends; returns true if the queue was idle and should start playing.
    pub fn push(&mut self, item: Item) -> bool {
        if !item.playable() {
            return false;
        }
        self.items.push(item);
        if self.current.is_none() {
            self.current = Some(self.items.len() - 1);
            return true;
        }
        false
    }

    /// Inserts right after the current item.
    pub fn insert_next(&mut self, item: Item) -> bool {
        match self.current {
            Some(i) if item.playable() => {
                self.items.insert(i + 1, item);
                false
            }
            _ => self.push(item),
        }
    }

    /// Removes an item; returns true if it was the current one (so the caller
    /// must load whatever is current now, or stop).
    pub fn remove(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        self.items.remove(index);
        self.history.retain_mut(|h| match (*h).cmp(&index) {
            std::cmp::Ordering::Equal => false,
            std::cmp::Ordering::Greater => {
                *h -= 1;
                true
            }
            std::cmp::Ordering::Less => true,
        });
        match self.current {
            Some(c) if index < c => {
                self.current = Some(c - 1);
                false
            }
            Some(c) if index == c => {
                if c >= self.items.len() {
                    self.current = None;
                }
                true
            }
            _ => false,
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.history.clear();
        self.current = None;
    }

    pub fn jump(&mut self, index: usize) -> Option<&Item> {
        if index < self.items.len() {
            if let Some(prev) = self.current
                && prev != index
            {
                self.history.push(prev);
            }
            self.current = Some(index);
        }
        self.current()
    }

    /// Advances to the next track.
    ///
    /// When `automatic` is true and `repeat == RepeatMode::One`, stays on the
    /// current track. Manual skips (`automatic == false`) advance past it.
    pub fn advance(&mut self, automatic: bool) -> Option<&Item> {
        if self.items.is_empty() {
            return None;
        }
        if automatic && self.repeat == RepeatMode::One {
            return self.current();
        }
        let next = if self.shuffle && self.items.len() > 1 {
            Some(self.pick_shuffled())
        } else {
            match self.current {
                Some(c) if c + 1 < self.items.len() => Some(c + 1),
                None => Some(0),
                Some(_) if self.repeat == RepeatMode::All => Some(0),
                Some(_) => None,
            }
        }?;
        if let Some(prev) = self.current {
            self.history.push(prev);
        }
        self.current = Some(next);
        self.current()
    }

    pub fn back(&mut self) -> Option<&Item> {
        if let Some(prev) = self.history.pop()
            && prev < self.items.len()
        {
            self.current = Some(prev);
            return self.current();
        }
        match self.current {
            Some(c) if c > 0 => {
                self.current = Some(c - 1);
                self.current()
            }
            _ => None,
        }
    }

    /// Index of the track that would follow `current` sequentially (for prefetch).
    pub fn peek_next_index(&self) -> Option<usize> {
        if self.items.is_empty() || self.shuffle {
            return None;
        }
        match self.current {
            Some(c) if c + 1 < self.items.len() => Some(c + 1),
            Some(_) if self.repeat == RepeatMode::All => Some(0),
            _ => None,
        }
    }

    /// Appends items not already queued; returns how many were added.
    pub fn extend_unique(&mut self, items: Vec<Item>) -> usize {
        let before = self.items.len();
        for it in items {
            if it.playable() && !self.items.iter().any(|q| q.video_id == it.video_id) {
                self.items.push(it);
            }
        }
        self.items.len() - before
    }

    fn pick_shuffled(&mut self) -> usize {
        // xorshift64: fast, deterministic when seeded.
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        let cur = self.current.unwrap_or(0);
        let choice = (x as usize) % (self.items.len() - 1);
        if choice >= cur { choice + 1 } else { choice }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Kind;

    fn song(id: &str) -> Item {
        Item {
            video_id: id.into(),
            title: id.into(),
            ..Item::default()
        }
    }

    fn album() -> Item {
        Item {
            kind: Kind::Album,
            browse_id: "MPRE".into(),
            title: "album".into(),
            ..Item::default()
        }
    }

    #[test]
    fn replace_skips_unplayable_and_maps_start() {
        let mut q = Queue::with_seed(1);
        let cur = q
            .replace(&[album(), song("a"), album(), song("b")], 3)
            .cloned();
        assert_eq!(q.len(), 2);
        assert_eq!(cur.unwrap().video_id, "b");
    }

    #[test]
    fn push_starts_when_idle() {
        let mut q = Queue::with_seed(1);
        assert!(q.push(song("a")));
        assert!(!q.push(song("b")));
        assert_eq!(q.current().unwrap().video_id, "a");
    }

    #[test]
    fn insert_next_goes_after_current() {
        let mut q = Queue::with_seed(1);
        q.replace(&[song("a"), song("c")], 0);
        q.insert_next(song("b"));
        let ids: Vec<_> = q.items().iter().map(|i| i.video_id.as_str()).collect();
        assert_eq!(ids, ["a", "b", "c"]);
    }

    #[test]
    fn remove_adjusts_current_and_history() {
        let mut q = Queue::with_seed(1);
        q.replace(&[song("a"), song("b"), song("c")], 0);
        q.jump(2);
        assert!(!q.remove(0));
        assert_eq!(q.current().unwrap().video_id, "c");
        assert!(q.remove(1)); // removing the current, last item
        assert_eq!(q.current_index(), None);
    }

    #[test]
    fn advance_and_back_with_repeat_modes() {
        let mut q = Queue::with_seed(1);
        q.replace(&[song("a"), song("b")], 0);

        q.set_repeat(RepeatMode::One);
        assert_eq!(q.advance(true).unwrap().video_id, "a");
        assert_eq!(q.advance(false).unwrap().video_id, "b");

        q.set_repeat(RepeatMode::All);
        assert_eq!(q.advance(true).unwrap().video_id, "a");

        q.set_repeat(RepeatMode::Off);
        q.jump(1);
        assert!(q.advance(true).is_none());
        assert_eq!(q.back().unwrap().video_id, "a");
    }

    #[test]
    fn shuffle_never_picks_same_track_and_back_restores() {
        let mut q = Queue::with_seed(42);
        q.replace(&[song("a"), song("b"), song("c"), song("d")], 0);
        q.set_shuffle(true);
        let first_id = q.items()[q.current_index().unwrap()].video_id.clone();
        let second = q.advance(false).unwrap().video_id.clone();
        assert_ne!(second, "a");
        assert_eq!(q.back().unwrap().video_id, first_id);
    }

    #[test]
    fn extend_unique_dedupes() {
        let mut q = Queue::with_seed(1);
        q.replace(&[song("a")], 0);
        assert_eq!(q.extend_unique(vec![song("a"), song("b"), song("b")]), 1);
    }
}
