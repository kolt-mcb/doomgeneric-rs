//! `doomgeneric.c` and the top of `d_main.c`.
//!
//! The startup sequence and the frame driver land with the rest of d_main.

use crate::engine::Engine;

/// `doomgeneric_Create`: `M_FindResponseFile`, allocate the frame buffer,
/// `DG_Init`, `D_DoomMain`.
pub fn doomgeneric_create(_eng: &mut Engine, _argv: &[String]) {
    unimplemented!("doomgeneric_create")
}

/// `doomgeneric_Tick`: `I_StartFrame`, `TryRunTics`, `S_UpdateSounds`,
/// `D_Display`.
pub fn doomgeneric_tick(_eng: &mut Engine) {
    unimplemented!("doomgeneric_tick")
}
