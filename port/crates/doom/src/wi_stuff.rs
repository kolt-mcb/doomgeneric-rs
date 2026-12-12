//! `wi_stuff.c`: the intermission screen.
//!
//! Not reachable on the title screen, which sits in `GS_DEMOSCREEN`; the
//! drawer exists so that `D_Display`'s `GS_INTERMISSION` arm compiles.

use crate::engine::Engine;

/// `WI_Drawer`.
pub fn wi_drawer(eng: &mut Engine) {
    let _ = eng;
    todo!("WI_Drawer")
}
