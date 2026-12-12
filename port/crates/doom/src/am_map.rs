//! The automap (am_map.c).

use crate::engine::Engine;

/// `AM_Ticker`.
pub fn am_ticker(_eng: &mut Engine) {
    todo!("AM_Ticker")
}

/// `AM_Drawer`: only reached from `D_Display`'s `GS_LEVEL` arm, which the
/// title screen never takes.
pub fn am_drawer(eng: &mut Engine) {
    let _ = eng;
    todo!("AM_Drawer")
}