//! Browser-only harness. The example profiles are in memory so reads finish immediately.
use hintleaf::gesture::{Effect, Event, Gesture, State};
use std::cell::RefCell;
thread_local! {
    static MODEL: RefCell<Gesture> = RefCell::new(Gesture::new(800));
}

/// No pointers or text cross this interface. The browser has already classified the input.
#[unsafe(no_mangle)]
pub extern "C" fn step(kind: u32, context: u32, now_ms: f64) -> u32 {
    MODEL.with(|cell| {
        let mut g = cell.borrow_mut();
        let context = u64::from(context);
        let now_ms = now_ms as u64;
        let event = match kind {
            0 => Event::Down { context, now_ms },
            1 => Event::Tick { context, now_ms },
            2 => Event::Released,
            _ => Event::Cancel,
        };
        if let Effect::Read(request) = g.handle(event) {
            g.handle(Event::Ready {
                request,
                foreground: context,
            });
        }
        match g.state() {
            State::Idle => 0,
            State::Waiting { .. } | State::Reading(_) => 1,
            State::Visible(_) => 2,
            State::Suppressed => 3,
        }
    })
}
