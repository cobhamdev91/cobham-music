//! The play queue: pure data and rules, no I/O, so it is easy to test.

use crate::api::Item;

#[derive(Default)]
pub struct Queue {
    items: Vec<Item>,
    current: Option<usize>,
}

impl Queue {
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

    /// Replaces the queue with the playable `items` and selects the one that
    /// was at `start` in the original list.
    pub fn replace(&mut self, items: &[Item], start: usize) -> Option<&Item> {
        let skipped = items[..start.min(items.len())]
            .iter()
            .filter(|i| !i.playable())
            .count();
        self.items = items.iter().filter(|i| i.playable()).cloned().collect();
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
        self.current = None;
    }

    pub fn jump(&mut self, index: usize) -> Option<&Item> {
        if index < self.items.len() {
            self.current = Some(index);
        }
        self.current()
    }

    /// Moves to the next item; None at the end (the current item stays selected).
    pub fn advance(&mut self) -> Option<&Item> {
        let next = self.current.map_or(0, |c| c + 1);
        if next < self.items.len() {
            self.current = Some(next);
            self.current()
        } else {
            None
        }
    }

    pub fn back(&mut self) -> Option<&Item> {
        match self.current {
            Some(c) if c > 0 => {
                self.current = Some(c - 1);
                self.current()
            }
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
        let mut q = Queue::default();
        let cur = q
            .replace(&[album(), song("a"), album(), song("b")], 3)
            .cloned();
        assert_eq!(q.len(), 2);
        assert_eq!(cur.unwrap().video_id, "b");
    }

    #[test]
    fn push_starts_when_idle() {
        let mut q = Queue::default();
        assert!(q.push(song("a")));
        assert!(!q.push(song("b")));
        assert_eq!(q.current().unwrap().video_id, "a");
    }

    #[test]
    fn insert_next_goes_after_current() {
        let mut q = Queue::default();
        q.replace(&[song("a"), song("c")], 0);
        q.insert_next(song("b"));
        let ids: Vec<_> = q.items().iter().map(|i| i.video_id.as_str()).collect();
        assert_eq!(ids, ["a", "b", "c"]);
    }

    #[test]
    fn remove_adjusts_current() {
        let mut q = Queue::default();
        q.replace(&[song("a"), song("b"), song("c")], 2);
        assert!(!q.remove(0));
        assert_eq!(q.current().unwrap().video_id, "c");
        assert!(q.remove(1)); // removing the current, last item
        assert_eq!(q.current_index(), None);
    }

    #[test]
    fn advance_and_back() {
        let mut q = Queue::default();
        q.replace(&[song("a"), song("b")], 0);
        assert_eq!(q.advance().unwrap().video_id, "b");
        assert!(q.advance().is_none());
        assert_eq!(q.current().unwrap().video_id, "b");
        assert_eq!(q.back().unwrap().video_id, "a");
        assert!(q.back().is_none());
    }

    #[test]
    fn extend_unique_dedupes() {
        let mut q = Queue::default();
        q.replace(&[song("a")], 0);
        assert_eq!(q.extend_unique(vec![song("a"), song("b"), song("b")]), 1);
    }
}
