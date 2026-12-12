//! Event queue (d_event.c).

/// `MAXEVENTS`.
pub const MAXEVENTS: usize = 64;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_SPECIAL: u8 = 128;
pub const BT_SPECIALMASK: u8 = 3;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u32 = 3;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u32 = 2;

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
