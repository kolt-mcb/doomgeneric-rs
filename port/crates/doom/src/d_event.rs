//! Event queue (d_event.c).

/// `MAXEVENTS`.
pub const MAXEVENTS: usize = 64;

/// `evtype_t`.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum EvType {
    #[default]
    KeyDown,
    KeyUp,
    Mouse,
    Joystick,
    Quit,
}

/// `event_t`.
#[derive(Default, Clone, Copy)]
pub struct Event {
    pub type_: EvType,
    pub data1: i32,
    pub data2: i32,
    pub data3: i32,
    pub data4: i32,
}

/// The engine's event queue: `events`, `eventhead`, `eventtail`.
pub struct EventQueue {
    events: Vec<Event>,
    pub eventhead: usize,
    pub eventtail: usize,
}

impl EventQueue {
    pub fn new() -> EventQueue {
        EventQueue {
            events: vec![Event::default(); MAXEVENTS],
            eventhead: 0,
            eventtail: 0,
        }
    }

    /// `D_PostEvent`.
    pub fn post_event(&mut self, ev: Event) {
        self.events[self.eventhead] = ev;
        self.eventhead = (self.eventhead + 1) % MAXEVENTS;
    }

    /// `D_PopEvent`: the next event, or `None` when the queue is empty.
    pub fn pop_event(&mut self) -> Option<Event> {
        if self.eventtail == self.eventhead {
            return None;
        }
        let ev = self.events[self.eventtail];
        self.eventtail = (self.eventtail + 1) % MAXEVENTS;
        Some(ev)
    }
}
