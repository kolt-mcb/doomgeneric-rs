//! `d_net.c`: the parts of the network layer the single-player loop uses.

use crate::d_loop::TicCmd;
use crate::d_loop::NET_MAXPLAYERS;
use crate::engine::Engine;
use crate::engine::MAXPLAYERS;

/// `PlayerQuitGame`.
fn player_quit_game(eng: &mut Engine, player_num: usize) {
    let mut exitmsg = [0u8; 80];
    let src = b"Player 1 left the game";
    let n = src.len().min(exitmsg.len() - 1);
    exitmsg[..n].copy_from_slice(&src[..n]);
    exitmsg[n] = 0;

    let idx = 7.min(exitmsg.len() - 1);
    exitmsg[idx] = exitmsg[idx].wrapping_add(player_num as u8);

    if player_num < MAXPLAYERS {
        eng.game.playeringame[player_num] = false;
    }
    if let Some(p) = eng.game.players.get_mut(eng.game.consoleplayer as usize) {
        p.message = String::from_utf8_lossy(&exitmsg[..n + 1]).into_owned();
    }

    if eng.game.demorecording {
        crate::g_game::g_check_demo_status(eng);
    }
}

/// `RunTic`.
pub fn run_tic(eng: &mut Engine, cmds: &[TicCmd; NET_MAXPLAYERS], ingame: &[bool; NET_MAXPLAYERS]) {
    for i in 0..MAXPLAYERS {
        if !eng.game.demoplayback && eng.game.playeringame[i] && !ingame[i] {
            player_quit_game(eng, i);
        }
    }

    eng.dloop.netcmds = Some(crate::d_loop::TicCmdSet {
        cmds: *cmds,
        ingame: *ingame,
    });

    if eng.game.advancedemo {
        crate::d_main::d_do_advance_demo(eng);
    }

    crate::g_game::g_ticker(eng);
}

/// `NET_CL_Run` / `NET_SV_Run`. `FEATURE_MULTIPLAYER` is undefined, so the
/// C compiles these calls out; the hook stays for the netcode port.
pub fn net_run(_eng: &mut Engine) {}

/// `net_connect_data_t` (net_defs.h): what a client sends to the server when
/// it connects.
#[derive(Clone)]
pub struct NetConnectData {
    /// `gamemode`.
    pub gamemode: i32,
    /// `gamemission`.
    pub gamemission: i32,
    /// `lowres_turn`.
    pub lowres_turn: bool,
    /// `drone`.
    pub drone: bool,
    /// `max_players`.
    pub max_players: i32,
    /// `is_freedoom`.
    pub is_freedoom: bool,
    /// `wad_sha1sum`.
    pub wad_sha1sum: [u8; 20],
    /// `deh_sha1sum`.
    pub deh_sha1sum: [u8; 20],
    /// `player_class`.
    pub player_class: i32,
}

/// `net_gamesettings_t` (net_defs.h): the game settings a server hands back.
#[derive(Clone)]
pub struct NetGameSettings {
    /// `ticdup`.
    pub ticdup: i32,
    /// `extratics`.
    pub extratics: i32,
    /// `deathmatch`.
    pub deathmatch: i32,
    /// `episode`.
    pub episode: i32,
    /// `nomonsters`.
    pub nomonsters: bool,
    /// `fast_monsters`.
    pub fast_monsters: bool,
    /// `respawn_monsters`.
    pub respawn_monsters: bool,
    /// `map`.
    pub map: i32,
    /// `skill`.
    pub skill: i32,
    /// `gameversion`.
    pub gameversion: i32,
    /// `lowres_turn`.
    pub lowres_turn: bool,
    /// `new_sync`.
    pub new_sync: bool,
    /// `timelimit`.
    pub timelimit: i32,
    /// `loadgame`.
    pub loadgame: i32,
    /// `random` ([Strife only]).
    pub random: i32,
    /// `num_players`.
    pub num_players: i32,
    /// `consoleplayer`.
    pub consoleplayer: i32,
    /// `player_classes[NET_MAXPLAYERS]`.
    pub player_classes: [i32; NET_MAXPLAYERS],
}

/// `InitConnectData` (d_net.c).
fn init_connect_data(eng: &mut Engine) -> NetConnectData {
    let mut connect_data = NetConnectData {
        gamemode: eng.game.gamemode as i32,
        gamemission: eng.game.gamemission as i32,
        lowres_turn: false,
        drone: false,
        max_players: MAXPLAYERS as i32,
        is_freedoom: false,
        wad_sha1sum: [0u8; 20],
        deh_sha1sum: [0u8; 20],
        player_class: eng.dloop.player_class,
    };

    // Run as the left screen in three screen mode.
    if eng.m_argv.m_check_parm("-left") > 0 {
        eng.game.viewangleoffset = crate::tables::ANG90;
        connect_data.drone = true;
    }

    // Run as the right screen in three screen mode.
    if eng.m_argv.m_check_parm("-right") > 0 {
        eng.game.viewangleoffset = crate::tables::ANG270;
        connect_data.drone = true;
    }

    // Are we recording a demo? Possibly set lowres turn mode.
    connect_data.lowres_turn =
        eng.m_argv.m_check_parm("-record") > 0 && eng.m_argv.m_check_parm("-longtics") == 0;

    connect_data.wad_sha1sum = crate::w_checksum::w_checksum(eng);

    // Are we playing with the Freedoom IWAD?
    connect_data.is_freedoom = eng.wads.check_num_for_name(&eng.zone, b"FREEDOOM") >= 0;

    connect_data
}

/// `D_InitNetGame` (d_loop.c). `FEATURE_MULTIPLAYER` is undefined, so this
/// only records the player class and registers the exit hook; a single-player
/// game is never a netgame.
pub fn d_init_net_game(eng: &mut Engine, connect_data: &NetConnectData) -> bool {
    eng.i_at_exit(d_quit_net_game, true);

    eng.dloop.player_class = connect_data.player_class;

    false
}

/// `D_QuitNetGame` (d_loop.c): a no-op without `FEATURE_MULTIPLAYER`.
pub fn d_quit_net_game(_eng: &mut Engine) {}

/// `D_ConnectNetGame` (d_net.c).
pub fn d_connect_net_game(eng: &mut Engine) {
    let connect_data = init_connect_data(eng);
    eng.game.netgame = d_init_net_game(eng, &connect_data);

    // Start the game playing as though in a netgame with a single player.
    if eng.m_argv.m_check_parm("-solo-net") > 0 {
        eng.game.netgame = true;
    }
}

/// `SaveGameSettings` (d_net.c).
fn save_game_settings(eng: &Engine) -> NetGameSettings {
    NetGameSettings {
        ticdup: eng.ticdup,
        extratics: 1,
        deathmatch: eng.game.deathmatch as i32,
        episode: eng.game.startepisode,
        nomonsters: eng.game.nomonsters,
        fast_monsters: eng.game.fastparm,
        respawn_monsters: eng.game.respawnparm,
        map: eng.game.startmap,
        skill: eng.game.startskill,
        gameversion: eng.game.gameversion,
        lowres_turn: eng.game.lowres_turn,
        new_sync: eng.new_sync,
        timelimit: eng.game.timelimit,
        loadgame: eng.game.startloadgame,
        random: 0,
        num_players: 0,
        consoleplayer: 0,
        player_classes: [0; NET_MAXPLAYERS],
    }
}

/// `LoadGameSettings` (d_net.c): copy the settings back into the globals.
fn load_game_settings(eng: &mut Engine, settings: &NetGameSettings) {
    eng.game.deathmatch = settings.deathmatch != 0;
    eng.game.startepisode = settings.episode;
    eng.game.startmap = settings.map;
    eng.game.startskill = settings.skill;
    eng.game.startloadgame = settings.loadgame;
    eng.game.lowres_turn = settings.lowres_turn;
    eng.game.nomonsters = settings.nomonsters;
    eng.game.fastparm = settings.fast_monsters;
    eng.game.respawnparm = settings.respawn_monsters;
    eng.game.timelimit = settings.timelimit;
    eng.game.consoleplayer = settings.consoleplayer;

    if settings.lowres_turn {
        println!(
            "NOTE: Turning resolution is reduced; this is probably because \
             there is a client recording a Vanilla demo.\n"
        );
    }

    for i in 0..MAXPLAYERS {
        eng.game.playeringame[i] = (i as i32) < settings.num_players;
    }
}

/// `D_StartNetGame` (d_loop.c). `ORIGCODE` is undefined, so the whole netcode
/// handshake compiles out and a single-player game just fills in the settings.
pub fn d_start_net_game(eng: &mut Engine, settings: &mut NetGameSettings) {
    settings.consoleplayer = 0;
    settings.num_players = 1;
    settings.player_classes[0] = eng.dloop.player_class;
    settings.new_sync = false;
    settings.extratics = 1;
    settings.ticdup = 1;

    eng.ticdup = settings.ticdup;
    eng.new_sync = settings.new_sync;
}

/// `D_CheckNetGame` (d_net.c): work out the player numbers among the net
/// participants.
pub fn d_check_net_game(eng: &mut Engine) {
    if eng.game.netgame {
        eng.game.autostart = true;
    }

    let mut settings = save_game_settings(eng);

    d_start_net_game(eng, &mut settings);
    load_game_settings(eng, &settings);

    println!(
        "startskill {}  deathmatch: {}  startmap: {}  startepisode: {}\n",
        settings.skill, settings.deathmatch, settings.map, settings.episode
    );

    println!(
        "player {} of {} ({} nodes)\n",
        eng.game.consoleplayer + 1,
        settings.num_players,
        settings.num_players
    );

    // Show players here; the server might have specified a time limit.
    if settings.timelimit > 0 && settings.deathmatch != 0 {
        // Gross hack to work like Vanilla.
        if settings.timelimit == 20 && eng.m_argv.m_check_parm("-avg") != 0 {
            println!("Austin Virtual Gaming: Levels will end after 20 minutes\n");
        } else {
            print!("Levels will end after {} minute", settings.timelimit);
            if settings.timelimit > 1 {
                print!("s");
            }
            println!(".\n");
        }
    }
}
