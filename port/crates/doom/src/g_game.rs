//! The game controller (g_game.c).

use crate::engine::Engine;
use crate::engine::MAXPLAYERS;

/// `player_t` (d_player.h), in the C field order: the harness hashes these
/// fields one after another, so the order is part of the contract. Pointers
/// become zone block indices; `0` is NULL.
#[derive(Default, Clone)]
pub struct Player {
    /// `mo`.
    pub mo: u32,
    /// `playerstate`: `PST_LIVE`, `PST_DEAD`, `PST_REBORN`.
    pub playerstate: i32,
    pub viewz: i32,
    pub viewheight: i32,
    pub deltaviewheight: i32,
    pub bob: i32,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
    pub cards: [bool; NUMCARDS],
    pub backpack: bool,
    pub frags: [i32; MAXPLAYERS],
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [bool; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO],
    pub maxammo: [i32; NUMAMMO],
    pub attackdown: i32,
    pub usedown: i32,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: String,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: u32,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub didsecret: bool,
    pub tics: i32,
    pub sprayangles: [i32; 2],
    pub pos: [i32; 3],
    pub angles: [i32; 2],
    pub rollang: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub reactiontime: i32,
    pub champlak: i32,
    /// `cmd`: the ticcmd this player is running this tic.
    pub cmd: crate::d_loop::TicCmd,
}

/// `NUMPOWERS` (doomdef.h).
pub const NUMPOWERS: usize = 6;
/// `NUMCARDS` (doomdef.h).
pub const NUMCARDS: usize = 6;
/// `NUMWEAPONS` (doomdef.h), `wp_nochange` included.
pub const NUMWEAPONS: usize = 9;
/// `NUMAMMO` (doomdef.h), `am_noammo` included.
pub const NUMAMMO: usize = 4;

/// `G_SaveGame`.
pub fn g_save_game(_eng: &mut Engine, _slot: i32, _desc: &str) {
    unimplemented!("G_SaveGame")
}

/// `G_DoSaveGame`.
pub fn g_do_save_game(eng: &mut Engine) {
    let desc = [0u8; 16];
    let slot = eng.game.save_game_slot;
    g_save_game(eng, slot, std::str::from_utf8(&desc).unwrap_or_default());
}

/// `G_LoadGame`.
pub fn g_load_game(_eng: &mut Engine, _slot: i32) {
    unimplemented!("G_LoadGame")
}

/// `G_DoLoadGame`.
pub fn g_do_load_game(eng: &mut Engine) {
    g_load_game(eng, eng.game.save_game_slot);
}

/// `G_ExitLevel`.
pub fn g_exit_level(_eng: &mut Engine) {
    unimplemented!("G_ExitLevel")
}

/// `G_Ticker`.
pub fn g_ticker(eng: &mut Engine) {
    // do player reborns if needed
    for i in 0..MAXPLAYERS {
        if eng.game.playeringame[i] && eng.game.players[i].playerstate == crate::engine::PST_REBORN {
            g_do_reborn(eng, i);
        }
    }

    // do things to change the game state
    while eng.gameaction != crate::engine::GA_NOTHING {
        match eng.gameaction {
            crate::engine::GA_LOADLEVEL => g_do_load_level(eng),
            crate::engine::GA_NEWGAME => g_do_new_game(eng),
            crate::engine::GA_LOADGAME => g_do_load_game(eng),
            crate::engine::GA_SAVEGAME => g_do_save_game(eng),
            crate::engine::GA_PLAYDEMO => g_do_play_demo(eng),
            crate::engine::GA_COMPLETED => g_do_completed(eng),
            crate::engine::GA_VICTORY => f_start_finale(eng),
            crate::engine::GA_WORLDDONE => g_do_world_done(eng),
            crate::engine::GA_SCREENSHOT => {
                v_screen_shot(eng, "DOOM%02i.%s");
                if let Some(p) = eng.game.players.get_mut(eng.game.consoleplayer as usize) {
                    p.message = String::from("screen shot");
                }
                eng.gameaction = crate::engine::GA_NOTHING;
            }
            _ => break,
        }
    }

    // get commands, check consistancy, and build new consistancy check
    let buf = (eng.gametic / eng.ticdup) % crate::d_loop::BACKUPTICS as i32;

    let consoleplayer = eng.game.consoleplayer;
    let netgame = eng.game.netgame;
    let netdemo = eng.game.net_demo;
    let demoplayback = eng.game.demoplayback;
    let demorecording = eng.game.demorecording;
    let ticdup = eng.ticdup;
    let gametic = eng.gametic;
    let mut cmds = [crate::d_loop::TicCmd::default(); MAXPLAYERS];
    let mut masks = [false; MAXPLAYERS];

    if let Some(set) = eng.dloop.netcmds.as_ref() {
        for i in 0..MAXPLAYERS {
            cmds[i] = set.cmds[i];
            masks[i] = set.ingame[i];
        }
    }

    for i in 0..MAXPLAYERS {
        if !eng.game.playeringame[i] {
            continue;
        }

        cmds[i] = cmds[i];

        if demoplayback {
            g_read_demo_ticcmd(eng, &mut cmds[i]);
        }
        if demorecording {
            g_write_demo_ticcmd(eng, &mut cmds[i]);
        }

        if cmds[i].forwardmove as i32 > TURBO_THRESHOLD {
            eng.game.turbo_detected[i] = true;
        }

        if (gametic & 31) == 0 && ((gametic >> 5) % MAXPLAYERS as i32) == i as i32
            && eng.game.turbo_detected[i]
        {
            if let Some(p) = eng.game.players.get_mut(consoleplayer as usize) {
                p.message = format!("{} is turbo!", i + 1);
            }
            eng.game.turbo_detected[i] = false;
        }

        if netgame && !netdemo && (gametic % ticdup) == 0 {
            if gametic > crate::d_loop::BACKUPTICS as i32
                && eng.input.get_consistancy(i as i32, buf) != cmds[i].consistancy
            {
                eng.i_error(&format!(
                    "consistency failure ({} should be {})",
                    eng.input.get_consistancy(i as i32, buf),
                    cmds[i].consistancy
                ));
            }
            eng.input.set_consistancy(i as i32, buf, cmds[i].consistancy);
        }

        if let Some(p) = eng.game.players.get_mut(i) {
            p.cmd = cmds[i];
        }
    }

    // check for special buttons
    for i in 0..MAXPLAYERS {
        if !eng.game.playeringame[i] {
            continue;
        }

        let buttons = eng.game.players[i].cmd.buttons;
        if buttons & crate::d_event::BT_SPECIAL == 0 {
            continue;
        }

        match buttons & crate::d_event::BT_SPECIALMASK {
            crate::d_event::BTS_PAUSE => {
                eng.paused ^= true;
                if eng.paused {
                    crate::s_sound::s_pause_sound(eng);
                } else {
                    crate::s_sound::s_resume_sound(eng);
                }
            }
            crate::d_event::BTS_SAVEGAME => {
                let slot =
                    ((buttons & crate::d_event::BTS_SAVEMASK) >> crate::d_event::BTS_SAVESHIFT)
                        as i32;
                eng.game.save_game_slot = slot;
                eng.gameaction = crate::engine::GA_SAVEGAME;
            }
            _ => {}
        }
    }

    // Have we just finished displaying an intermission screen?
    if eng.g_ticker_oldgamestate == crate::engine::GS_INTERMISSION
        && eng.gamestate != crate::engine::GS_INTERMISSION
    {
        wi_end(eng);
    }

    eng.g_ticker_oldgamestate = eng.gamestate;

    // do main actions
    match eng.gamestate {
        crate::engine::GS_LEVEL => {
            crate::p_setup::p_ticker(eng);
            crate::st_stuff::st_ticker(eng);
            crate::am_map::am_ticker(eng);
            crate::hu_stuff::hu_ticker(eng);
        }
        crate::engine::GS_INTERMISSION => wi_ticker(eng),
        crate::engine::GS_FINALE => f_ticker(eng),
        crate::engine::GS_DEMOSCREEN => crate::d_main::d_page_ticker(eng),
        _ => {}
    }
}

/// `G_CheckDemoStatus`.
pub fn g_check_demo_status(eng: &mut Engine) -> bool {
    if eng.game.timing_demo {
        let endtime = eng.i_get_time();
        let realtics = endtime.wrapping_sub(eng.start_time);
        let fps = (eng.gametic as f64 * crate::engine::TICRATE as f64) / realtics as f64;

        eng.game.timing_demo = false;
        eng.game.demoplayback = false;

        eng.i_error(&format!(
            "timed {} gametics in {} realtics ({:.6} fps)",
            eng.gametic, realtics, fps
        ));
    }

    if eng.game.demoplayback {
        eng.wads.release_lump_name(&mut eng.zone, eng.game.def_demo_name.as_bytes());
        eng.game.demoplayback = false;
        eng.game.net_demo = false;
        eng.game.netgame = false;
        eng.game.deathmatch = false;
        for i in 1..MAXPLAYERS {
            eng.game.playeringame[i] = false;
        }
        eng.game.respawnparm = false;
        eng.game.fastparm = false;
        eng.game.nomonsters = false;
        eng.game.consoleplayer = 0;

        if eng.game.single_demo {
            crate::i_system::i_quit(eng);
        } else {
            crate::d_main::d_advance_demo(eng);
        }

        return true;
    }

    if eng.game.demorecording {
        todo!("G_CheckDemoStatus: demorecording")
    }

    false
}

/// `G_DeferedPlayDemo`.
pub fn g_deferred_play_demo(eng: &mut Engine, name: &str) {
    eng.game.def_demo_name = name.to_string();
    eng.gameaction = crate::engine::GA_PLAYDEMO;
}

/// `G_RecordDemo` (g_game.c): `-record`, which allocates `demoname`.
///
/// C builds the name with `M_snprintf(demoname, strlen(name) + 5, "%s.lmp",
/// name)`; the buffer is sized to fit exactly, so `format!` is equivalent.
/// `demobuffer` is not ported, so only the name is stored.
pub fn g_record_demo(eng: &mut Engine, name: &str) {
    eng.game.def_demo_name = format!("{name}.lmp");
}

/// `G_BeginRecording` (g_game.c): open the demo buffer for `-record`.
/// `demobuffer` and `demo_p` are not ported, so this stops once the
/// `-longtics` setting has been applied.
pub fn g_begin_recording(eng: &mut Engine) {
    let longtics = eng.m_argv.m_check_parm("-longtics") != 0;
    // If not recording a longtics demo, record in low res.
    eng.game.lowres_turn = !longtics;

    todo!("G_BeginRecording")
}

/// `G_TimeDemo` (g_game.c): `-timedemo` playback, which disables rendering
/// entirely unless `-nodraw` was given.
pub fn g_time_demo(eng: &mut Engine, name: &str) {
    eng.nodrawers = eng.m_argv.m_check_parm("-nodraw") != 0;
    eng.game.timing_demo = true;
    eng.singletics = true;
    eng.game.def_demo_name = name.to_string();
    eng.gameaction = crate::engine::GA_PLAYDEMO;
}

/// `G_BuildTiccmd`.
pub fn g_build_ticcmd(eng: &mut Engine, cmd: &mut crate::d_loop::TicCmd, tic: i32) {
    *cmd = crate::d_loop::TicCmd::default();

    let consoleplayer = eng.game.consoleplayer;
    cmd.consistancy = eng.input.get_consistancy(consoleplayer, tic);

    let (key_right, key_left, key_up, key_down) = (
        eng.key_right,
        eng.key_left,
        eng.key_up,
        eng.key_down,
    );
    let (key_strafe_left, key_strafe_right, key_fire, key_use) = (
        eng.key_strafe_left,
        eng.key_strafe_right,
        eng.key_fire,
        eng.key_use,
    );
    let (key_strafe, key_speed) = (eng.key_strafe, eng.key_speed);
    let weapon_keys = eng.weapon_keys;
    let dclick_use = eng.dclick_use;
    let ticdup = eng.ticdup;
    let gamestate = eng.gamestate;

    let strafe = eng.input.key(key_strafe);

    // fraggle: support the old "joyb_speed = 31" hack which
    // allowed an autorun effect
    let speed = if key_speed >= NUM_KEYS as i32 {
        1
    } else if eng.input.key(key_speed) {
        1
    } else {
        0
    };

    let mut forward: i32 = 0;
    let mut side: i32 = 0;

    // `D_DoomMain`'s `-turbo` scales these, so read them from the engine
    // rather than from the `g_game.c` constants.
    let forward_move = eng.forward_move;
    let side_move = eng.side_move;

    // use two stage accelerative turning on the keyboard and joystick
    if eng.input.joy_x_move < 0
        || eng.input.joy_x_move > 0
        || eng.input.key(key_right)
        || eng.input.key(key_left)
    {
        eng.input.turn_held += ticdup;
    } else {
        eng.input.turn_held = 0;
    }

    let tspeed = if eng.input.turn_held < SLOW_TURN_TICS {
        2
    } else {
        speed
    };

    // let movement keys cancel each other out
    if strafe {
        if eng.input.key(key_right) {
            side += side_move[speed];
        }
        if eng.input.key(key_left) {
            side -= side_move[speed];
        }
        if eng.input.joy_x_move > 0 {
            side += side_move[speed];
        }
        if eng.input.joy_x_move < 0 {
            side -= side_move[speed];
        }
    } else {
        if eng.input.key(key_right) {
            cmd.angleturn = cmd.angleturn.wrapping_sub(ANGLE_TURN[tspeed] as i16);
        }
        if eng.input.key(key_left) {
            cmd.angleturn = cmd.angleturn.wrapping_add(ANGLE_TURN[tspeed] as i16);
        }
        if eng.input.joy_x_move > 0 {
            cmd.angleturn = cmd.angleturn.wrapping_sub(ANGLE_TURN[tspeed] as i16);
        }
        if eng.input.joy_x_move < 0 {
            cmd.angleturn = cmd.angleturn.wrapping_add(ANGLE_TURN[tspeed] as i16);
        }
    }

    if eng.input.key(key_up) {
        forward += forward_move[speed];
    }
    if eng.input.key(key_down) {
        forward -= forward_move[speed];
    }

    if eng.input.joy_y_move < 0 {
        forward += forward_move[speed];
    }
    if eng.input.joy_y_move > 0 {
        forward -= forward_move[speed];
    }

    if eng.input.key(key_strafe_left) {
        side -= side_move[speed];
    }

    if eng.input.key(key_strafe_right) {
        side += side_move[speed];
    }

    // buttons
    cmd.chatchar = crate::hu_stuff::hu_dequeue_chat_char(eng) as u8;

    if eng.input.key(key_fire) {
        cmd.buttons |= crate::d_event::BT_ATTACK;
    }

    if eng.input.key(key_use) {
        cmd.buttons |= crate::d_event::BT_USE;
        // clear double clicks if hit use button
        eng.input.d_clicks = 0;
    }

    // If the previous or next weapon button is pressed, the next_weapon
    // variable is set to change weapons when we generate a ticcmd.
    if gamestate == crate::engine::GS_LEVEL && eng.input.next_weapon != 0 {
        let i = g_next_weapon(eng.input.next_weapon);
        cmd.buttons |= crate::d_event::BT_CHANGE;
        cmd.buttons |= (i << crate::d_event::BT_WEAPONSHIFT) as u8;
    } else {
        // Check weapon keys.
        for (i, &key) in weapon_keys.iter().enumerate() {
            if eng.input.key(key) {
                cmd.buttons |= crate::d_event::BT_CHANGE;
                cmd.buttons |= ((i as u32) << crate::d_event::BT_WEAPONSHIFT) as u8;
                break;
            }
        }
    }

    eng.input.next_weapon = 0;

    // mouse
    if eng.input.button(&eng.input.mouse_buttons, 0) {
        forward += forward_move[speed];
    }
    if eng.input.button(&eng.input.mouse_buttons, 1) {
        forward -= forward_move[speed];
    }

    if dclick_use {
        // forward double click
        let state = eng.input.button(&eng.input.mouse_buttons, 0) as i32;
        if state != eng.input.d_click_state && eng.input.d_click_time > 1 {
            eng.input.d_click_state = state;
            if eng.input.d_click_state != 0 {
                eng.input.d_clicks += 1;
            }
            if eng.input.d_clicks == 2 {
                cmd.buttons |= crate::d_event::BT_USE;
                eng.input.d_clicks = 0;
            } else {
                eng.input.d_click_time = 0;
            }
        } else {
            eng.input.d_click_time += ticdup;
            if eng.input.d_click_time > 20 {
                eng.input.d_clicks = 0;
                eng.input.d_click_state = 0;
            }
        }

        // strafe double click
        let bstrafe = eng.input.button(&eng.input.mouse_buttons, 2) as i32;
        if bstrafe != eng.input.d_click_state2 && eng.input.d_click_time2 > 1 {
            eng.input.d_click_state2 = bstrafe;
            if eng.input.d_click_state2 != 0 {
                eng.input.d_clicks2 += 1;
            }
            if eng.input.d_clicks2 == 2 {
                cmd.buttons |= crate::d_event::BT_USE;
                eng.input.d_clicks2 = 0;
            } else {
                eng.input.d_click_time2 = 0;
            }
        } else {
            eng.input.d_click_time2 += ticdup;
            if eng.input.d_click_time2 > 20 {
                eng.input.d_clicks2 = 0;
                eng.input.d_click_state2 = 0;
            }
        }
    }

    cmd.forwardmove = forward.clamp(i8::MIN as i32, i8::MAX as i32) as i8;
    cmd.sidemove = side.clamp(i8::MIN as i32, i8::MAX as i32) as i8;
}

/// `G_NextWeapon`.
pub fn g_next_weapon(_next_weapon: i32) -> i32 {
    todo!("G_NextWeapon")
}

/// `G_DoReborn`.
pub fn g_do_reborn(_eng: &mut Engine, _player: usize) {
    todo!("G_DoReborn")
}

/// `G_DoLoadLevel`.
pub fn g_do_load_level(_eng: &mut Engine) {
    todo!("G_DoLoadLevel")
}

/// `G_InitNew` (g_game.c).
///
/// The `respawnmonsters` / `states[]` / `mobjinfo[]` adjustments and the
/// `skytexture` lookup are not ported: the engine has no `mobjinfo` table and
/// [`crate::r_main`] has no `R_TextureNumForName` yet.
pub fn g_init_new(eng: &mut Engine, mut skill: i32, mut episode: i32, mut map: i32) {
    if eng.paused {
        eng.paused = false;
        crate::s_sound::s_resume_sound(eng);
    }

    if skill > crate::d_mode::SK_NIGHTMARE {
        skill = crate::d_mode::SK_NIGHTMARE;
    }

    if eng.game.gameversion >= crate::d_mode::GameVersion::ExeUltimate as i32 {
        if episode == 0 {
            episode = 4;
        }
    } else {
        if episode < 1 {
            episode = 1;
        }
        if episode > 3 {
            episode = 3;
        }
    }

    if episode > 1 && eng.game.gamemode == crate::d_iwad::GameMode::Shareware {
        episode = 1;
    }

    if map < 1 {
        map = 1;
    }

    if map > 9 && eng.game.gamemode != crate::d_iwad::GameMode::Commercial {
        map = 9;
    }

    eng.random.clear();

    todo!("G_InitNew: skill {skill}, episode {episode}, map {map}")
}

/// `G_DoNewGame`.
pub fn g_do_new_game(_eng: &mut Engine) {
    todo!("G_DoNewGame")
}

/// `G_DoPlayDemo`.
pub fn g_do_play_demo(_eng: &mut Engine) {
    todo!("G_DoPlayDemo")
}

/// `G_DoCompleted`.
pub fn g_do_completed(_eng: &mut Engine) {
    todo!("G_DoCompleted")
}

/// `G_DoWorldDone`.
pub fn g_do_world_done(_eng: &mut Engine) {
    todo!("G_DoWorldDone")
}

/// `F_StartFinale`.
pub fn f_start_finale(_eng: &mut Engine) {
    todo!("F_StartFinale")
}

/// `V_ScreenShot`.
pub fn v_screen_shot(_eng: &mut Engine, _fmt: &str) {
    todo!("V_ScreenShot")
}

/// `WI_End`.
pub fn wi_end(_eng: &mut Engine) {
    todo!("WI_End")
}

/// `WI_Ticker`.
pub fn wi_ticker(_eng: &mut Engine) {
    todo!("WI_Ticker")
}

/// `F_Ticker`.
pub fn f_ticker(_eng: &mut Engine) {
    todo!("F_Ticker")
}

/// `G_ReadDemoTiccmd`.
pub fn g_read_demo_ticcmd(_eng: &mut Engine, _cmd: &mut crate::d_loop::TicCmd) {
    todo!("G_ReadDemoTiccmd")
}

/// `G_WriteDemoTiccmd`.
pub fn g_write_demo_ticcmd(_eng: &mut Engine, _cmd: &mut crate::d_loop::TicCmd) {
    todo!("G_WriteDemoTiccmd")
}

/// `G_Responder`.
pub fn g_responder(_eng: &mut Engine, _ev: &crate::d_event::Event) -> bool {
    todo!("G_Responder")
}

/// The `g_game.c` globals. `players` is `players[MAXPLAYERS]`, a BSS array,
/// so it is always full.
#[derive(Clone)]
pub struct Game {
    /// `players[MAXPLAYERS]`.
    pub players: Vec<Player>,
    /// `playeringame[MAXPLAYERS]`.
    pub playeringame: [bool; MAXPLAYERS],
    /// `consoleplayer`.
    pub consoleplayer: i32,
    /// `demoplayback`.
    pub demoplayback: bool,
    /// `advancedemo`.
    pub advancedemo: bool,
    /// `demorecording`.
    pub demorecording: bool,
    /// `netgame`.
    pub netgame: bool,
    /// `deathmatch`.
    pub deathmatch: bool,
    /// `gameversion`.
    pub gameversion: i32,
    /// `gamemode` (d_main.c): which version of the game the IWAD is.
    pub gamemode: crate::d_iwad::GameMode,
    /// `gamemission` (d_main.c): which mission the IWAD is.
    pub gamemission: crate::d_iwad::GameMission,
    /// `startepisode` / `startmap` / `startskill` / `startloadgame`.
    pub startepisode: i32,
    pub startmap: i32,
    pub startskill: i32,
    pub startloadgame: i32,
    /// `timelimit`.
    pub timelimit: i32,
    /// `nomonsters` / `fastparm` / `respawnparm`.
    pub nomonsters: bool,
    pub fastparm: bool,
    pub respawnparm: bool,
    /// `lowres_turn`.
    pub lowres_turn: bool,
    /// `viewangleoffset`.
    pub viewangleoffset: i32,
    /// `autostart`.
    pub autostart: bool,
    /// `timingDemo`.
    pub timing_demo: bool,
    /// `singleDemo`.
    pub single_demo: bool,
    /// `netDemo`.
    pub net_demo: bool,
    /// `defdemoname`.
    pub def_demo_name: String,
    /// `turbodetected[MAXPLAYERS]`.
    pub turbo_detected: [bool; MAXPLAYERS],
    /// `saveGameSlot`.
    pub save_game_slot: i32,
}

/// `SLOWTURNTICS` (g_game.c).
pub const SLOW_TURN_TICS: i32 = 6;
/// `MAX_JOY_BUTTONS` (g_game.c).
pub const MAX_JOY_BUTTONS: usize = 20;
/// `NUMKEYS` (g_game.c).
pub const NUM_KEYS: usize = 256;
/// `TURBOTHRESHOLD` (g_game.c).
pub const TURBO_THRESHOLD: i32 = 0x32;
/// `MAXPLMOVE` (g_game.c): `forwardmove[1]`.
pub const MAX_PL_MOVE: i32 = 0x32;

/// `forwardmove[2]` (g_game.c).
pub const FORWARD_MOVE: [i32; 2] = [0x19, 0x32];
/// `sidemove[2]` (g_game.c).
pub const SIDE_MOVE: [i32; 2] = [0x18, 0x28];
/// `angleturn[3]` (g_game.c).
pub const ANGLE_TURN: [i32; 3] = [640, 1280, 320];

/// The input state `G_BuildTiccmd` reads: `gamekeydown`, `mousebuttons`,
/// `joybuttons`, the joystick axes and the double-click counters.
#[derive(Default, Clone)]
pub struct Input {
    /// `gamekeydown[NUMKEYS]`.
    pub gamekey_down: Vec<bool>,
    /// `mousebuttons[MOUSEB_COUNT]`.
    pub mouse_buttons: Vec<bool>,
    /// `joybuttons[MAX_JOY_BUTTONS]`.
    pub joy_buttons: Vec<bool>,
    /// `joyxmove` / `joyymove` / `joystrafemove`.
    pub joy_x_move: i32,
    pub joy_y_move: i32,
    pub joy_strafe_move: i32,
    /// `turnheld`.
    pub turn_held: i32,
    /// `dclicks` / `dclickstate` / `dclicktime`.
    pub d_clicks: i32,
    pub d_click_state: i32,
    pub d_click_time: i32,
    /// `dclicks2` / `dclickstate2` / `dclicktime2`.
    pub d_clicks2: i32,
    pub d_click_state2: i32,
    pub d_click_time2: i32,
    /// `consistancy[MAXPLAYERS][BACKUPTICS]`.
    pub consistancy: Vec<u8>,
    /// `next_weapon` (g_game.c).
    pub next_weapon: i32,
}

impl Input {
    pub fn new() -> Self {
        Input {
            gamekey_down: vec![false; NUM_KEYS],
            mouse_buttons: vec![false; MAX_JOY_BUTTONS],
            joy_buttons: vec![false; MAX_JOY_BUTTONS],
            consistancy: vec![0u8; MAXPLAYERS * crate::d_loop::BACKUPTICS],
            ..Default::default()
        }
    }

    /// `gamekeydown[key]`, out of range reads are false in C too.
    pub fn key(&self, index: i32) -> bool {
        index >= 0 && (index as usize) < self.gamekey_down.len() && self.gamekey_down[index as usize]
    }

    /// `mousebuttons[b]` / `joybuttons[b]`, out of range is false.
    pub fn button(&self, list: &Vec<bool>, index: i32) -> bool {
        index >= 0 && (index as usize) < list.len() && list[index as usize]
    }

    /// `consistancy[consoleplayer][maketic % BACKUPTICS]`.
    pub fn get_consistancy(&self, player: i32, tic: i32) -> u8 {
        let slot = (tic.wrapping_rem(crate::d_loop::BACKUPTICS as i32)) as usize;
        let idx = (player.wrapping_rem(MAXPLAYERS as i32)) as usize * crate::d_loop::BACKUPTICS
            + slot;
        self.consistancy.get(idx).copied().unwrap_or(0)
    }

    /// `consistancy[consoleplayer][buf] = value`.
    pub fn set_consistancy(&mut self, player: i32, tic: i32, value: u8) {
        let slot = (tic.wrapping_rem(crate::d_loop::BACKUPTICS as i32)) as usize;
        let idx = (player.wrapping_rem(MAXPLAYERS as i32)) as usize * crate::d_loop::BACKUPTICS
            + slot;
        if let Some(c) = self.consistancy.get_mut(idx) {
            *c = value;
        }
    }
}

impl Game {
    /// `gamemode == commercial` (d_main.c).
    pub fn commercial(&self) -> bool {
        matches!(self.gamemode, crate::d_iwad::GameMode::Commercial)
    }
}

impl Default for Game {
    fn default() -> Self {
        Game {
            players: vec![Player::default(); MAXPLAYERS],
            playeringame: [false; MAXPLAYERS],
            consoleplayer: 0,
            demoplayback: false,
            advancedemo: false,
            demorecording: false,
            netgame: false,
            deathmatch: false,
            // `doomstat.c` initialises these to `exe_final2`,
            // `indetermined` and `doom` respectively.
            gameversion: crate::d_mode::GameVersion::ExeFinal2 as i32,
            gamemode: crate::d_iwad::GameMode::Indetermined,
            gamemission: crate::d_iwad::GameMission::Doom,
            startepisode: 0,
            startmap: 0,
            startskill: 0,
            startloadgame: 0,
            timelimit: 0,
            nomonsters: false,
            fastparm: false,
            respawnparm: false,
            lowres_turn: false,
            viewangleoffset: 0,
            autostart: false,
            timing_demo: false,
            single_demo: false,
            net_demo: false,
            def_demo_name: String::new(),
            turbo_detected: [false; MAXPLAYERS],
            save_game_slot: -1,
        }
    }
}
