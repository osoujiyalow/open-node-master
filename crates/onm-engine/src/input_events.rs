//! Platform-neutral routing of editor input and run termination (EVT-006–010).
//! Adapters classify consumed events at their origin, before focus changes.
//! Notification suppression is implemented on the event bus.

use onm_core::Diagnostic;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// The original recipient, even if a candidate click has already ended the IME session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Canvas,
    Editor,
    Ime,
    Consumed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key<'a> {
    pub key: &'a str,
    pub modifiers: Modifiers,
}

/// Positions and dimensions in logical screen pixels. Pan is the offset of
/// the graph origin from the viewport's top left, before inverse scaling.
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub top_left: [f64; 2],
    pub size: [f64; 2],
    pub pan: [f64; 2],
    pub zoom: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointer {
    pub position: [f64; 2],
    pub button: u16,
}

impl Viewport {
    /// None cancels the gesture, including a drop beyond the viewport.
    pub fn pointer(&self, origin: Origin, screen: [f64; 2], button: u16) -> Option<Pointer> {
        if origin != Origin::Canvas || !self.zoom.is_finite() || self.zoom <= 0. {
            return None;
        }
        let mut position = [0.; 2];
        for (axis, coordinate) in position.iter_mut().enumerate() {
            let local = screen[axis] - self.top_left[axis];
            if !self.size[axis].is_finite() || !(0.0..self.size[axis]).contains(&local) {
                return None;
            }
            *coordinate = (local - self.pan[axis]) / self.zoom;
            if !coordinate.is_finite() {
                return None;
            }
        }
        Some(Pointer { position, button })
    }
}

/// Unique composition identity. Starting another composition for the same
/// case supersedes its old token, even if both texts are identical.
#[derive(Debug, Clone)]
pub struct Composition(Arc<str>);

#[derive(Default)]
pub struct InputRouter {
    pending: BTreeMap<String, Composition>,
}

impl InputRouter {
    /// Bind at compositionstart. A later case selection cannot retarget this token.
    pub fn begin(&mut self, case_id: &str) -> Result<Composition, Diagnostic> {
        if case_id.trim().is_empty() {
            return Err(Diagnostic::new("EMPTY_ID", case_id));
        }
        let token = Composition(Arc::from(case_id));
        self.pending.insert(case_id.into(), token.clone());
        Ok(token)
    }

    /// Pass None for cancellation. Only the first matching end event can
    /// produce an edit. Use the returned ID, never the currently selected case.
    pub fn finish(
        &mut self,
        token: &Composition,
        text: Option<String>,
    ) -> Option<(String, String)> {
        let target = token.0.as_ref();
        if !Arc::ptr_eq(&self.pending.get(target)?.0, &token.0) {
            return None;
        }
        self.pending.remove(target);
        Some((target.into(), text?))
    }

    /// Also pass through the platform composing flag (including legacy IME
    /// process-key events) for keys arriving before compositionstart.
    pub fn shortcut<'a>(&self, origin: Origin, composing: bool, key: Key<'a>) -> Option<Key<'a>> {
        (origin == Origin::Canvas && !composing && self.pending.is_empty()).then_some(key)
    }
}

#[derive(Debug, Default)]
pub struct ExitRequest {
    reason: Option<String>,
    pending: BTreeSet<String>,
}

impl ExitRequest {
    /// Start shutdown once. The callback signals the selected waits, joins
    /// workers and returns the IDs of all resources still awaiting release.
    /// A repeated request only checks whether exit can now proceed.
    pub fn request(&mut self, reason: &str, cleanup: impl FnOnce() -> BTreeSet<String>) -> bool {
        if self.reason.is_none() {
            self.pending = cleanup();
            self.reason = Some(reason.into());
        }
        self.pending.is_empty()
    }

    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }

    pub fn pending(&self) -> &BTreeSet<String> {
        &self.pending
    }

    /// Record successful deferred cleanup, without rerunning other releases.
    pub fn released(&mut self, id: &str) -> bool {
        self.pending.remove(id)
    }
}

#[cfg(not(target_family = "wasm"))]
pub mod waits {
    use std::sync::{Arc, Mutex, mpsc};

    #[derive(Debug, PartialEq, Eq)]
    pub enum Wake<T> {
        Event(T),
        Cancelled,
        Exit,
    }

    /// A wait ID is an opaque one-shot capability. A new wait always has a
    /// separate identity. Share by cloning the Arc, even across worker threads.
    pub struct WaitId<T>(Mutex<Option<mpsc::Sender<Wake<T>>>>);

    impl<T> WaitId<T> {
        /// Call recv on a worker to wait indefinitely. Dropping all copies of
        /// the ID disconnects the receiver instead of stranding the worker.
        pub fn register() -> (Arc<Self>, mpsc::Receiver<Wake<T>>) {
            let (tx, rx) = mpsc::channel();
            (Arc::new(Self(Mutex::new(Some(tx)))), rx)
        }

        /// First signal wins, even when event delivery races cancellation.
        pub fn release(&self, reason: Wake<T>) -> bool {
            let sender = self.0.lock().unwrap_or_else(|e| e.into_inner()).take();
            sender.is_some_and(|tx| tx.send(reason).is_ok())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composing_and_editor_keys_cannot_become_shortcuts() {
        let mut input = InputRouter::default();
        let key = Key {
            key: "Delete",
            modifiers: Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        };
        assert_eq!(input.shortcut(Origin::Editor, false, key), None);
        assert_eq!(input.shortcut(Origin::Canvas, true, key), None);
        let edit = input.begin("A").unwrap();
        assert_eq!(input.shortcut(Origin::Canvas, false, key), None);
        assert_eq!(input.finish(&edit, None), None);
        assert_eq!(input.shortcut(Origin::Canvas, false, key), Some(key));
    }

    #[test]
    fn late_commit_is_bound_to_its_original_case_and_never_replayed() {
        let mut input = InputRouter::default();
        for _ in 0..100 {
            let a = input.begin("A").unwrap();
            let b = input.begin("B").unwrap();
            let commit = || Some("測定開始".into());
            assert_eq!(
                input.finish(&a, commit()),
                Some(("A".into(), "測定開始".into()))
            );
            assert_eq!(input.finish(&a, commit()), None);
            let next = input.begin("B").unwrap();
            assert_eq!(input.finish(&b, commit()), None);
            let raw = "か\u{3099}";
            assert_eq!(
                input.finish(&next, Some(raw.into())),
                Some(("B".into(), raw.into()))
            );
        }
    }

    #[test]
    fn zoom_and_pan_preserve_hits_and_consumed_clicks_never_reach_canvas() {
        let mut view = Viewport {
            top_left: [10., 20.],
            size: [200., 100.],
            pan: [-5., 2.],
            zoom: 1.,
        };
        let hit = view.pointer(Origin::Canvas, [15., 32.], 1).unwrap();
        assert_eq!(hit.position, [10., 10.]);
        view.zoom = 2.;
        assert_eq!(view.pointer(Origin::Canvas, [25., 42.], 1), Some(hit));
        for origin in [Origin::Editor, Origin::Ime, Origin::Consumed] {
            assert_eq!(view.pointer(origin, [25., 42.], 1), None);
        }
        for screen in [[210., 32.], [9., 32.], [10., 120.], [10., f64::NAN]] {
            assert_eq!(view.pointer(Origin::Canvas, screen, 0), None);
        }
    }

    #[test]
    fn repeated_exit_does_not_repeat_cleanup() {
        let mut exit = ExitRequest::default();
        assert!(!exit.request("停止", || BTreeSet::from(["DAQ".into()])));
        assert!(!exit.request("retry", || panic!()));
        assert_eq!(exit.reason(), Some("停止"));
        assert!(exit.pending().contains("DAQ"));
        assert!(exit.released("DAQ"));
        assert!(exit.request("retry", || panic!()));
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn targeted_cancel_then_exit_wakes_independent_workers() {
        use waits::{WaitId, Wake};
        let (a, ra) = WaitId::<()>::register();
        let (b, rb) = WaitId::<()>::register();
        std::thread::scope(|scope| {
            let first = scope.spawn(move || ra.recv().unwrap());
            let second = scope.spawn(move || rb.recv().unwrap());
            assert!(a.release(Wake::Cancelled));
            assert!(!a.release(Wake::Cancelled));
            assert_eq!(first.join().unwrap(), Wake::Cancelled);
            assert!(!second.is_finished());
            assert!(ExitRequest::default().request("stop", || {
                assert!(b.release(Wake::Exit));
                BTreeSet::new()
            }));
            assert_eq!(second.join().unwrap(), Wake::Exit);
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn committed_text_wakes_subscriber_once() {
        use crate::events::EventBus;
        use onm_core::{Type, Value};
        use waits::{WaitId, Wake};
        let mut bus = EventBus::default();
        bus.define("ケースA", Type::Text).unwrap();
        bus.subscribe("ケースA", "受信").unwrap();
        let (wait, rx) = WaitId::register();
        let mut input = InputRouter::default();
        let token = input.begin("ケースA").unwrap();
        let (source, new) = input.finish(&token, Some("測定開始".into())).unwrap();
        let sent = bus
            .change(
                &source,
                Value::Text(String::new()),
                Value::Text(new),
                |_, delivery| {
                    assert_eq!(delivery.target, "受信");
                    assert!(wait.release(Wake::Event(delivery.value.clone())));
                },
            )
            .unwrap();
        assert_eq!(sent, 1);
        assert_eq!(
            rx.try_recv().unwrap(),
            Wake::Event(Value::Text("測定開始".into()))
        );
        assert!(!wait.release(Wake::Exit));
    }
}
