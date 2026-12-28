//! Consume classified events only. Time comes from a monotonic clock in the host.
//! A context identifies an activation of a particular window, not just its app.
pub type Context = u64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Request {
    pub context: Context,
    pub generation: u64,
}

#[derive(Default, Debug, Eq, PartialEq, Clone, Copy)]
pub enum State {
    #[default]
    Idle,
    Waiting {
        request: Request,
        due_ms: u64,
    },
    Reading(Request),
    Visible(Request),
    Suppressed,
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub enum Event {
    Down {
        context: Context,
        now_ms: u64,
    },
    Tick {
        context: Context,
        now_ms: u64,
    },
    Ready {
        request: Request,
        foreground: Context,
    },
    // Another key, click, focus change, invalid permission or interrupted session.
    Cancel,
    // Use this only when all trigger keys are up.
    Released,
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub enum Effect {
    None,
    Read(Request),
    Show(Request),
    Hide,
    Abort(Request),
}

#[derive(Debug)]
pub struct Gesture {
    state: State,
    delay_ms: u64,
    generation: u64,
}

impl Gesture {
    pub fn new(delay_ms: u64) -> Self {
        Self {
            state: State::Idle,
            delay_ms,
            generation: 0,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    fn stop(&mut self, next: State) -> Effect {
        let old = std::mem::replace(&mut self.state, next);
        match old {
            State::Visible(_) => Effect::Hide,
            State::Reading(request) => Effect::Abort(request),
            _ => Effect::None,
        }
    }

    pub fn handle(&mut self, event: Event) -> Effect {
        use State::*;
        match (self.state, event) {
            (_, Event::Released) => return self.stop(Idle),
            (Idle, Event::Down { context, now_ms }) => {
                self.generation = self.generation.wrapping_add(1);
                self.state = Waiting {
                    request: Request {
                        context,
                        generation: self.generation,
                    },
                    due_ms: now_ms.saturating_add(self.delay_ms),
                };
            }
            (Idle, _) => {}
            (_, Event::Cancel) => return self.stop(Suppressed),
            (
                Waiting { request, .. } | Reading(request) | Visible(request),
                Event::Tick { context, .. } | Event::Down { context, .. },
            ) if request.context != context => return self.stop(Suppressed),
            (Waiting { request, due_ms }, Event::Tick { now_ms, .. }) if now_ms >= due_ms => {
                self.state = Reading(request);
                return Effect::Read(request);
            }
            (
                Reading(expected),
                Event::Ready {
                    request,
                    foreground,
                },
            ) if expected == request => {
                if foreground != request.context {
                    return self.stop(Suppressed);
                }
                self.state = Visible(request);
                return Effect::Show(request);
            }
            // Repeated downs and stale completions must not re-arm the gesture.
            _ => {}
        }
        Effect::None
    }
}
