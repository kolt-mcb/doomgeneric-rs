//! `state_hash` (ref/harness/harness.c): the FNV hash of the engine's
//! game state, emitted as the `S` line of every frame.
//!
//! The C harness reads the engine's globals directly; here it reads the
//! matching [`Engine`] fields. The order is the C order: twelve globals,
//! then `players[consoleplayer]`'s fields, then every `P_MobjThinker`
//! thinker in `thinkercap`'s list, then the live sectors.

use doom::engine::Engine;
use crate::harness::{fnv_i32, FNV_OFFSET};

/// Hashes the state exactly the way `state_hash` does.
pub fn state_hash(eng: &Engine) -> u64 {
    let mut h = FNV_OFFSET;

    for v in [
        eng.gametic,
        eng.leveltime,
        eng.gamestate,
        eng.gameaction,
        eng.gameskill,
        eng.gameepisode,
        eng.gamemap,
        eng.paused as i32,
        eng.menuactive as i32,
        eng.automapactive as i32,
        eng.prndindex,
        eng.rndindex,
    ] {
        h = fnv_i32(h, v);
    }

    // `player_t *p = &players[consoleplayer]`.
    let p = &eng.game.players[eng.game.consoleplayer as usize];
    for v in [
        p.playerstate,
        p.viewz,
        p.viewheight,
        p.deltaviewheight,
        p.bob,
        p.health,
        p.armorpoints,
        p.armortype,
    ] {
        h = fnv_i32(h, v);
    }
    for &v in &p.powers {
        h = fnv_i32(h, v);
    }
    for &v in &p.cards {
        h = fnv_i32(h, v as i32);
    }
    h = fnv_i32(h, p.backpack as i32);
    h = fnv_i32(h, p.readyweapon);
    h = fnv_i32(h, p.pendingweapon);
    for &v in &p.weaponowned {
        h = fnv_i32(h, v as i32);
    }
    for i in 0..p.ammo.len() {
        h = fnv_i32(h, p.ammo[i]);
        h = fnv_i32(h, p.maxammo[i]);
    }
    for v in [
        p.cheats,
        p.refire,
        p.killcount,
        p.itemcount,
        p.secretcount,
        p.damagecount,
        p.bonuscount,
        p.extralight,
        p.fixedcolormap,
    ] {
        h = fnv_i32(h, v);
    }

    for th in &eng.p_setup.mobj_thinkers {
        for v in [
            th.r#type,
            th.x,
            th.y,
            th.z,
            th.angle,
            th.momx,
            th.momy,
            th.momz,
            th.health,
            th.tics,
            th.state,
            th.flags,
            th.movedir,
            th.movecount,
            th.reactiontime,
            th.threshold,
        ] {
            h = fnv_i32(h, v);
        }
    }

    for s in eng.p_setup.sectors.iter().take(eng.p_setup.numsectors.max(0) as usize) {
        for v in [
            s.floorheight,
            s.ceilingheight,
            s.lightlevel,
            s.special,
            s.floorpic,
            s.ceilingpic,
        ] {
            h = fnv_i32(h, v);
        }
    }

    h
}