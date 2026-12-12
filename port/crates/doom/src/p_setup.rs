//! `p_setup.c`: the world state the harness's `state_hash` reads.

use crate::engine::Engine;

/// A thinker whose `function.acp1` is `P_MobjThinker`, reduced to the fields
/// `state_hash` reads. `state` is `mo->state - states`, or -1 when NULL.
#[derive(Default, Clone, Copy)]
pub struct MobjThinker {
    pub r#type: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub angle: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub health: i32,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub reactiontime: i32,
    pub threshold: i32,
}

/// A `sector_t`, reduced to the fields `state_hash` reads.
#[derive(Default, Clone, Copy)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub floorpic: i32,
    pub ceilingpic: i32,
}

#[derive(Default, Clone)]
pub struct Setup {
    /// `numsectors`.
    pub numsectors: i32,
    /// `sectors`, of which the first `numsectors` are live.
    pub sectors: Vec<Sector>,
    /// `thinkercap`'s list of `P_MobjThinker` thinkers, in list order. An
    /// empty list is `thinkercap.next == NULL`.
    pub mobj_thinkers: Vec<MobjThinker>,
}

/// `P_Init`: the level data is not loaded until a game starts, so at boot
/// there are no sectors and no thinkers.
pub fn p_init(_eng: &mut Engine) {}
/// `P_Ticker`.
pub fn p_ticker(_eng: &mut Engine) {
    todo!("P_Ticker")
}
