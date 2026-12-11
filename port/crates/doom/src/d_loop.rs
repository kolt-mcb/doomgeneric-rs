//! The game loop (d_loop.c).
//!
//! The parts that need the playsim (`BuildNewTic`, `NetUpdate`,
//! `TryRunTics`) arrive with d_main; this holds the loop's state and the
//! helpers that do not depend on it.

use crate::engine::Engine;

/// `BACKUPTICS` (net_defs.h).
pub const BACKUPTICS: usize = 128;

/// `D_RegisterLoopCallbacks`: the single-player loop uses the doomgeneric
/// functions directly, so there is nothing to register.
pub fn d_register_loop_callbacks(_eng: &mut Engine) {}

/// The `d_loop.c` globals.
#[derive(Default, Clone)]
pub struct TicLoop {
}
