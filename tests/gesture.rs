use hintleaf::gesture::{Effect, Event::*, Gesture, Request, State};
const DOWN: hintleaf::gesture::Event = Down {
    context: 7,
    now_ms: 100,
};
const DUE: hintleaf::gesture::Event = Tick {
    context: 7,
    now_ms: 900,
};
fn read(g: &mut Gesture) -> Request {
    assert_eq!(g.handle(DOWN), Effect::None);
    let Effect::Read(r) = g.handle(DUE) else {
        panic!("expected a request")
    };
    r
}
#[test]
fn threshold_and_release() {
    let mut g = Gesture::new(800);
    g.handle(DOWN);
    assert_eq!(
        g.handle(Tick {
            context: 7,
            now_ms: 899
        }),
        Effect::None
    );
    g.handle(Down {
        context: 7,
        now_ms: 899,
    });
    let Effect::Read(r) = g.handle(DUE) else {
        panic!()
    };
    assert_eq!(g.handle(DUE), Effect::None);
    assert_eq!(
        g.handle(Ready {
            request: r,
            foreground: 7
        }),
        Effect::Show(r)
    );
    assert_eq!(g.handle(Released), Effect::Hide);
    assert_eq!(g.handle(Released), Effect::None);
    assert_eq!(g.state(), State::Idle);
}
#[test]
fn short_tap_is_invisible() {
    let mut g = Gesture::new(800);
    g.handle(DOWN);
    g.handle(Released);
    assert_eq!(g.handle(DUE), Effect::None);
    assert_eq!(g.state(), State::Idle);
}
#[test]
fn chord_suppresses_until_all_triggers_are_up() {
    let mut g = Gesture::new(800);
    g.handle(DOWN);
    g.handle(Cancel);
    g.handle(DOWN);
    assert_eq!(g.handle(DUE), Effect::None);
    assert_eq!(g.state(), State::Suppressed);
    g.handle(Released);
    read(&mut g);
}
#[test]
fn focus_change_during_delay() {
    let mut g = Gesture::new(800);
    g.handle(DOWN);
    assert_eq!(
        g.handle(Tick {
            context: 8,
            now_ms: 900
        }),
        Effect::None
    );
    assert_eq!(g.state(), State::Suppressed);
}
#[test]
fn interrupted_read_cannot_reopen() {
    let mut g = Gesture::new(800);
    let r = read(&mut g);
    assert_eq!(g.handle(Cancel), Effect::Abort(r));
    assert_eq!(
        g.handle(Ready {
            request: r,
            foreground: 7
        }),
        Effect::None
    );
    assert_eq!(g.state(), State::Suppressed);
}
#[test]
fn new_hold_in_same_window_rejects_late_reply() {
    let mut g = Gesture::new(800);
    let old = read(&mut g);
    assert_eq!(g.handle(Released), Effect::Abort(old));
    let current = read(&mut g);
    assert_ne!(old, current);
    assert_eq!(
        g.handle(Ready {
            request: old,
            foreground: 7
        }),
        Effect::None
    );
    assert_eq!(
        g.handle(Ready {
            request: current,
            foreground: 7
        }),
        Effect::Show(current)
    );
    assert_eq!(
        g.handle(Ready {
            request: current,
            foreground: 7
        }),
        Effect::None
    );
}
#[test]
fn verify_foreground_at_delivery() {
    let mut g = Gesture::new(800);
    let r = read(&mut g);
    assert_eq!(
        g.handle(Ready {
            request: r,
            foreground: 8
        }),
        Effect::Abort(r)
    );
    assert_eq!(g.state(), State::Suppressed);
}
#[test]
fn current_panel_hides_on_focus_loss_or_interruption() {
    for end in [
        Tick {
            context: 9,
            now_ms: 1100,
        },
        Cancel,
    ] {
        let mut g = Gesture::new(800);
        let r = read(&mut g);
        g.handle(Ready {
            request: r,
            foreground: 7,
        });
        assert_eq!(g.handle(end), Effect::Hide);
        assert_eq!(g.state(), State::Suppressed);
    }
}
