//! `doomgeneric.c` and `d_main.c`: the startup sequence, the demo-cycle pages
//! and the frame driver.
//!
//! The C source reaches its globals (`gamemode`, `consoleplayer`, `screenblocks`,
//! ...) as file-scope variables; here they are fields of [`Engine`] or of
//! [`Engine::game`], so each function takes `eng` and assigns through it.
//!
//! Two doomgeneric build settings shape what is ported:
//!
//! * `ORIGCODE` is undefined, so `LoadIwadDeh`, the `-nodeh` and `-dehlump`
//!   blocks and the `numiwadlumps` bookkeeping are absent.
//! * `FEATURE_MULTIPLAYER` is undefined, so there is no `NET_Init`, no
//!   `NET_BindVariables` and no `-dedicated` / `-search` / `-query` /
//!   `-localsearch`.
//!
//! `DEH_printf` is `printf` and `DEH_String(x)` is `(x)`, so every message C
//! prints is reproduced verbatim, and nothing is ever substituted.

use crate::d_iwad::{GameMission, GameMode};
use crate::d_mode::{GameVersion, GAME_VERSIONS, SK_MEDIUM};
use crate::engine::{
    Engine, GA_LOADGAME, GA_NOTHING, GS_DEMOSCREEN, GS_FINALE, GS_INTERMISSION, GS_LEVEL,
    MAXPLAYERS, PST_LIVE, SCREENHEIGHT, SCREENWIDTH, TICRATE,
};
use crate::hu_stuff::{HUSTR_KEYBROWN, HUSTR_KEYGREEN, HUSTR_KEYINDIGO, HUSTR_KEYRED};
use crate::m_config::{
    Location, SnprintfArg, m_apply_platform_defaults, m_bind_base_controls, m_bind_chat_controls,
    m_bind_map_controls, m_bind_menu_controls, m_bind_variable, m_bind_weapon_controls,
    m_get_save_game_dir, m_load_defaults, m_save_defaults, m_set_config_dir, m_set_config_filenames,
    m_snprintf, m_str_to_int, m_string_ends_with,
};
use crate::s_sound::{MUS_DM2TTL, MUS_INTRO};
use crate::z_zone::{PU_CACHE, PU_STATIC};

/// `D_DEVSTR` (d_englsh.h).
const D_DEVSTR: &str = "Development mode ON.\n";

/// `PROGRAM_PREFIX "doom.cfg"` (d_main.c). `concat!` cannot take a `const`
/// path, so the expansion is written out.
const DOOM_CONFIG_NAME: &str = "doomgenericdoom.cfg";

/// `D_AddFile` (d_main.c): load a WAD and report whether it worked.
fn d_add_file(eng: &mut Engine, filename: &str) -> bool {
    println!(" adding {filename}\n");

    eng.wads.add_file(&mut eng.zone, filename).is_ok()
}

/// `myargv[i]`. C indexes without a bounds check and reads whatever follows
/// the array; an empty string stands in for that read.
fn argv_at(eng: &Engine, index: i32) -> String {
    eng.m_argv.myargv.get(index as usize).cloned().unwrap_or_default()
}

/// `logical_gamemission` (doomstat.h): Hacx runs as Doom 2, Chex as Doom 1.
fn logical_gamemission(mission: GameMission) -> GameMission {
    match mission {
        GameMission::PackChex => GameMission::Doom,
        GameMission::PackHacx => GameMission::Doom2,
        other => other,
    }
}

/// `strncasecmp(lumpinfo[i].name, name, 8)`: an 8-byte, case-insensitive
/// compare of a WAD lump name. C's pattern literals are NUL-padded to eight
/// bytes by the compiler, so a shorter pattern only matches a name whose
/// remaining bytes are also NUL.
fn lump_name_is(name: &[u8; 8], want: &str) -> bool {
    let want = want.as_bytes();

    (0..8).all(|i| name[i].eq_ignore_ascii_case(&want.get(i).copied().unwrap_or(0)))
}

/// `SetMissionForPackName` (d_main.c).
fn set_mission_for_pack_name(eng: &mut Engine, pack_name: &str) {
    const PACKS: [(&str, GameMission); 3] = [
        ("doom2", GameMission::Doom2),
        ("tnt", GameMission::PackTnt),
        ("plutonia", GameMission::PackPlut),
    ];

    for (name, mission) in PACKS {
        if pack_name.eq_ignore_ascii_case(name) {
            eng.game.gamemission = mission;
            return;
        }
    }

    println!("Valid mission packs are:\n");

    for (name, _) in PACKS {
        println!("\t{name}\n");
    }

    eng.i_error(&format!("Unknown mission pack name: {pack_name}"));
}

/// `D_IdentifyVersion` (d_main.c).
///
/// The `gamemission == none` branch scans the lump table in load order, which
/// is what distinguishes it from two independent `W_CheckNumForName` probes.
/// The `> 0` comparisons on `E4M1` and `E3M1` are C's, not a typo: a lump at
/// index 0 does not count.
fn d_identify_version(eng: &mut Engine) {
    if eng.game.gamemission == GameMission::None {
        let mut found = false;

        for lump in &eng.wads.lumps {
            if lump_name_is(&lump.name, "MAP01") {
                eng.game.gamemission = GameMission::Doom2;
                found = true;
                break;
            } else if lump_name_is(&lump.name, "E1M1") {
                eng.game.gamemission = GameMission::Doom;
                found = true;
                break;
            }
        }

        if !found {
            eng.i_error("Unknown or invalid IWAD file.");
        }
    }

    if logical_gamemission(eng.game.gamemission) == GameMission::Doom {
        // C's `W_CheckNumForName` takes the upper-cased name, so the probe
        // strings are lower case here to match the port's `Wads` API.
        if eng.wads.check_num_for_name(&eng.zone, b"e4m1") > 0 {
            eng.game.gamemode = GameMode::Retail;
        } else if eng.wads.check_num_for_name(&eng.zone, b"e3m1") > 0 {
            eng.game.gamemode = GameMode::Registered;
        } else {
            eng.game.gamemode = GameMode::Shareware;
        }
    } else {
        eng.game.gamemode = GameMode::Commercial;

        let p = eng.m_argv.m_check_parm_with_args("-pack", 1);

        if p > 0 {
            set_mission_for_pack_name(eng, &argv_at(eng, p + 1));
        }
    }
}

/// `InitGameVersion` (d_main.c).
fn init_game_version(eng: &mut Engine) {
    let p = eng.m_argv.m_check_parm_with_args("-gameversion", 1);

    if p != 0 {
        let requested = argv_at(eng, p + 1);
        let mut matched = false;

        for entry in GAME_VERSIONS {
            if requested == entry.cmdline {
                eng.game.gameversion = entry.version as i32;
                matched = true;
                break;
            }
        }

        if !matched {
            println!("Supported game versions:\n");

            for entry in GAME_VERSIONS {
                println!("\t{} ({})\n", entry.cmdline, entry.name);
            }

            eng.i_error(&format!("Unknown game version '{requested}'"));
        }
    } else {
        // Determine automatically.
        if eng.game.gamemission == GameMission::PackChex {
            eng.game.gameversion = GameVersion::ExeChex as i32;
        } else if eng.game.gamemission == GameMission::PackHacx {
            eng.game.gameversion = GameVersion::ExeHacx as i32;
        } else if eng.game.gamemode == GameMode::Shareware
            || eng.game.gamemode == GameMode::Registered
        {
            eng.game.gameversion = GameVersion::ExeDoom19 as i32;
        } else if eng.game.gamemode == GameMode::Retail {
            eng.game.gameversion = GameVersion::ExeUltimate as i32;
        } else if eng.game.gamemode == GameMode::Commercial {
            if eng.game.gamemission == GameMission::Doom2 {
                eng.game.gameversion = GameVersion::ExeDoom19 as i32;
            } else {
                // Final Doom: tnt or plutonia. Defaults to emulating the
                // first Final Doom executable, which has the crash in the
                // demo loop.
                eng.game.gameversion = GameVersion::ExeFinal as i32;
            }
        }
    }

    // The original exe does not support retail - 4th episode not supported.
    if eng.game.gameversion < GameVersion::ExeUltimate as i32
        && eng.game.gamemode == GameMode::Retail
    {
        eng.game.gamemode = GameMode::Registered;
    }

    // EXEs prior to the Final Doom exes do not support Final Doom.
    if eng.game.gameversion < GameVersion::ExeFinal as i32
        && eng.game.gamemode == GameMode::Commercial
        && (eng.game.gamemission == GameMission::PackTnt
            || eng.game.gamemission == GameMission::PackPlut)
    {
        eng.game.gamemission = GameMission::Doom2;
    }
}

/// `PrintGameVersion` (d_main.c).
fn print_game_version(eng: &Engine) {
    for entry in GAME_VERSIONS {
        if entry.version as i32 == eng.game.gameversion {
            println!(
                "Emulating the behavior of the '{}' executable.\n",
                entry.name
            );
            break;
        }
    }
}

/// `PrintDehackedBanners` (d_main.c).
///
/// Every banner is printed only when a Dehacked patch replaced it, and
/// `DEH_String` is the identity in this build, so nothing is ever printed.
/// `copyright_banners[]` is therefore omitted rather than ported.
fn print_dehacked_banners(_eng: &Engine) {}

/// `D_SetGameDescription` (d_main.c).
///
/// `GetGameName` is the identity here, so the literals are assigned directly.
fn d_set_game_description(eng: &mut Engine) {
    let is_freedoom = eng.wads.check_num_for_name(&eng.zone, b"freedoom") >= 0;
    let is_freedm = eng.wads.check_num_for_name(&eng.zone, b"freedm") >= 0;

    eng.gamedescription = "Unknown".to_string();

    if logical_gamemission(eng.game.gamemission) == GameMission::Doom {
        // Doom 1.  But which version?
        if is_freedoom {
            eng.gamedescription = "Freedoom: Phase 1".to_string();
        } else if eng.game.gamemode == GameMode::Retail {
            eng.gamedescription = "The Ultimate DOOM".to_string();
        } else if eng.game.gamemode == GameMode::Registered {
            eng.gamedescription = "DOOM Registered".to_string();
        } else if eng.game.gamemode == GameMode::Shareware {
            eng.gamedescription = "DOOM Shareware".to_string();
        }
    } else {
        // Doom 2 of some kind.  But which mission?
        if is_freedoom {
            if is_freedm {
                eng.gamedescription = "FreeDM".to_string();
            } else {
                eng.gamedescription = "Freedoom: Phase 2".to_string();
            }
        } else if logical_gamemission(eng.game.gamemission) == GameMission::Doom2 {
            eng.gamedescription = "DOOM 2: Hell on Earth".to_string();
        } else if logical_gamemission(eng.game.gamemission) == GameMission::PackPlut {
            eng.gamedescription = "DOOM 2: Plutonia Experiment".to_string();
        } else if logical_gamemission(eng.game.gamemission) == GameMission::PackTnt {
            eng.gamedescription = "DOOM 2: TNT - Evilution".to_string();
        }
    }
}

/// `D_BindVariables` (d_main.c).
fn d_bind_variables(eng: &mut Engine) {
    m_apply_platform_defaults();
    crate::i_video::i_bind_video_variables(eng);
    crate::i_system::i_bind_joystick_variables(eng);
    crate::s_sound::i_bind_sound_variables(eng);

    m_bind_base_controls(eng);
    m_bind_weapon_controls(eng);
    m_bind_map_controls(eng);
    m_bind_menu_controls(eng);
    m_bind_chat_controls(eng, MAXPLAYERS as u32);

    eng.m_config.key_multi_msgplayer[0] = HUSTR_KEYGREEN;
    eng.m_config.key_multi_msgplayer[1] = HUSTR_KEYINDIGO;
    eng.m_config.key_multi_msgplayer[2] = HUSTR_KEYBROWN;
    eng.m_config.key_multi_msgplayer[3] = HUSTR_KEYRED;

    m_bind_variable(eng, "mouse_sensitivity", Location::MouseSensitivity);
    m_bind_variable(eng, "sfx_volume", Location::SfxVolume);
    m_bind_variable(eng, "music_volume", Location::MusicVolume);
    m_bind_variable(eng, "show_messages", Location::ShowMessages);
    m_bind_variable(eng, "screenblocks", Location::Screenblocks);
    m_bind_variable(eng, "detaillevel", Location::Detaillevel);
    m_bind_variable(eng, "snd_channels", Location::SndChannels);
    m_bind_variable(eng, "vanilla_savegame_limit", Location::VanillaSavegameLimit);
    m_bind_variable(eng, "vanilla_demo_limit", Location::VanillaDemoLimit);
    m_bind_variable(eng, "show_endoom", Location::ShowEndoom);

    // Multiplayer chat macros.
    for i in 0..10 {
        let mut buf = [0u8; 12];
        let written = m_snprintf(&mut buf, "chatmacro%i", &[SnprintfArg::Int(i as i32)]);
        let name = String::from_utf8_lossy(&buf[..written.max(0) as usize]).into_owned();
        m_bind_variable(eng, &name, Location::ChatMacro(i as usize));
    }
}

/// `D_GrabMouseCallback` (d_main.c): whether the mouse pointer is grabbed.
fn d_grab_mouse_callback(eng: &mut Engine) -> bool {
    if eng.drone {
        return false;
    }

    if eng.menuactive || eng.paused {
        return false;
    }

    eng.gamestate == GS_LEVEL && !eng.game.demoplayback && !eng.game.advancedemo
}

/// `(atexit_func_t) G_CheckDemoStatus` (d_main.c). C casts away the `boolean`
/// return; this wrapper does the same so it satisfies [`ExitFunc`].
fn check_demo_status_atexit(eng: &mut Engine) {
    crate::g_game::g_check_demo_status(eng);
}

/// `D_Endoom` (d_main.c): the function registered to draw ENDOOM on exit.
fn d_endoom(eng: &mut Engine) {
    if eng.m_config.show_endoom == 0
        || !eng.main_loop_started
        || eng.screensaver_mode
        || eng.m_argv.m_check_parm("-testcontrols") > 0
    {
        return;
    }

    let block = eng.wads.cache_lump_name(&mut eng.zone, b"endoom", PU_STATIC);
    let endoom = eng.zone.block_data(block).to_vec();

    crate::i_endoom::i_endoom(&endoom);

    std::process::exit(0);
}

/// `D_PageTicker` (d_main.c): time the demo-cycle pages.
pub fn d_page_ticker(eng: &mut Engine) {
    eng.pagetic -= 1;

    if eng.pagetic < 0 {
        d_advance_demo(eng);
    }
}

/// `D_AdvanceDemo` (d_main.c): called after each demo or intro demosequence
/// finishes.
pub fn d_advance_demo(eng: &mut Engine) {
    eng.game.advancedemo = true;
}

/// `D_ProcessEvents` (d_main.c): dispatch the queued input events.
pub fn d_process_events(eng: &mut Engine) {
    // If storing a demo, do not accept input.
    if eng.storedemo {
        return;
    }

    while let Some(ev) = eng.events.pop_event() {
        if crate::m_menu::m_responder(eng, &ev) {
            continue; // menu ate the event
        }

        crate::g_game::g_responder(eng, &ev);
    }
}

/// `D_PageDrawer` (d_main.c).
fn d_page_drawer(eng: &mut Engine) {
    let block = eng
        .wads
        .cache_lump_name(&mut eng.zone, eng.pagename.to_uppercase().as_bytes(), PU_CACHE);


    crate::v_video::v_draw_patch(eng, 0, 0, block);
}

/// `D_DoAdvanceDemo` (d_main.c): cycle through the demo sequences.
pub fn d_do_advance_demo(eng: &mut Engine) {
    let console = eng.game.consoleplayer;

    if let Some(player) = eng.game.players.get_mut(console as usize) {
        player.playerstate = PST_LIVE;
    }

    eng.game.advancedemo = false;
    eng.usergame = false;
    eng.paused = false;
    eng.gameaction = GA_NOTHING;

    let commercial = eng.game.gamemode == GameMode::Commercial;
    let mod_by = if eng.game.gameversion == GameVersion::ExeUltimate as i32
        || eng.game.gameversion == GameVersion::ExeFinal as i32
    {
        7
    } else {
        6
    };

    eng.demosequence = (eng.demosequence + 1) % mod_by;

    match eng.demosequence {
        0 => {
            eng.pagetic = if commercial {
                (TICRATE * 11) as i32
            } else {
                170
            };
            eng.gamestate = GS_DEMOSCREEN;
            eng.pagename = "TITLEPIC".to_string();

            if commercial {
                crate::s_sound::s_start_music(eng, MUS_DM2TTL);
            } else {
                crate::s_sound::s_start_music(eng, MUS_INTRO);
            }
        }
        1 => crate::g_game::g_deferred_play_demo(eng, "demo1"),
        2 => {
            eng.pagetic = 200;
            eng.gamestate = GS_DEMOSCREEN;
            eng.pagename = "CREDIT".to_string();
        }
        3 => crate::g_game::g_deferred_play_demo(eng, "demo2"),
        4 => {
            eng.gamestate = GS_DEMOSCREEN;

            if commercial {
                eng.pagetic = (TICRATE * 11) as i32;
                eng.pagename = "TITLEPIC".to_string();
                crate::s_sound::s_start_music(eng, MUS_DM2TTL);
            } else {
                eng.pagetic = 200;

                if eng.game.gamemode == GameMode::Retail {
                    eng.pagename = "CREDIT".to_string();
                } else {
                    eng.pagename = "HELP2".to_string();
                }
            }
        }
        5 => crate::g_game::g_deferred_play_demo(eng, "demo3"),
        // THE DEFINITIVE DOOM Special Edition demo.
        6 => crate::g_game::g_deferred_play_demo(eng, "demo4"),
        _ => {}
    }

    // The Doom 3: BFG Edition version of doom2.wad does not have a TITLEPIC
    // lump. Use INTERPIC instead as a workaround.
    if eng.bfgedition
        && eng.pagename.eq_ignore_ascii_case("TITLEPIC")
        && eng.wads.check_num_for_name(&eng.zone, b"titlepic") < 0
    {
        eng.pagename = "INTERPIC".to_string();
    }
}

/// `D_StartTitle` (d_main.c): start up the intro loop.
fn d_start_title(eng: &mut Engine) {
    eng.gameaction = GA_NOTHING;
    eng.demosequence = -1;
    d_advance_demo(eng);
}

/// `D_Display` (d_main.c): draw one frame.
fn d_display(eng: &mut Engine) {
    if eng.nodrawers {
        return; // for comparative timing / profiling
    }

    let mut redrawsbar = false;

    // change the view size if needed
    if eng.setsizeneeded {
        crate::r_main::r_execute_set_view_size(eng);
        eng.oldgamestate = -1; // force background redraw
        eng.borderdrawcount = 3;
    }

    // save the current screen if about to wipe
    let wipe = eng.gamestate != eng.wipegamestate;

    if wipe {
        crate::f_wipe::wipe_start_screen(eng, 0, 0, SCREENWIDTH as i32, SCREENHEIGHT as i32);
    }

    if eng.gamestate == GS_LEVEL && eng.gametic != 0 {
        crate::hu_stuff::hu_erase(eng);
    }

    // do buffered drawing
    match eng.gamestate {
        GS_LEVEL => {
            if eng.gametic == 0 {
                // `break` out of the switch.
            } else {
                if eng.automapactive {
                    crate::am_map::am_drawer(eng);
                }

                if wipe || (eng.viewheight != 200 && eng.fullscreen) {
                    redrawsbar = true;
                }

                if eng.inhelpscreensstate && !eng.inhelpscreens {
                    redrawsbar = true; // just put away the help screen
                }

                crate::st_stuff::st_drawer(eng, eng.viewheight == 200, redrawsbar);
                eng.fullscreen = eng.viewheight == 200;
            }
        }
        GS_INTERMISSION => crate::wi_stuff::wi_drawer(eng),
        GS_FINALE => crate::f_finale::f_drawer(eng),
        GS_DEMOSCREEN => d_page_drawer(eng),
        _ => {}
    }

    // draw buffered stuff to screen
    crate::i_video::i_update_no_blit(eng);

    // draw the view directly
    if eng.gamestate == GS_LEVEL && !eng.automapactive && eng.gametic != 0 {
        let player = eng.game.players[eng.displayplayer as usize].clone();
        crate::r_main::r_render_player_view(eng, &player);
    }

    if eng.gamestate == GS_LEVEL && eng.gametic != 0 {
        crate::hu_stuff::hu_drawer(eng);
    }

    // clean up border stuff
    if eng.gamestate != eng.oldgamestate && eng.gamestate != GS_LEVEL {
        let block = eng.wads.cache_lump_name(&mut eng.zone, b"playpal", PU_CACHE);
        let palette = eng.zone.block_data(block).to_vec();
        crate::i_video::i_set_palette(eng, &palette);
    }

    // see if the border needs to be initially drawn
    if eng.gamestate == GS_LEVEL && eng.oldgamestate != GS_LEVEL {
        eng.viewactivestate = false; // view was not active
        crate::r_main::r_fill_back_screen(eng); // draw the pattern into the back screen
    }

    // see if the border needs to be updated to the screen
    if eng.gamestate == GS_LEVEL && !eng.automapactive && eng.scaledviewwidth != 320 {
        if eng.menuactive || eng.menuactivestate || !eng.viewactivestate {
            eng.borderdrawcount = 3;
        }

        if eng.borderdrawcount != 0 {
            crate::r_main::r_draw_view_border(eng); // erase old menu stuff
            eng.borderdrawcount -= 1;
        }
    }

    if eng.testcontrols {
        // Box showing current mouse speed.
        crate::v_video::v_draw_mouse_speed_box(eng, eng.testcontrols_mousespeed);
    }

    eng.menuactivestate = eng.menuactive;
    eng.viewactivestate = eng.viewactive;
    eng.inhelpscreensstate = eng.inhelpscreens;
    eng.oldgamestate = eng.gamestate;
    eng.wipegamestate = eng.gamestate;

    // draw pause pic
    if eng.paused {
        let y = if eng.automapactive { 4 } else { eng.viewwindowy + 4 };
        let block = eng
            .wads
            .cache_lump_name(&mut eng.zone, b"m_pause", PU_CACHE);
        crate::v_video::v_draw_patch_direct(
            eng,
            eng.viewwindowx + (eng.scaledviewwidth - 68) / 2,
            y,
            block,
        );
    }

    // menus go directly to the screen
    crate::m_menu::m_drawer(eng); // menu is drawn even on top of everything
    crate::d_loop::net_update(eng); // send out any new accumulation

    // normal update
    if !wipe {
        crate::i_video::i_finish_update(eng); // page flip or blit buffer
        return;
    }

    // wipe update
    crate::f_wipe::wipe_end_screen(eng, 0, 0, SCREENWIDTH as i32, SCREENHEIGHT as i32);

    let mut wipestart = eng.i_get_time() - 1;
    let mut nowtime;
    let mut tics;

    loop {
        loop {
            nowtime = eng.i_get_time();
            tics = nowtime - wipestart;
            eng.i_sleep(1);

            if tics <= 0 {
                continue;
            }

            break;
        }

        wipestart = nowtime;

        let done = crate::f_wipe::wipe_screen_wipe(
            eng,
            crate::f_wipe::WIPE_MELT,
            0,
            0,
            SCREENWIDTH as i32,
            SCREENHEIGHT as i32,
            tics,
        );

        crate::i_video::i_update_no_blit(eng);
        crate::m_menu::m_drawer(eng); // menu is drawn even on top of wipes
        crate::i_video::i_finish_update(eng); // page flip or blit buffer

        if done {
            break;
        }
    }
}

/// `doomgeneric_Tick` (d_main.c): one frame's worth of work.
pub fn doomgeneric_tick(eng: &mut Engine) {
    crate::i_video::i_start_frame(eng);
    crate::d_loop::try_run_tics(eng);

    let listener = eng.game.players[eng.game.consoleplayer as usize].mo;
    crate::s_sound::s_update_sounds(eng, listener);

    if eng.screenvisible {
        d_display(eng);
    }
}

/// `D_DoomLoop` (d_main.c): one iteration of the main loop. The harness calls
/// this once per frame, which is what C's `D_DoomMain` tail does as well.
fn d_doom_loop(eng: &mut Engine) {
    if eng.bfgedition {
        println!("WARNING: BFG Edition detected. Some features may not work.\n");
    }

    if eng.game.demorecording {
        crate::g_game::g_begin_recording(eng);
    }

    eng.main_loop_started = true;
    crate::d_loop::try_run_tics(eng);
    let gamedescription = eng.gamedescription.clone();
    crate::i_video::i_set_window_title(eng, &gamedescription);
    crate::i_video::i_graphics_check_command_line(eng);
    crate::i_video::i_set_grab_mouse_callback(eng, d_grab_mouse_callback);
    crate::i_video::i_init_graphics(eng);
    crate::i_video::i_enable_loading_disk(eng);
    crate::v_video::v_restore_buffer(eng);
    crate::r_main::r_execute_set_view_size(eng);
    crate::d_loop::d_start_game_loop(eng);

    if eng.testcontrols {
        eng.wipegamestate = eng.gamestate;
    }

    doomgeneric_tick(eng);
}

/// `M_StringCopy(dest, src, len)`: copy up to `len - 1` bytes of `src` into
/// the fixed-size `dest` and NUL-terminate.
fn m_string_copy(dest: &mut [u8], src: &str) {
    let n = src.len().min(dest.len() - 1);
    dest[..n].copy_from_slice(&src.as_bytes()[..n]);
    dest[n] = 0;
}

/// A WAD lump name is already NUL-padded to eight bytes, so copying it with
/// `M_StringCopy` is a plain copy.
fn lump_name_to_string(name: &[u8]) -> String {
    let n = name
        .iter()
        .take_while(|&&b| b != 0)
        .count()
        .min(name.len());

    String::from_utf8_lossy(&name[..n]).into_owned()
}

/// `myargv[i][0]`: the first character of an argument, or 0 if it is empty.
fn argv_first_char(eng: &Engine, index: i32) -> i32 {
    argv_at(eng, index).as_bytes().first().copied().unwrap_or(0) as i32
}

/// `D_DoomMain` (d_main.c).
pub fn d_doom_main(eng: &mut Engine) {
    eng.i_at_exit(d_endoom, false);
    crate::i_system::i_print_banner(crate::d_mode::PACKAGE_STRING);

    println!("Z_Init: Init zone memory allocation daemon. \n");
    eng.zone.z_init();

    let nomonsters = eng.m_argv.m_check_parm("-nomonsters");
    let respawnparm = eng.m_argv.m_check_parm("-respawn");
    let fastparm = eng.m_argv.m_check_parm("-fast");
    let devparm = eng.m_argv.m_check_parm("-devparm");

    eng.game.nomonsters = nomonsters != 0;
    eng.game.respawnparm = respawnparm != 0;
    eng.game.fastparm = fastparm != 0;
    eng.devparm = devparm != 0;

    crate::i_system::i_display_fps_dots(eng, eng.devparm);

    if eng.m_argv.m_check_parm("-deathmatch") != 0 {
        eng.game.deathmatch = true;
    }

    if eng.m_argv.m_check_parm("-altdeath") != 0 {
        eng.game.deathmatch = true;
    }

    if eng.devparm {
        println!("{D_DEVSTR}");
    }

    // Auto-detect the configuration dir. The `-cdrom` branch is `#ifdef
    // _WIN32`, so it does not exist in this build.
    m_set_config_dir(eng, None);

    // Turbo mode. The player's speed is multiplied by x%.
    let p = eng.m_argv.m_check_parm("-turbo");

    if p != 0 {
        let mut scale = 200;

        if p < eng.m_argv.myargc - 1 {
            scale = m_str_to_int(&argv_at(eng, p + 1)).unwrap_or(0);
        }

        if scale < 10 {
            scale = 10;
        }

        if scale > 400 {
            scale = 400;
        }

        println!("turbo scale: {scale}%\n");

        for i in 0..2 {
            eng.forward_move[i] = eng.forward_move[i] * scale / 100;
            eng.side_move[i] = eng.side_move[i] * scale / 100;
        }
    }

    println!("V_Init: allocate screens.\n");
    crate::v_video::v_init(eng);

    // Load configuration files before initialising other subsystems.
    println!("M_LoadDefaults: Load system defaults.\n");
    m_set_config_filenames(eng, "default.cfg", DOOM_CONFIG_NAME);
    d_bind_variables(eng);
    m_load_defaults(eng);

    // Save configuration at exit.
    eng.i_at_exit(m_save_defaults, false);

    // Find main IWAD file and load it.
    let mut mission = eng.game.gamemission;
    let found = crate::d_iwad::d_find_iwad(eng, crate::d_iwad::IWAD_MASK_DOOM, &mut mission);
    eng.game.gamemission = mission;

    let iwadfile = match found {
        Some(file) => file,
        None => eng.i_error(
            "Game mode indeterminate.  No IWAD file was found.  Try\n\
             specifying one with the '-iwad' command line parameter.\n",
        ),
    };

    eng.modifiedgame = false;

    println!("W_Init: Init WADfiles.\n");

    let iwadfile_arg = iwadfile.clone();
    d_add_file(eng, &iwadfile_arg);
    eng.iwadfile = iwadfile;

    // The literal `doom` is what C passes, not the detected mission.
    crate::w_wad::w_check_correct_iwad(eng, GameMission::Doom);

    // Now that we've loaded the IWAD, we can figure out what gamemission
    // we're playing and which version of Vanilla Doom we need to emulate.
    d_identify_version(eng);
    init_game_version(eng);

    // Doom 3: BFG Edition includes modified versions of the classic IWADs
    // which can be identified by an additional DMENUPIC lump. This check
    // happens before PWADs are loaded, which could contain that name.
    if eng.wads.check_num_for_name(&eng.zone, b"dmenupic") >= 0 {
        println!("BFG Edition: Using workarounds as needed.\n");
        eng.bfgedition = true;
    }

    // Load PWAD files.
    eng.modifiedgame = crate::w_main::w_parse_command_line(eng);

    let p = eng.m_argv.m_check_parm_with_args("-playdemo", 1);
    let p = if p == 0 {
        eng.m_argv.m_check_parm_with_args("-timedemo", 1)
    } else {
        p
    };

    let mut demolumpname = [0u8; 9];

    if p != 0 {
        // With Vanilla you have to specify the file without extension, but
        // make that optional.
        let requested = argv_at(eng, p + 1);
        let file = if m_string_ends_with(&requested, ".lmp") {
            requested.clone()
        } else {
            format!("{requested}.lmp")
        };

        let file_arg = file.clone();

        if d_add_file(eng, &file_arg) {
            let last = eng.wads.lumps.len() - 1;
            m_string_copy(&mut demolumpname, &lump_name_to_string(&eng.wads.lumps[last].name));
        } else {
            // If the file failed to load, still continue trying to play the
            // demo in the same way as Vanilla Doom. This makes tricks like
            // "-playdemo demo1" possible.
            m_string_copy(&mut demolumpname, &requested);
        }

        println!("Playing demo {}.\n", file);
    }

    eng.i_at_exit(check_demo_status_atexit, true);

    // Generate the WAD hash table. Speed things up a bit.
    eng.wads.generate_hash_table(&mut eng.zone);

    // Set the gamedescription string. This is only possible now that we've
    // finished loading Dehacked patches.
    d_set_game_description(eng);

    eng.savegamedir =
        m_get_save_game_dir(eng, crate::d_iwad::d_save_game_iwad_name(eng.game.gamemission));

    // Check for -file in shareware.
    if eng.modifiedgame {
        // These are the lumps that will be checked in the IWAD; if any one is
        // not present, execution is aborted. Note the duplicated "e3m3" and
        // the missing "e3m2", which are in the C source and are reproduced
        // here verbatim.
        const NAMES: [&[u8; 8]; 23] = [
            b"e2m1\0\0\0\0", b"e2m2\0\0\0\0", b"e2m3\0\0\0\0", b"e2m4\0\0\0\0",
            b"e2m5\0\0\0\0", b"e2m6\0\0\0\0", b"e2m7\0\0\0\0", b"e2m8\0\0\0\0",
            b"e2m9\0\0\0\0", b"e3m1\0\0\0\0", b"e3m3\0\0\0\0", b"e3m3\0\0\0\0",
            b"e3m4\0\0\0\0", b"e3m5\0\0\0\0", b"e3m6\0\0\0\0", b"e3m7\0\0\0\0",
            b"e3m8\0\0\0\0", b"e3m9\0\0\0\0", b"dphoof\0\0", b"bfgga0\0\0",
            b"heada1\0\0", b"cybra1\0\0", b"spida1d1",
        ];

        if eng.game.gamemode == GameMode::Shareware {
            eng.i_error("\nYou cannot -file with the shareware version. Register!");
        }

        // Check for a fake IWAD with the right name, but without all the
        // lumps of the registered version.
        if eng.game.gamemode == GameMode::Registered {
            for name in NAMES {
                if eng.wads.check_num_for_name(&eng.zone, name) < 0 {
                    eng.i_error("\nThis is not the registered version.");
                }
            }
        }
    }

    if eng.wads.check_num_for_name(&eng.zone, b"ss_start") >= 0
        || eng.wads.check_num_for_name(&eng.zone, b"ff_end") >= 0
    {
        crate::i_system::i_print_divider();

        println!(
            " WARNING: The loaded WAD file contains modified sprites or\n\
             floor textures.  You may want to use the '-merge' command\n\
             line option instead of '-file'.\n"
        );
    }

    crate::i_system::i_print_startup_banner(&eng.gamedescription);
    print_dehacked_banners(eng);

    // Freedoom's IWADs are Boom-compatible, which means they usually don't
    // work in Vanilla (though FreeDM is okay).
    if eng.wads.check_num_for_name(&eng.zone, b"freedoom") >= 0
        && eng.wads.check_num_for_name(&eng.zone, b"freedm") < 0
    {
        println!(
            " WARNING: You are playing using one of the Freedoom IWAD\n\
             files, which might not work in this port. See this page\n\
             for more information on how to play using Freedoom:\n\
             \x20  http://www.chocolate-doom.org/wiki/index.php/Freedoom\n"
        );
        crate::i_system::i_print_divider();
    }

    println!("I_Init: Setting up machine state.\n");
    crate::i_system::i_check_is_screensaver(eng);
    crate::i_system::i_init_timer(eng);
    crate::i_system::i_init_joystick(eng);
    crate::s_sound::i_init_sound(eng, true);
    crate::s_sound::i_init_music(eng);

    // Initial netgame startup. Connect to server etc.
    crate::d_net::d_connect_net_game(eng);

    // get skill / episode / map from parms
    eng.game.startskill = SK_MEDIUM;
    eng.game.startepisode = 1;
    eng.game.startmap = 1;
    eng.game.autostart = false;

    let p = eng.m_argv.m_check_parm_with_args("-skill", 1);

    if p != 0 {
        eng.game.startskill = argv_first_char(eng, p + 1) - 1;
        eng.game.autostart = true;
    }

    let p = eng.m_argv.m_check_parm_with_args("-episode", 1);

    if p != 0 {
        eng.game.startepisode = argv_first_char(eng, p + 1) - 0x30;
        eng.game.startmap = 1;
        eng.game.autostart = true;
    }

    let p = eng.m_argv.m_check_parm_with_args("-timer", 1);

    if p != 0 {
        eng.game.timelimit = m_str_to_int(&argv_at(eng, p + 1)).unwrap_or(0);
    }

    let p = eng.m_argv.m_check_parm("-avg");

    if p != 0 {
        eng.game.timelimit = 20;
    }

    let p = eng.m_argv.m_check_parm_with_args("-warp", 1);

    if p != 0 {
        if eng.game.gamemode == GameMode::Commercial {
            eng.game.startmap = m_str_to_int(&argv_at(eng, p + 1)).unwrap_or(0);
        } else {
            eng.game.startepisode = argv_first_char(eng, p + 1) - 0x30;

            if p + 2 < eng.m_argv.myargc {
                eng.game.startmap = argv_first_char(eng, p + 2) - 0x30;
            } else {
                eng.game.startmap = 1;
            }
        }

        eng.game.autostart = true;
    }

    let p = eng.m_argv.m_check_parm("-testcontrols");

    if p != 0 {
        eng.game.startepisode = 1;
        eng.game.startmap = 1;
        eng.game.autostart = true;
        eng.testcontrols = true;
    }

    let p = eng.m_argv.m_check_parm_with_args("-loadgame", 1);

    if p != 0 {
        eng.game.startloadgame = m_str_to_int(&argv_at(eng, p + 1)).unwrap_or(0);
    } else {
        // Not loading a game.
        eng.game.startloadgame = -1;
    }

    crate::m_menu::m_init(eng);

    println!("R_Init: Init DOOM refresh daemon - ");
    crate::r_main::r_init(eng);
    println!("\nP_Init: Init refresh daemon.\n");
    crate::p_setup::p_init(eng);

    crate::s_sound::s_init(eng, eng.m_config.sfx_volume * 8, eng.m_config.music_volume * 8);

    crate::d_net::d_check_net_game(eng);

    print_game_version(eng);

    crate::hu_stuff::hu_init(eng);
    crate::st_stuff::st_init(eng);

    if eng.game.gamemode == GameMode::Commercial
        && eng.wads.check_num_for_name(&eng.zone, b"map01") < 0
    {
        eng.storedemo = true;
    }

    let p = eng.m_argv.m_check_parm_with_args("-statdump", 1);

    if p != 0 {
        eng.i_at_exit(crate::statdump::stat_dump, true);
        println!("External statistics registered.\n");
    }

    let p = eng.m_argv.m_check_parm_with_args("-record", 1);

    if p != 0 {
        crate::g_game::g_record_demo(eng, &argv_at(eng, p + 1));
        eng.game.autostart = true;
    }

    let p = eng.m_argv.m_check_parm_with_args("-playdemo", 1);

    if p != 0 {
        eng.singledemo = true;
        crate::g_game::g_deferred_play_demo(eng, &lump_name_to_string(&demolumpname));
        d_doom_loop(eng);
        return;
    }

    let p = eng.m_argv.m_check_parm_with_args("-timedemo", 1);

    if p != 0 {
        crate::g_game::g_time_demo(eng, &lump_name_to_string(&demolumpname));
        d_doom_loop(eng);
        return;
    }

    if eng.game.startloadgame >= 0 {
        let _ = crate::p_saveg::p_save_game_file(eng, eng.game.startloadgame);
        crate::g_game::g_load_game(eng, eng.game.startloadgame);
    }

    if eng.gameaction != GA_LOADGAME {
        if eng.game.autostart || eng.game.netgame {
            crate::g_game::g_init_new(
                eng,
                eng.game.startskill,
                eng.game.startepisode,
                eng.game.startmap,
            );
        } else {
            d_start_title(eng);
        }
    }

    d_doom_loop(eng);
}

/// `doomgeneric_Create` (doomgeneric.c): parse the command line, allocate the
/// frame buffer, `DG_Init`, `D_DoomMain`.
///
/// C's `DG_ScreenBuffer = malloc(RESX * RESY * 4)` is [`Engine::frame_pixels`],
/// which [`Engine::new`] has already allocated, and `DG_Init` is empty in the
/// harness, so neither has anything to do here.
pub fn doomgeneric_create(eng: &mut Engine, argv: &[String]) {
    eng.m_argv.myargc = argv.len() as i32;
    eng.m_argv.myargv = argv.to_vec();
    eng.m_argv.m_find_response_file();

    d_doom_main(eng);
}