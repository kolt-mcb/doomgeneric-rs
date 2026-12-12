//! `d_loop.c`: the tic loop.

use crate::engine::Engine;

/// `BACKUPTICS` (d_loop.h).
pub const BACKUPTICS: usize = 128;

/// `NET_MAXPLAYERS` (net_defs.h).
pub const NET_MAXPLAYERS: usize = 8;

/// `ticcmd_t` (d_ticcmd.h). The field widths are the C ones; the struct is
/// 16 bytes and `memset`/`memcpy` treat it as opaque.
#[derive(Default, Clone, Copy)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub chatchar: u8,
    pub buttons: u8,
    pub consistancy: u8,
    pub buttons2: u8,
    pub inventory: i32,
    pub lookfly: u8,
    pub arti: u8,
}

/// One `ticcmd_set_t` (d_loop.c).
#[derive(Default, Clone)]
pub struct TicCmdSet {
    pub cmds: [TicCmd; NET_MAXPLAYERS],
    pub ingame: [bool; NET_MAXPLAYERS],
}

/// The `d_loop.c` and `d_net.c` statics that are not already `Engine`
/// fields.
#[derive(Default, Clone)]
pub struct TicLoop {
    /// `frameon` (d_loop.c).
    pub frameon: i32,
    /// `frameskip[4]` (d_loop.c).
    pub frameskip: [i32; 4],
    /// `oldnettics` (d_loop.c).
    pub oldnettics: i32,
    /// `local_playeringame[NET_MAXPLAYERS]` (d_loop.c).
    pub local_playeringame: [bool; NET_MAXPLAYERS],
    /// `player_class` (d_loop.c).
    pub player_class: i32,
    /// `offsetms` (d_loop.c), a `fixed_t`.
    pub offsetms: i32,
    /// `netcmds` (d_net.c): the ticcmd set the current tic is running.
    pub netcmds: Option<TicCmdSet>,
}

/// `GetAdjustedTime`: the 35 Hz clock adjusted by `offsetms`.
fn get_adjusted_time(eng: &mut Engine) -> i32 {
    let mut time_ms = eng.i_get_time_ms();
    if eng.new_sync {
        time_ms = time_ms.wrapping_add((eng.dloop.offsetms / crate::m_fixed::FRACUNIT) as u32);
    }
    (time_ms.wrapping_mul(crate::engine::TICRATE) / 1000) as i32
}

/// `BuildNewTic`.
pub fn build_new_tic(eng: &mut Engine) -> bool {
    let ticdup = eng.ticdup;
    let gameticdiv = eng.gametic.wrapping_div(ticdup);

    crate::i_video::i_start_tic(eng);
    crate::d_main::d_process_events(eng);
    crate::m_menu::m_ticker(eng);

    if eng.drone {
        return false;
    }

    if eng.new_sync {
        if eng.net_client_connected && eng.maketic.wrapping_sub(gameticdiv) > 2 {
            return false;
        }
        if eng.maketic.wrapping_sub(gameticdiv) > 8 {
            return false;
        }
    } else if eng.maketic.wrapping_sub(gameticdiv) >= 5 {
        return false;
    }

    let mut cmd = TicCmd::default();
    crate::g_game::g_build_ticcmd(eng, &mut cmd, eng.maketic);

    let slot = (eng.maketic.wrapping_rem(BACKUPTICS as i32)) as usize;
    if let Some(set) = eng.ticdata.get_mut(slot) {
        let p = eng.localplayer as usize;
        if let (Some(c), Some(g)) = (set.cmds.get_mut(p), set.ingame.get_mut(p)) {
            *c = cmd;
            *g = true;
        }
    }

    eng.maketic = eng.maketic.wrapping_add(1);

    true
}

/// `NetUpdate`.
pub fn net_update(eng: &mut Engine) {
    if eng.singletics {
        return;
    }

    crate::d_net::net_run(eng);

    let nowtime = get_adjusted_time(eng) / eng.ticdup;
    let mut newtics = nowtime.wrapping_sub(eng.lasttime);

    eng.lasttime = nowtime;

    if eng.skiptics <= newtics {
        newtics = newtics.wrapping_sub(eng.skiptics);
        eng.skiptics = 0;
    } else {
        eng.skiptics = eng.skiptics.wrapping_sub(newtics);
        newtics = 0;
    }

    for _ in 0..newtics {
        if !build_new_tic(eng) {
            break;
        }
    }
}

/// `D_Disconnected`.
fn d_disconnected(eng: &mut Engine) {
    if eng.drone {
        eng.i_error("Disconnected from server in drone mode.");
    }
    println!("Disconnected from server.");
}

/// `D_ReceiveTic`.
pub fn d_receive_tic(eng: &mut Engine, ticcmds: &[TicCmd; NET_MAXPLAYERS], players_mask: &[bool; NET_MAXPLAYERS]) {
    for i in 0..NET_MAXPLAYERS {
        if !eng.drone && i == eng.localplayer as usize {
            continue;
        }
        let slot = (eng.recvtic.wrapping_rem(BACKUPTICS as i32)) as usize;
        if let Some(set) = eng.ticdata.get_mut(slot) {
            set.cmds[i] = ticcmds[i];
            set.ingame[i] = players_mask[i];
        }
    }
    eng.recvtic = eng.recvtic.wrapping_add(1);
}

/// `D_StartGameLoop`.
pub fn d_start_game_loop(eng: &mut Engine) {
    eng.lasttime = get_adjusted_time(eng) / eng.ticdup;
}

/// `GetLowTic`.
fn get_low_tic(eng: &Engine) -> i32 {
    let mut lowtic = eng.maketic;
    if eng.net_client_connected && (eng.drone || eng.recvtic < lowtic) {
        lowtic = eng.recvtic;
    }
    lowtic
}

/// `OldNetSync`.
fn old_net_sync(eng: &mut Engine) {
    eng.dloop.frameon = eng.dloop.frameon.wrapping_add(1);

    let mut keyplayer = -1;
    for i in 0..NET_MAXPLAYERS {
        if eng.dloop.local_playeringame[i] {
            keyplayer = i as i32;
            break;
        }
    }

    if keyplayer < 0 {
        return;
    }

    if eng.localplayer == keyplayer {
        return;
    }

    if eng.maketic <= eng.recvtic {
        eng.lasttime = eng.lasttime.wrapping_sub(1);
    }

    let idx = (eng.dloop.frameon.wrapping_rem(4)) as usize;
    if let Some(f) = eng.dloop.frameskip.get_mut(idx) {
        *f = (eng.dloop.oldnettics > eng.recvtic) as i32;
    }
    eng.dloop.oldnettics = eng.maketic;

    if eng.dloop.frameskip.iter().all(|&f| f != 0) {
        eng.skiptics = 1;
    }
}

/// `PlayersInGame`.
fn players_in_game(eng: &Engine) -> bool {
    let mut result = false;
    if eng.net_client_connected {
        for i in 0..NET_MAXPLAYERS {
            result = result || eng.dloop.local_playeringame[i];
        }
    }
    if !eng.drone {
        result = true;
    }
    result
}

/// `TicdupSquash`.
fn ticdup_squash(set: &mut TicCmdSet) {
    for cmd in set.cmds.iter_mut() {
        cmd.chatchar = 0;
        if cmd.buttons & crate::d_event::BT_SPECIAL != 0 {
            cmd.buttons = 0;
        }
    }
}

/// `SinglePlayerClear` is inlined at its only call site because the
/// borrow checker will not let `eng` and its own `ticdata` borrow at once.

/// `TryRunTics`.
pub fn try_run_tics(eng: &mut Engine) {
    let entertic = eng.i_get_time().wrapping_div(eng.ticdup);
    let realtics = entertic.wrapping_sub(eng.oldentertics);
    eng.oldentertics = entertic;

    if eng.singletics {
        build_new_tic(eng);
    } else {
        net_update(eng);
    }

    let mut lowtic = get_low_tic(eng);

    let availabletics = lowtic.wrapping_sub(eng.gametic.wrapping_div(eng.ticdup));

    let mut counts;

    if eng.new_sync {
        counts = availabletics;
    } else {
        if realtics < availabletics.wrapping_sub(1) {
            counts = realtics.wrapping_add(1);
        } else if realtics < availabletics {
            counts = realtics;
        } else {
            counts = availabletics;
        }

        if counts < 1 {
            counts = 1;
        }

        if eng.net_client_connected {
            old_net_sync(eng);
        }
    }

    if counts < 1 {
        counts = 1;
    }

    while !players_in_game(eng) || lowtic < eng.gametic.wrapping_div(eng.ticdup).wrapping_add(counts) {
        net_update(eng);

        lowtic = get_low_tic(eng);

        if lowtic < eng.gametic.wrapping_div(eng.ticdup) {
            eng.i_error("TryRunTics: lowtic < gametic");
        }

        if eng.i_get_time().wrapping_div(eng.ticdup) - entertic > 0 {
            return;
        }

        eng.i_sleep(1);
    }

    let mut counts = counts;
    while counts > 0 {
        counts -= 1;

        if !players_in_game(eng) {
            return;
        }

        let idx = eng.gametic.wrapping_div(eng.ticdup).wrapping_rem(BACKUPTICS as i32) as usize;

        let ingame = if let Some(set) = eng.ticdata.get(idx) {
            set.ingame.clone()
        } else {
            [false; NET_MAXPLAYERS]
        };

        if !eng.net_client_connected {
            if let Some(set) = eng.ticdata.get_mut(idx) {
                let localplayer = eng.localplayer as usize;
                for i in 0..NET_MAXPLAYERS {
                    if i != localplayer {
                        set.ingame[i] = false;
                    }
                }
            }
        }

        for _ in 0..eng.ticdup {
            if eng.gametic.wrapping_div(eng.ticdup) > lowtic {
                eng.i_error("gametic>lowtic");
            }

            eng.dloop.local_playeringame = ingame;

            let cmds = match eng.ticdata.get(idx) {
                Some(set) => set.cmds,
                None => [TicCmd::default(); NET_MAXPLAYERS],
            };

            crate::d_net::run_tic(eng, &cmds, &ingame);
            eng.gametic = eng.gametic.wrapping_add(1);

            if let Some(set) = eng.ticdata.get_mut(idx) {
                ticdup_squash(set);
            }
        }

        net_update(eng);
    }
}
