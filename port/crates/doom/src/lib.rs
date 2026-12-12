//! The Doom engine, ported from doomgeneric (ref/doomgeneric).
//!
//! Safe Rust only, no dependencies outside this workspace, no C.
//! The engine talks to the outside world only through [`Platform`],
//! the Rust form of doomgeneric's `DG_*` functions plus its sound and
//! music modules (see ref/HARNESS.md).
#![forbid(unsafe_code)]

pub mod am_map;
pub mod d_event;
pub mod m_argv;
pub mod m_config;
pub mod d_iwad;
pub mod s_sound;
pub mod m_menu;
pub mod r_data;
pub mod p_saveg;
pub mod p_setup;
pub mod st_stuff;
pub mod hu_stuff;
pub mod d_loop;
pub mod d_main;
pub mod d_net;
pub mod doomkeys;
pub mod engine;
pub mod f_finale;
pub mod f_wipe;
pub mod g_game;
pub mod i_endoom;
pub mod i_system;
pub mod i_video;
pub mod m_bbox;
pub mod m_fixed;
pub mod m_random;
pub mod patch;
pub mod r_main;
pub mod statdump;
pub mod tables;
pub mod tables_math;
pub mod v_video;
pub mod w_checksum;
pub mod w_main;
pub mod w_wad;
pub mod wi_stuff;
pub mod d_mode;
pub mod z_zone;

/// Width and height of the frame buffer, as doomgeneric's defaults.
pub const RESX: usize = 640;
pub const RESY: usize = 400;

/// What the engine needs from the machine it runs on.
/// The headless test runner and the playable app each implement it.
pub trait Platform {
    /// `DG_DrawFrame`: `pixels` is RESX*RESY 0x00RRGGBB values.
    fn draw_frame(&mut self, pixels: &[u32]);
    /// `DG_SleepMs`.
    fn sleep_ms(&mut self, ms: u32);
    /// `DG_GetTicksMs`.
    fn ticks_ms(&mut self) -> u32;
    /// `DG_GetKey`: the next key event, `(pressed, doom key code)`.
    fn get_key(&mut self) -> Option<(bool, u8)>;
    /// `DG_SetWindowTitle`.
    fn set_window_title(&mut self, title: &str);

    // `sound_module_t`: the harness's `DG_sound_module`.

    /// `Snd_Init`.
    fn snd_init(&mut self, sfx_prefix: bool) -> bool;
    /// `Snd_Shutdown`.
    fn snd_shutdown(&mut self);
    /// `Snd_Update`.
    fn snd_update(&mut self);
    /// `Snd_UpdateSoundParams`.
    fn snd_update_sound_params(&mut self, channel: i32, vol: i32, sep: i32);
    /// `Snd_StartSound`: `name` is the sfx name for the trace, `duration_ms`
    /// the length of its lump at the current clock reading.
    fn snd_start_sound(&mut self, name: &[u8], channel: i32, vol: i32, sep: i32, duration_ms: u32) -> i32;
    /// `Snd_StopSound`.
    fn snd_stop_sound(&mut self, channel: i32);
    /// `Snd_SoundIsPlaying`.
    fn snd_sound_is_playing(&mut self, channel: i32) -> bool;
    /// `Snd_CacheSounds`.
    fn snd_cache_sounds(&mut self);

    // `music_module_t`: the harness's `DG_music_module`.

    /// `Mus_Init`.
    fn mus_init(&mut self) -> bool;
    /// `Mus_Shutdown`.
    fn mus_shutdown(&mut self);
    /// `Mus_SetMusicVolume`.
    fn mus_set_music_volume(&mut self, volume: i32);
    /// `Mus_Pause`.
    fn mus_pause(&mut self);
    /// `Mus_Resume`.
    fn mus_resume(&mut self);
    /// `Mus_RegisterSong`: returns the handle C would get back.
    fn mus_register_song(&mut self, data: &[u8]) -> i32;
    /// `Mus_UnRegisterSong`.
    fn mus_unregister_song(&mut self, handle: i32);
    /// `Mus_PlaySong`.
    fn mus_play_song(&mut self, handle: i32, looping: bool);
    /// `Mus_StopSong`.
    fn mus_stop_song(&mut self);
    /// `Mus_MusicIsPlaying`.
    fn mus_music_is_playing(&mut self) -> bool;
    /// `Mus_Poll`.
    fn mus_poll(&mut self);

    /// Downcast hook so a runner can recover its own platform from an
    /// `Engine`; every implementation is `fn as_any_mut(&mut self) ->
    /// &mut dyn Any { self }`.
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}
