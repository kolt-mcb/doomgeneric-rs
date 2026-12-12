//! `r_main.c`.
//!
//! `R_SetViewSize` and `R_ExecuteSetViewSize` defer the resize to the next
//! refresh, `R_InitTextureMapping` builds the angle-to-x lookup, and
//! `R_InitBuffer` (r_draw.c) builds the column and row offsets. The
//! geometry they produce lands in [`Engine`] (`viewwidth`, `viewheight`,
//! `viewwindowx`, `viewwindowy`, `scaledviewwidth`) and in [`Render`]
//! (everything only the renderer reads).
//!
//! `R_Init` and the drawing functions (`R_DrawColumn`, ...) are not ported
//! yet: only `R_ExecuteSetViewSize` is reachable from the title path.

use crate::engine::{Engine, SCREENHEIGHT};
use crate::m_fixed::{fixed_div, fixed_mul, Fixed, FRACBITS, FRACUNIT};
use crate::r_data::{
    ANGLETOFINESHIFT, DISTMAP, FIELDOFVIEW, LIGHTLEVELS, MAXLIGHTSCALE, NUMCOLORMAPS, SBARHEIGHT,
    SCREENWIDTH,
};
use crate::tables::{FINESINE, FINETANGENT, FINEANGLES};

/// `ANG90` (tables_math.rs).
const ANG90: i32 = 0x4000_0000u32 as i32;

/// `R_Init` (r_main.c): not ported yet.
pub fn r_init(eng: &mut Engine) {
    // The title path never renders, so the texture and colormap loading
    // R_Init does is left for the level path.
    let _ = eng;
}

/// `R_SetViewSize` (r_main.c).
pub fn r_set_view_size(eng: &mut Engine, blocks: i32, detail: i32) {
    eng.setsizeneeded = true;
    eng.setblocks = blocks;
    eng.setdetail = detail;
}

/// `R_InitBuffer` (r_draw.c): the column and row offsets.
pub fn r_init_buffer(eng: &mut Engine, width: i32, height: i32) {
    // Handle resize,
    //  e.g. smaller view windows
    //  with border and/or status bar.
    eng.viewwindowx = (SCREENWIDTH as i32 - width) >> 1;

    // Column offset. For windows.
    for i in 0..width {
        eng.r_data.columnofs[i as usize] = eng.viewwindowx + i;
    }

    // Samw with base row offset.
    if width == SCREENWIDTH as i32 {
        eng.viewwindowy = 0;
    } else {
        eng.viewwindowy = (SCREENHEIGHT as i32 - SBARHEIGHT - height) >> 1;
    }

    // Preclaculate all row offsets.
    for i in 0..height {
        eng.r_data.ylookup[i as usize] = (i + eng.viewwindowy) * SCREENWIDTH as i32;
    }
}

/// `R_InitTextureMapping` (r_main.c).
pub fn r_init_texture_mapping(eng: &mut Engine) {
    let viewwidth = eng.viewwidth;
    let centerxfrac = eng.r_data.centerxfrac;

    // Use tangent table to generate viewangletox:
    //  viewangletox will give the next greatest x
    //  after the view angle.
    //
    // Calc focallength
    //  so FIELDOFVIEW angles covers SCREENWIDTH.
    let focallength = fixed_div(
        centerxfrac,
        FINETANGENT[FINEANGLES / 4 + FIELDOFVIEW as usize / 2],
    );

    let mut viewangletox = vec![0i32; FINEANGLES / 2];
    for i in 0..(FINEANGLES / 2) {
        let t: i32 = if FINETANGENT[i] > FRACUNIT * 2 {
            -1
        } else if FINETANGENT[i] < -FRACUNIT * 2 {
            viewwidth + 1
        } else {
            let mut t = fixed_mul(FINETANGENT[i], focallength);
            t = (centerxfrac - t + FRACUNIT - 1) >> FRACBITS;

            if t < -1 {
                -1
            } else if t > viewwidth + 1 {
                viewwidth + 1
            } else {
                t
            }
        };
        viewangletox[i] = t;
    }

    // Scan viewangletox[] to generate xtoviewangle[]:
    //  xtoviewangle will give the smallest view angle
    //  that maps to x.
    for x in 0..=(viewwidth as usize) {
        let mut i = 0usize;
        while viewangletox[i] > x as i32 {
            i += 1;
        }
        eng.r_data.xtoviewangle[x] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90 as u32) as i32;
    }

    // Take out the fencepost cases from viewangletox.
    for i in 0..(FINEANGLES / 2) {
        if viewangletox[i] == -1 {
            viewangletox[i] = 0;
        } else if viewangletox[i] == viewwidth + 1 {
            viewangletox[i] = viewwidth;
        }
    }

    eng.r_data.viewangletox = viewangletox;
    eng.r_data.clipangle = eng.r_data.xtoviewangle[0] as u32;
}

/// `R_ExecuteSetViewSize` (r_main.c).
pub fn r_execute_set_view_size(eng: &mut Engine) {
    let blocks = eng.setblocks;
    let detail = eng.setdetail;

    eng.setsizeneeded = false;

    let scaledviewwidth: i32;
    let viewheight: i32;

    if blocks == 11 {
        scaledviewwidth = SCREENWIDTH as i32;
        viewheight = SCREENHEIGHT as i32;
    } else {
        scaledviewwidth = blocks * 32;
        viewheight = (blocks * 168 / 10) & !7;
    }

    let detailshift: i32 = detail;
    eng.r_data.detailshift = detailshift;
    let viewwidth: i32 = scaledviewwidth >> detailshift;

    eng.scaledviewwidth = scaledviewwidth;
    eng.viewheight = viewheight;
    eng.viewwidth = viewwidth;

    let centerx: i32 = viewwidth / 2;
    let centery: i32 = viewheight / 2;
    eng.r_data.centerx = centerx;
    eng.r_data.centery = centery;
    eng.r_data.centerxfrac = centerx << FRACBITS;
    eng.r_data.centeryfrac = centery << FRACBITS;
    eng.r_data.projection = eng.r_data.centerxfrac;

    r_init_buffer(eng, scaledviewwidth, viewheight);

    r_init_texture_mapping(eng);

    // psprite scales
    eng.r_data.pspritescale = FRACUNIT * viewwidth / SCREENWIDTH as i32;
    eng.r_data.pspriteiscale = FRACUNIT * SCREENWIDTH as i32 / viewwidth;

    // thing clipping
    for i in 0..viewwidth {
        eng.r_data.screenheightarray[i as usize] = viewheight;
    }

    // planes
    for i in 0..viewheight {
        let mut dy: Fixed = ((i - viewheight / 2) << FRACBITS) + FRACUNIT / 2;
        dy = dy.abs();
        eng.r_data.yslope[i as usize] =
            fixed_div(((viewwidth << detailshift) / 2) * FRACUNIT, dy);
    }

    for i in 0..viewwidth {
        let cosadj: Fixed = (FINESINE[(FINEANGLES / 4
            + ((eng.r_data.xtoviewangle[i as usize] as u32) >> ANGLETOFINESHIFT) as usize)
            % FINESINE.len()])
        .abs();
        eng.r_data.distscale[i as usize] = fixed_div(FRACUNIT, cosadj);
    }

    // Calculate the light levels to use
    //  for each level / scale combination.
    for i in 0..LIGHTLEVELS {
        let startmap = (((LIGHTLEVELS - 1 - i) * 2) * NUMCOLORMAPS / LIGHTLEVELS) as i32;
        for j in 0..MAXLIGHTSCALE {
            let mut level = startmap - (j as i32 * SCREENWIDTH as i32) / (viewwidth << detailshift)
                / DISTMAP;

            if level < 0 {
                level = 0;
            }

            if level >= NUMCOLORMAPS as i32 {
                level = NUMCOLORMAPS as i32 - 1;
            }

            eng.r_data.scalelight[i * MAXLIGHTSCALE + j] = eng.colormaps + level * 256;
        }
    }
}

/// `R_RenderPlayerView` (r_main.c): draw `player`'s view into the back
/// buffer. C takes a `player_t *`; the port hands over a reference into
/// `eng.game.players` so the renderer can still borrow the engine.
///
/// Not reachable on the title screen, which sits in `GS_DEMOSCREEN`.
pub fn r_render_player_view(eng: &mut Engine, player: &crate::g_game::Player) {
    let _ = player;
    todo!("R_RenderPlayerView")
}

/// `R_FillBackScreen` (r_draw.c): draw the flat `FLOOR7_2` pattern into the
/// back screen so the border around a scaled view is not garbage.
///
/// Not reachable on the title screen, which sits in `GS_DEMOSCREEN`.
pub fn r_fill_back_screen(eng: &mut Engine) {
    let _ = eng;
    todo!("R_FillBackScreen")
}

/// `R_DrawViewBorder` (r_draw.c): copy the border pattern from the back
/// screen onto the real screen around the scaled view.
///
/// Not reachable on the title screen, which sits in `GS_DEMOSCREEN`.
pub fn r_draw_view_border(eng: &mut Engine) {
    let _ = eng;
    todo!("R_DrawViewBorder")
}
