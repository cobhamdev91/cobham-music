//! The play queue: pure data and rules, no I/O, so it is easy to test.
//!
//! Uses a deterministic Fisher-Yates shuffle deck when shuffle is enabled so
//! every track plays once per cycle, `peek_next_index` stays predictable for
//! next-track prefetching, and `insert_next` plays immediately next.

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

/// Ordered list of queued tracks with current cursor, repeat and shuffle deck state.
pub struct Queue {
    items: Vec<Item>,
    current: Option<usize>,
    history: Vec<usize>,
    shuffle: bool,
    /// Pre-shuffled Fisher-Yates playback order of indices into `items`.
    order: Vec<usize>,
    /// Cursor inside `order` pointing to `current` when `shuffle == true`.
    order_pos: usize,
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
            order: Vec::new(),
            order_pos: 0,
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
        if self.shuffle == on {
            return;
        }
        self.shuffle = on;
        if on {
            self.rebuild_shuffle_deck(self.current);
        } else {
            self.order.clear();
            self.order_pos = 0;
        }
    }

    pub fn repeat(&self) -> RepeatMode {
        self.repeat
    }

    pub fn set_repeat(&mut self, mode: RepeatMode) {
        self.repeat = mode;
    }

    /// Up to `limit` tracks coming after the current one, honoring shuffle order.
    pub fn upcoming(&self, limit: usize) -> Vec<(usize, Item)> {
        let Some(cur) = self.current else {
            return Vec::new();
        };
        if self.shuffle && !self.order.is_empty() {
            let start = (self.order_pos + 1).min(self.order.len());
            return self.order[start..]
                .iter()
                .take(limit)
                .filter_map(|&idx| self.items.get(idx).cloned().map(|it| (idx, it)))
                .collect();
        }
        let from = (cur + 1).min(self.items.len());
        let to = (from + limit).min(self.items.len());
        (from..to)
            .map(|idx| (idx, self.items[idx].clone()))
            .collect()
    }

    /// Restores a previously saved queue and cursor without resetting shuffle flag.
    pub fn restore(&mut self, items: Vec<Item>, current: Option<usize>) {
        self.items = items.into_iter().filter(Item::playable).collect();
        self.history.clear();
        self.current = if self.items.is_empty() {
            None
        } else {
            Some(current.unwrap_or(0).min(self.items.len() - 1))
        };
        if self.shuffle {
            self.rebuild_shuffle_deck(self.current);
        } else {
            self.order.clear();
            self.order_pos = 0;
        }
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
        if self.shuffle {
            self.rebuild_shuffle_deck(self.current);
        } else {
            self.order.clear();
            self.order_pos = 0;
        }
        self.current()
    }

    /// Appends; returns true if the queue was idle and should start playing.
    pub fn push(&mut self, item: Item) -> bool {
        if !item.playable() {
            return false;
        }
        let idx = self.items.len();
        self.items.push(item);
        if self.current.is_none() {
            self.current = Some(idx);
            if self.shuffle {
                self.rebuild_shuffle_deck(self.current);
            }
            return true;
        }
        if self.shuffle {
            self.order.push(idx);
        }
        false
    }

    /// Inserts right after the current item (and immediately next in shuffle deck).
    pub fn insert_next(&mut self, item: Item) -> bool {
        match self.current {
            Some(i) if item.playable() => {
                let ins = i + 1;
                self.items.insert(ins, item);
                for h in &mut self.history {
                    if *h >= ins {
                        *h += 1;
                    }
                }
                if self.shuffle {
                    for o in &mut self.order {
                        if *o >= ins {
                            *o += 1;
                        }
                    }
                    let pos = (self.order_pos + 1).min(self.order.len());
                    self.order.insert(pos, ins);
                }
                false
            }
            _ => self.push(item),
        }
    }

    /// Moves a track from `from` to `to`, keeping `current`, `history`, and shuffle deck consistent.
    pub fn move_item(&mut self, from: usize, to: usize) -> bool {
        if from >= self.items.len() || to >= self.items.len() || from == to {
            return false;
        }
        let item = self.items.remove(from);
        self.items.insert(to, item);

        let remap = |idx: usize| -> usize {
            if idx == from {
                to
            } else if from < to && idx > from && idx <= to {
                idx - 1
            } else if to < from && idx >= to && idx < from {
                idx + 1
            } else {
                idx
            }
        };

        if let Some(c) = self.current {
            self.current = Some(remap(c));
        }
        for h in &mut self.history {
            *h = remap(*h);
        }
        for o in &mut self.order {
            *o = remap(*o);
        }
        true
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

        if self.shuffle && !self.order.is_empty() {
            let mut removed_pos = None;
            for (pos, &o) in self.order.iter().enumerate() {
                if o == index {
                    removed_pos = Some(pos);
                    break;
                }
            }
            if let Some(rp) = removed_pos {
                self.order.remove(rp);
                if rp < self.order_pos {
                    self.order_pos -= 1;
                } else if self.order_pos >= self.order.len() && !self.order.is_empty() {
                    self.order_pos = self.order.len() - 1;
                }
            }
            for o in &mut self.order {
                if *o > index {
                    *o -= 1;
                }
            }
        }

        match self.current {
            Some(c) if index < c => {
                self.current = Some(c - 1);
                false
            }
            Some(c) if index == c => {
                if self.items.is_empty() {
                    self.current = None;
                } else if self.shuffle && !self.order.is_empty() {
                    let pos = self.order_pos.min(self.order.len() - 1);
                    self.order_pos = pos;
                    self.current = Some(self.order[pos]);
                } else if c >= self.items.len() {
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
        self.order.clear();
        self.order_pos = 0;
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
            if self.shuffle {
                if let Some(pos) = self.order.iter().position(|&o| o == index) {
                    self.order_pos = pos;
                } else {
                    self.rebuild_shuffle_deck(Some(index));
                }
            }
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
            if self.order.len() != self.items.len() {
                self.rebuild_shuffle_deck(self.current);
            }
            if self.order_pos + 1 < self.order.len() {
                self.order_pos += 1;
                Some(self.order[self.order_pos])
            } else if self.repeat == RepeatMode::All {
                let prev = self.current;
                self.rebuild_shuffle_deck(None);
                // Avoid repeating the track that just finished as the first track of the new cycle.
                if prev.is_some() && self.order.first().copied() == prev && self.order.len() > 1 {
                    self.order.swap(0, 1);
                }
                self.order_pos = 0;
                Some(self.order[0])
            } else {
                None
            }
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
            if self.shuffle
                && let Some(pos) = self.order.iter().position(|&o| o == prev)
            {
                self.order_pos = pos;
            }
            return self.current();
        }
        if self.shuffle && !self.order.is_empty() {
            if self.order_pos > 0 {
                self.order_pos -= 1;
                self.current = Some(self.order[self.order_pos]);
                return self.current();
            }
            return None;
        }
        match self.current {
            Some(c) if c > 0 => {
                self.current = Some(c - 1);
                self.current()
            }
            _ => None,
        }
    }

    /// Index of the next track to play (sequential or next in shuffle deck) for prefetching.
    pub fn peek_next_index(&self) -> Option<usize> {
        if self.items.is_empty() {
            return None;
        }
        if self.shuffle && self.items.len() > 1 && self.order.len() == self.items.len() {
            if self.order_pos + 1 < self.order.len() {
                return Some(self.order[self.order_pos + 1]);
            }
            if self.repeat == RepeatMode::All {
                return self.order.first().copied();
            }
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
                let idx = self.items.len();
                self.items.push(it);
                if self.shuffle {
                    self.order.push(idx);
                }
            }
        }
        self.items.len() - before
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x.max(1);
        self.rng
    }

    fn rebuild_shuffle_deck(&mut self, pin_first: Option<usize>) {
        self.order.clear();
        self.order_pos = 0;
        let n = self.items.len();
        if n == 0 {
            return;
        }
        let mut rest: Vec<usize> = (0..n).filter(|&i| Some(i) != pin_first).collect();
        // Fisher-Yates shuffle
        for i in (1..rest.len()).rev() {
            let j = (self.next_rand() as usize) % (i + 1);
            rest.swap(i, j);
        }
        if let Some(first) = pin_first
            && first < n
        {
            self.order.push(first);
        }
        self.order.extend(rest);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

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
    fn insert_next_goes_after_current_including_shuffle() {
        let mut q = Queue::with_seed(1);
        q.replace(&[song("a"), song("c"), song("d")], 0);
        q.set_shuffle(true);
        q.insert_next(song("b"));
        assert_eq!(q.peek_next_index(), Some(1));
        assert_eq!(q.advance(false).unwrap().video_id, "b");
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
    fn shuffle_deck_visits_every_track_once_and_supports_prefetch() {
        let mut q = Queue::with_seed(42);
        q.replace(&[song("a"), song("b"), song("c"), song("d")], 0);
        q.set_shuffle(true);

        let mut seen = HashSet::new();
        seen.insert(q.current().unwrap().video_id.clone());
        for _ in 0..3 {
            let peek = q.peek_next_index().expect("shuffle prefetch must work");
            let peek_id = q.items()[peek].video_id.clone();
            let next_id = q.advance(false).unwrap().video_id.clone();
            assert_eq!(peek_id, next_id);
            assert!(seen.insert(next_id), "shuffle must not repeat within cycle");
        }
        assert_eq!(seen.len(), 4);
        assert!(q.advance(false).is_none(), "ends cycle when repeat is off");
        assert!(q.back().is_some());
    }

    #[test]
    fn move_item_preserves_current_track() {
        let mut q = Queue::with_seed(1);
        q.replace(&[song("a"), song("b"), song("c")], 1);
        assert!(q.move_item(1, 0));
        assert_eq!(q.current_index(), Some(0));
        assert_eq!(q.current().unwrap().video_id, "b");
        let ids: Vec<_> = q.items().iter().map(|i| i.video_id.as_str()).collect();
        assert_eq!(ids, ["b", "a", "c"]);
    }

    #[test]
    fn extend_unique_dedupes() {
        let mut q = Queue::with_seed(1);
        q.replace(&[song("a")], 0);
        assert_eq!(q.extend_unique(vec![song("a"), song("b"), song("b")]), 1);
    }
}
