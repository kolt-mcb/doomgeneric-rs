//! `p_saveg.c`: the savegame archive reader / writer.
//!
//! Only the file name helper is ported; the archive code is not, and the
//! title screen never reaches it.

use crate::engine::Engine;

/// `SAVEGAMENAME` (dstrings.h).
pub const SAVEGAME_NAME: &str = "doomsav";

/// `P_SaveGameFile`: the path of savegame `slot` inside `savegamedir`.
///
/// C hands back a static buffer sized once from `savegamedir` and builds the
/// name in two steps; the port formats the same `"%s%s"` in one go, which is
/// identical for every caller.
pub fn p_save_game_file(eng: &Engine, slot: i32) -> String {
    format!("{}{SAVEGAME_NAME}{slot}.dsg", eng.savegamedir)
}
