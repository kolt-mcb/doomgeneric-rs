//! `state_hash` (ref/harness/harness.c): the FNV hash of the engine's
//! game state, emitted as the `S` line of every frame.
//!
//! The C harness reads the engine's globals directly; here it reads the
//! matching [`Engine`] fields.

use doom::engine::Engine;
use crate::harness::{fnv_i32, FNV_OFFSET};

/// Hashes the state exactly the way `state_hash` does.
pub fn state_hash(eng: &Engine) -> u64 {
    let mut h = FNV_OFFSET;
    for v in [
        eng.gametic,
        eng.leveltime,
        eng.gamestate,
        eng.gameaction,
        eng.gameskill,
        eng.gameepisode,
        eng.gamemap,
        eng.paused as i32,
        eng.menuactive as i32,
        eng.automapactive as i32,
        eng.prndindex,
        eng.rndindex,
    ] {
        h = fnv_i32(h, v);
    }
    h
}
