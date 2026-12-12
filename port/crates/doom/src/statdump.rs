//! `statdump.c`: the `-statdump` external statistics report.
//!
//! C registers `StatDump` with `I_AtExit` from `D_DoomMain`, so this is the
//! only part of the file reachable from the startup path.

use crate::engine::Engine;

/// `StatDump` (statdump.c): dump the accumulated statistics to stdout.
///
/// `StatCopy` is not ported: its only caller is `G_WorldDone`
/// (`g_game.c`), which is still a `todo!()` stub.
pub fn stat_dump(_eng: &mut Engine) {
    todo!("StatDump")
}