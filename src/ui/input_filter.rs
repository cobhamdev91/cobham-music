//! Input clean-up applied before egui sees each frame's events.

use egui::{Event, ImeEvent, RawInput};

/// Drops IME enable/disable events that repeat the current IME state.
///
/// Some Wayland compositors (seen on KDE Plasma) send `Ime(Disabled)` on
/// every frame. egui repaints immediately for any event, so the window would
/// redraw continuously (~180 fps) and burn CPU for nothing. Real state changes
/// still pass through, so typing with an input method keeps working.
#[derive(Default)]
pub struct ImeDedup {
    enabled: Option<bool>,
}

impl ImeDedup {
    pub fn filter(&mut self, input: &mut RawInput) {
        input.events.retain(|event| {
            let state = match event {
                Event::Ime(ImeEvent::Enabled) => true,
                Event::Ime(ImeEvent::Disabled) => false,
                _ => return true,
            };
            let changed = self.enabled != Some(state);
            self.enabled = Some(state);
            changed
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(events: Vec<Event>) -> RawInput {
        RawInput {
            events,
            ..RawInput::default()
        }
    }

    #[test]
    fn repeated_disable_is_dropped() {
        let mut f = ImeDedup::default();
        let mut first = input(vec![Event::Ime(ImeEvent::Disabled)]);
        f.filter(&mut first);
        assert_eq!(first.events.len(), 1);
        let mut again = input(vec![Event::Ime(ImeEvent::Disabled)]);
        f.filter(&mut again);
        assert!(again.events.is_empty());
    }

    #[test]
    fn state_changes_and_other_events_pass() {
        let mut f = ImeDedup::default();
        let mut i = input(vec![
            Event::Ime(ImeEvent::Enabled),
            Event::Text("ơ".into()),
            Event::Ime(ImeEvent::Enabled),
            Event::Ime(ImeEvent::Disabled),
        ]);
        f.filter(&mut i);
        assert_eq!(i.events.len(), 3);
        assert!(matches!(i.events[1], Event::Text(_)));
        assert!(matches!(i.events[2], Event::Ime(ImeEvent::Disabled)));
    }
}
