//! The game controller (g_game.c).

use crate::engine::Engine;

/// `G_SaveGame`.
pub fn g_save_game(_eng: &mut Engine, _slot: i32, _desc: &str) {
    unimplemented!("G_SaveGame")
}

/// `G_LoadGame`.
pub fn g_load_game(_eng: &mut Engine, _slot: i32) {
    unimplemented!("G_LoadGame")
}

/// `G_ExitLevel`.
pub fn g_exit_level(_eng: &mut Engine) {
    unimplemented!("G_ExitLevel")
}

/// The `g_game.c` globals.
#[derive(Default, Clone)]
pub struct Game {
}
