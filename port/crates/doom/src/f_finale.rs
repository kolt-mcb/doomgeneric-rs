//! `f_finale.c`: the post-level finale screens.
//!
//! Not reachable on the title screen, which sits in `GS_DEMOSCREEN`; the
//! drawer exists so that `D_Display`'s `GS_FINALE` arm compiles.

use crate::engine::Engine;

/// `F_Drawer`.
pub fn f_drawer(eng: &mut Engine) {
    let _ = eng;
    todo!("F_Drawer")
}
