//! The engine's global state: the Rust form of doomgeneric's file-scope
//! globals plus the machine it runs on.
//!
//! C reaches globals by name from anywhere; here they are fields of one
//! struct and every engine function takes `&mut Engine`. C's integer
//! arithmetic is `-fwrapv`, so every operation that can overflow uses the
//! `wrapping_*` methods.

use crate::d_iwad::Iwad;
use crate::d_loop::{TicCmdSet, TicLoop};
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
    /// `screensaver_mode` (i_video.c).
    pub screensaver_mode: bool,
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
    /// `startTime` (d_loop.c), the `I_GetTime()` reading `D_StartGameLoop`
    /// recorded. Only `timingDemo` reads it.
    pub start_time: i32,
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
    /// `drone` (d_main.c).
    pub drone: bool,
    /// `storedemo` (d_main.c).
    pub storedemo: bool,
    /// `net_client_connected` (d_net.c / net_client.c).
    pub net_client_connected: bool,
    /// `ticdata`: `BACKUPTICS` ticcmd sets.
    pub ticdata: Vec<TicCmdSet>,

    // ---- d_main.c ------------------------------------------------------
    /// `nodrawers`.
    pub nodrawers: bool,
    /// `devparm`.
    pub devparm: bool,
    /// `testcontrols`.
    pub testcontrols: bool,
    /// `testcontrols_mousespeed`.
    pub testcontrols_mousespeed: i32,
    /// `main_loop_started`.
    pub main_loop_started: bool,
    /// `gamedescription`.
    pub gamedescription: String,
    /// `usergame`.
    pub usergame: bool,
    /// `demosequence`.
    pub demosequence: i32,
    /// `pagetic`.
    pub pagetic: i32,
    /// `pagename`: the lump `D_PageDrawer` caches.
    pub pagename: String,
    /// `wipegamestate` (d_main.c:164): initialised to `GS_DEMOSCREEN`, not to
    /// the `gamestate` BSS zero, so that the first `D_Display` of the title
    /// screen takes the `wipe == false` path.
    pub wipegamestate: i32,
    /// `title`: the lumpnum of `TITLEPIC`.
    pub title: i32,
    /// `bfgedition`.
    pub bfgedition: bool,
    /// `savingsecondary`.
    pub savingsecondary: bool,
    /// `iwadfile`: the path `D_FindIWAD` returned.
    pub iwadfile: String,
    /// `savegamedir`: `M_GetSaveGameDir`'s result.
    pub savegamedir: String,
    /// `modifiedgame`: set by `W_ParseCommandLine`.
    pub modifiedgame: bool,
    /// `singledemo`: quit after playing one demo.
    pub singledemo: bool,

    // ---- D_Display's function statics (d_main.c) ----------------------
    /// `viewactivestate`.
    pub viewactivestate: bool,
    /// `menuactivestate`.
    pub menuactivestate: bool,
    /// `inhelpscreensstate`.
    pub inhelpscreensstate: bool,
    /// `fullscreen`.
    pub fullscreen: bool,
    /// `oldgamestate`: `D_Display`'s function-local static (d_main.c), not the
    /// `g_game.c` global.
    pub oldgamestate: i32,
    /// `borderdrawcount`.
    pub borderdrawcount: i32,

    // ---- r_main.c ------------------------------------------------------
    /// `viewactive`.
    pub viewactive: bool,
    /// `viewheight`.
    pub viewheight: i32,
    /// `viewwidth`.
    pub viewwidth: i32,
    /// `viewwindowx`.
    pub viewwindowx: i32,
    /// `viewwindowy`.
    pub viewwindowy: i32,
    /// `scaledviewwidth`.
    pub scaledviewwidth: i32,
    /// `displayplayer`.
    pub displayplayer: i32,
    /// `viewwindow`: the y lookup `R_InitTextureMapping` builds.
    pub viewwindow: Vec<i32>,
    /// `setblocks`.
    pub setblocks: i32,
    /// `setdetail`.
    pub setdetail: i32,
    /// `setsizeneeded`.
    pub setsizeneeded: bool,
    /// `colormaps`: the lumpnum of `COLORMAP`.
    pub colormaps: i32,

    // ---- m_menu.c / hu_stuff.c -----------------------------------------
    /// `messageToPrint` (m_menu.c).
    pub message_to_print: i32,
    /// `inhelpscreens` (hu_stuff.c).
    pub inhelpscreens: bool,

    // ---- g_game.c -----------------------------------------------------
    /// `oldgamestate` (g_game.c): the global G_Ticker keeps, distinct from
    /// `D_Display`'s function-local static of the same name.
    pub g_ticker_oldgamestate: i32,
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

    /// `g_game.c`'s input state: `gamekeydown`, `mousebuttons`,
    /// `joybuttons`, the joystick axes and the double-click counters.
    pub input: crate::g_game::Input,

    /// `forwardmove[2]` (g_game.c). `D_DoomMain`'s `-turbo` scales these, so
    /// they are mutable state rather than the `g_game::FORWARD_MOVE` const.
    pub forward_move: [i32; 2],
    /// `sidemove[2]` (g_game.c), scaled by `-turbo` as above.
    pub side_move: [i32; 2],

    // ---- m_controls.c -------------------------------------------------
    /// `key_right` .. `key_speed`.
    pub key_right: i32,
    pub key_left: i32,
    pub key_up: i32,
    pub key_down: i32,
    pub key_strafe_left: i32,
    pub key_strafe_right: i32,
    pub key_fire: i32,
    pub key_use: i32,
    pub key_strafe: i32,
    pub key_speed: i32,
    /// `weapon_keys[8]`: `key_weapon1` .. `key_weapon8`.
    pub weapon_keys: [i32; 8],
    /// `dclick_use` (m_misc.c).
    pub dclick_use: bool,
}

/// `gamestate_t` (doomstat.h).
pub const GS_LEVEL: i32 = 0;
pub const GS_INTERMISSION: i32 = 1;
pub const GS_FINALE: i32 = 2;
pub const GS_DEMOSCREEN: i32 = 3;

/// `gameaction_t` (doomstat.h).
pub const GA_NOTHING: i32 = 0;
pub const GA_LOADLEVEL: i32 = 1;
pub const GA_NEWGAME: i32 = 2;
pub const GA_LOADGAME: i32 = 3;
pub const GA_SAVEGAME: i32 = 4;
pub const GA_PLAYDEMO: i32 = 5;
pub const GA_COMPLETED: i32 = 6;
pub const GA_VICTORY: i32 = 7;
pub const GA_WORLDDONE: i32 = 8;
pub const GA_SCREENSHOT: i32 = 9;

/// `playerstate_t` (doomstat.h).
pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

/// A `color` (i_video.c).
#[derive(Default, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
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
            screensaver_mode: false,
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
            drone: false,
            storedemo: false,
            net_client_connected: false,
            ticdata: vec![TicCmdSet::default(); crate::d_loop::BACKUPTICS],
            g_ticker_oldgamestate: 0,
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
            nodrawers: false,
            devparm: false,
            testcontrols: false,
            testcontrols_mousespeed: 0,
            main_loop_started: false,
            gamedescription: String::new(),
            usergame: false,
            demosequence: 0,
            pagetic: 0,
            pagename: String::new(),
            wipegamestate: GS_DEMOSCREEN,
            title: 0,
            bfgedition: false,
            savingsecondary: false,
            iwadfile: String::new(),
            savegamedir: String::new(),
            modifiedgame: false,
            singledemo: false,
            viewactivestate: false,
            menuactivestate: false,
            inhelpscreensstate: false,
            fullscreen: false,
            oldgamestate: -1,
            borderdrawcount: 0,
            viewactive: false,
            viewheight: 0,
            viewwidth: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            scaledviewwidth: 0,
            displayplayer: 0,
            viewwindow: vec![0i32; SCREENHEIGHT],
            setblocks: 10,
            setdetail: 0,
            setsizeneeded: false,
            colormaps: 0,
            message_to_print: 0,
            inhelpscreens: false,
            m_argv: Default::default(),
            m_config: Default::default(),
            d_iwad: Default::default(),
            s_sound: Default::default(),
            m_menu: Default::default(),
            r_data: Render::new(),
            p_setup: Default::default(),
            st_stuff: Default::default(),
            hu_stuff: Default::default(),
            start_time: 0,
            dloop: Default::default(),
            game: Default::default(),
            input: crate::g_game::Input::new(),
            forward_move: crate::g_game::FORWARD_MOVE,
            side_move: crate::g_game::SIDE_MOVE,
            key_right: crate::doomkeys::KEY_RIGHTARROW as i32,
            key_left: crate::doomkeys::KEY_LEFTARROW as i32,
            key_up: crate::doomkeys::KEY_UPARROW as i32,
            key_down: crate::doomkeys::KEY_DOWNARROW as i32,
            key_strafe_left: crate::doomkeys::KEY_STRAFE_L as i32,
            key_strafe_right: crate::doomkeys::KEY_STRAFE_R as i32,
            key_fire: crate::doomkeys::KEY_FIRE as i32,
            key_use: crate::doomkeys::KEY_USE as i32,
            key_strafe: crate::doomkeys::KEY_RALT as i32,
            key_speed: crate::doomkeys::KEY_RSHIFT as i32,
            weapon_keys: [
                b'1' as i32,
                b'2' as i32,
                b'3' as i32,
                b'4' as i32,
                b'5' as i32,
                b'6' as i32,
                b'7' as i32,
                b'8' as i32,
            ],
            dclick_use: false,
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
