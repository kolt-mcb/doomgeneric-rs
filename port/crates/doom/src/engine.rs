//! The engine's global state: the Rust form of doomgeneric's file-scope
//! globals plus the machine it runs on.
//!
//! C reaches globals by name from anywhere; here they are fields of one
//! struct and every engine function takes `&mut Engine`. C's integer
//! arithmetic is `-fwrapv`, so every operation that can overflow uses the
//! `wrapping_*` methods.

use crate::d_iwad::Iwad;
use crate::d_loop::TicLoop;
use crate::g_game::Game;
use crate::hu_stuff::HeadsUp;
use crate::i_system::ExitFunc;
use crate::m_argv::Argv;
use crate::m_config::Misc;
use crate::m_menu::Menu;
use crate::p_setup::Setup;
use crate::r_data::Render;
use crate::s_sound::Sound;
use crate::st_stuff::StatusBar;
use crate::Platform;
use crate::m_random::Random;
use crate::w_wad::Wads;
use crate::z_zone::Zone;

/// `SCREENWIDTH` / `SCREENHEIGHT` (doomdef.h).
pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

/// `TICRATE` (d_main.h).
pub const TICRATE: u32 = 35;

/// `MAXPLAYERS` (d_main.h).
pub const MAXPLAYERS: usize = 4;

/// The engine and everything it owns.
pub struct Engine {
    /// The machine: doomgeneric's `DG_*` functions and the harness's sound
    /// and music modules.
    pub platform: Box<dyn Platform>,

    /// `z_zone.c`.
    pub zone: Zone,
    /// `w_wad.c`.
    pub wads: Wads,

    // ---- i_timer.c ----------------------------------------------------
    /// `basetime`: the harness clock reading at the first `I_GetTicks`.
    pub basetime: u32,

    // ---- i_system.c ---------------------------------------------------
    /// `exit_funcs`: the `I_AtExit` list, run by `I_Quit` / `D_Endoom`.
    pub exit_funcs: Vec<(ExitFunc, bool)>,

    // ---- i_video.c / v_video.c ----------------------------------------
    /// `I_VideoBuffer`: the 320x200 palette-index screen, a zone block.
    pub video_buffer: u32,
    /// `dest_screen` (v_video.c): where the v_video code draws, normally
    /// `I_VideoBuffer`.
    pub dest_screen: u32,
    /// `dirtybox` (v_video.c).
    pub dirtybox: [i32; 4],
    /// `fb_scaling` (i_video.c).
    pub fb_scaling: i32,
    /// `s_Fb.bits_per_pixel` (i_video.c).
    pub bits_per_pixel: i32,
    /// `s_Fb.red.offset` (i_video.c).
    pub red_offset: i32,
    /// `s_Fb.green.offset` (i_video.c).
    pub green_offset: i32,
    /// `s_Fb.blue.offset` (i_video.c).
    pub blue_offset: i32,
    /// `screenvisible` (i_video.c).
    pub screenvisible: bool,
    /// `colors` (i_video.c): the palette converted to RGB.
    pub colors: [Color; 256],
    /// `usegamma` (i_video.c).
    pub usegamma: i32,
    /// Scratch for `I_FinishUpdate`: the scaled 640x400 frame.
    pub frame_pixels: Vec<u32>,

    // ---- m_random.c ---------------------------------------------------
    pub random: Random,

    // ---- d_event.c / i_input.c ----------------------------------------
    pub events: crate::d_event::EventQueue,
    /// `shiftdown` (i_input.c).
    pub shiftdown: i32,

    // ---- d_loop.c -----------------------------------------------------
    /// `gametic`.
    pub gametic: i32,
    /// `maketic`.
    pub maketic: i32,
    /// `recvtic`.
    pub recvtic: i32,
    /// `lasttime`.
    pub lasttime: i32,
    /// `oldentertics`: the `I_GetTime` of the previous `TryRunTics`.
    pub oldentertics: i32,
    /// `skiptics`.
    pub skiptics: i32,
    /// `ticdup`.
    pub ticdup: i32,
    /// `new_sync`.
    pub new_sync: bool,
    /// `singletics`.
    pub singletics: bool,
    /// `localplayer`.
    pub localplayer: i32,
    /// `ticdata`: `BACKUPTICS` ticcmd sets.
    pub ticdata: Vec<TicCmdSet>,

    // ---- g_game.c -----------------------------------------------------
    /// `leveltime`.
    pub leveltime: i32,
    /// `gamestate`: BSS, so it starts at `GS_LEVEL` (0) like the C global.
    pub gamestate: i32,
    /// `gameaction`.
    pub gameaction: i32,
    /// `gameskill`.
    pub gameskill: i32,
    /// `gameepisode`.
    pub gameepisode: i32,
    /// `gamemap`.
    pub gamemap: i32,
    /// `paused`.
    pub paused: bool,
    /// `menuactive` (m_menu.c).
    pub menuactive: bool,
    /// `automapactive` (am_map.c).
    pub automapactive: bool,
    /// `prndindex` / `rndindex` (m_random.c).
    pub prndindex: i32,
    pub rndindex: i32,

    // ---- one sub-struct per remaining C module ----
    pub m_argv: Argv,
    pub m_config: Misc,
    pub d_iwad: Iwad,
    pub s_sound: Sound,
    pub m_menu: Menu,
    pub r_data: Render,
    pub p_setup: Setup,
    pub st_stuff: StatusBar,
    pub hu_stuff: HeadsUp,
    /// `d_loop.c`.
    pub dloop: TicLoop,
    /// `g_game.c`.
    pub game: Game,
}

/// A `color` (i_video.c).
#[derive(Default, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// One `ticcmd_set_t` (d_loop.c): `MAXPLAYERS` commands plus the ingame
/// flags. `cmds` is `ticcmd_t`, whose only used field here is the command
/// byte stream the playsim reads; the title screen never reads it.
#[derive(Default, Clone)]
pub struct TicCmdSet {
    pub ingame: [bool; MAXPLAYERS],
    pub cmds: [TicCmd; MAXPLAYERS],
}

/// `ticcmd_t` (d_ticcmd.h), reduced to the fields the port needs. The C
/// struct is 32 bytes; `BuildTiccmd` memsets it and fills the movement
/// fields, so the exact width only matters for `memcpy`.
#[derive(Default, Clone, Copy)]
pub struct TicCmd {
    pub forwardmove: i32,
    pub sidemove: i32,
    pub angleturn: i32,
    pub conscmd: i32,
    pub chipsize: u8,
    pub angleaim: i32,
    pub cameradelta: [i32; 2],
    pub gamebuttons: i32,
    pub bytebuttons: [bool; 8],
}

impl Engine {
    pub fn new(platform: Box<dyn Platform>) -> Engine {
        Engine {
            platform,
            zone: Zone::default(),
            wads: Wads::new(),
            basetime: 0,
            exit_funcs: Vec::new(),
            video_buffer: 0,
            dest_screen: 0,
            dirtybox: [0; 4],
            fb_scaling: 1,
            bits_per_pixel: 0,
            red_offset: 0,
            green_offset: 0,
            blue_offset: 0,
            screenvisible: false,
            colors: [Color::default(); 256],
            usegamma: 0,
            frame_pixels: vec![0u32; crate::RESX * crate::RESY],
            random: Random::new(),
            events: crate::d_event::EventQueue::new(),
            shiftdown: 0,
            gametic: 0,
            maketic: 0,
            recvtic: 0,
            lasttime: 0,
            oldentertics: 0,
            skiptics: 0,
            ticdup: 1,
            new_sync: false,
            singletics: false,
            localplayer: 0,
            ticdata: vec![TicCmdSet::default(); crate::d_loop::BACKUPTICS],
            leveltime: 0,
            gamestate: 0,
            gameaction: 0,
            gameskill: 0,
            gameepisode: 0,
            gamemap: 0,
            paused: false,
            menuactive: false,
            automapactive: false,
            prndindex: 0,
            rndindex: 0,
            m_argv: Default::default(),
            m_config: Default::default(),
            d_iwad: Default::default(),
            s_sound: Default::default(),
            m_menu: Default::default(),
            r_data: Default::default(),
            p_setup: Default::default(),
            st_stuff: Default::default(),
            hu_stuff: Default::default(),
            dloop: Default::default(),
            game: Default::default(),
        }
    }

    /// `I_GetTicks`.
    pub fn i_get_ticks(&mut self) -> u32 {
        self.platform.ticks_ms()
    }

    /// `I_GetTimeMS`.
    pub fn i_get_time_ms(&mut self) -> u32 {
        let ticks = self.i_get_ticks();
        if self.basetime == 0 {
            self.basetime = ticks;
        }
        ticks.wrapping_sub(self.basetime)
    }

    /// `I_GetTime`.
    pub fn i_get_time(&mut self) -> i32 {
        let ticks = self.i_get_time_ms();
        (ticks.wrapping_mul(TICRATE) / 1000) as i32
    }

    /// `I_Sleep`.
    pub fn i_sleep(&mut self, ms: u32) {
        self.platform.sleep_ms(ms);
    }

    /// `I_Error`: report and stop. C prints to stderr and exits; here the
    /// panic ends the process the same way, after the trace has been
    /// flushed.
    pub fn i_error(&mut self, msg: &str) -> ! {
        eprintln!("I_Error: {msg}");
        panic!("I_Error: {msg}");
    }

    /// `I_AtExit`.
    pub fn i_at_exit(&mut self, func: ExitFunc, run_on_error: bool) {
        self.exit_funcs.push((func, run_on_error));
    }
}
