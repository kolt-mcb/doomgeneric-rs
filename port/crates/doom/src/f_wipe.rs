//! `f_wipe.c`: the mission start screen wipe / melt.
//!
//! Nothing here is reachable on the title screen. `D_Display` only takes the
//! wipe path when `gamestate != wipegamestate`, and `wipegamestate` starts at
//! [`GS_DEMOSCREEN`](crate::engine::GS_DEMOSCREEN), which is the state the
//! title screen is in. The four entry points exist so that `D_Display`
//! compiles; the `wipe_scr_start` / `wipe_scr_end` zone blocks C allocates in
//! `wipe_StartScreen` / `wipe_EndScreen` are not modelled.

use crate::engine::Engine;

/// `wipe_ColorXForm` (f_wipe.h): the gradual pixel change for 8-bit only.
pub const WIPE_COLOR_XFORM: i32 = 0;

/// `wipe_Melt` (f_wipe.h): the weird screen melt, and the only `wipeno`
/// `D_Display` passes to [`wipe_screen_wipe`].
pub const WIPE_MELT: i32 = 1;

/// `wipe_ScreenWipe`'s `wipes[]` table holds six function pointers, three per
/// `wipeno`; `wipe_NUMWIPES` is the number of `wipeno`s.
#[allow(dead_code)]
pub const WIPE_NUM_WIPES: i32 = 2;

/// `wipe_StartScreen`: copy the screen into `wipe_scr_start`.
pub fn wipe_start_screen(eng: &mut Engine, x: i32, y: i32, width: i32, height: i32) -> i32 {
    let _ = (eng, x, y, width, height);
    todo!("wipe_StartScreen")
}

/// `wipe_EndScreen`: copy the screen into `wipe_scr_end` and draw the saved
/// `wipe_scr_start` back over it.
pub fn wipe_end_screen(eng: &mut Engine, x: i32, y: i32, width: i32, height: i32) -> i32 {
    let _ = (eng, x, y, width, height);
    todo!("wipe_EndScreen")
}

/// `wipe_ScreenWipe`: run one step of wipe number `wipeno`, returning true
/// once it is finished.
pub fn wipe_screen_wipe(
    eng: &mut Engine,
    wipeno: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    ticks: i32,
) -> bool {
    let _ = (eng, wipeno, x, y, width, height, ticks);
    todo!("wipe_ScreenWipe")
}
