//! `r_data.c` and `r_main.c`.
//!
//! C keeps the refresh daemon's geometry in file-scope variables of
//! `r_main.c` (`detailshift`, `centerx`, `centerxfrac`, `projection`,
//! `viewangletox`, `xtoviewangle`, `clipangle`, `scalelight`, ...),
//! `r_draw.c` (`columnofs`, `ylookup`, `viewwindowx`, `viewwindowy`,
//! `screenheightarray`, `yslope`, `distscale`, `pspritescale`) and
//! `r_main.c`'s light tables. The ones the rest of the engine reads by
//! name live in [`Engine`]; the ones only the renderer reads live here.

use crate::engine::SCREENHEIGHT;
use crate::tables::FINEANGLES;

/// `SCREENWIDTH` (i_video.h).
pub const SCREENWIDTH: usize = 320;
/// `SBARHEIGHT` (r_draw.c).
pub const SBARHEIGHT: i32 = 32;
/// `FIELDOFVIEW` (r_main.c).
pub const FIELDOFVIEW: i32 = 2048;
/// `DISTMAP` (r_main.c).
pub const DISTMAP: i32 = 2;
/// `LIGHTLEVELS` (r_main.h).
pub const LIGHTLEVELS: usize = 16;
/// `MAXLIGHTSCALE` (r_main.h).
pub const MAXLIGHTSCALE: usize = 48;
/// `NUMCOLORMAPS` (r_main.h).
pub const NUMCOLORMAPS: usize = 32;

/// `ANGLETOFINESHIFT` (tables.h).
pub const ANGLETOFINESHIFT: u32 = 19;

/// The renderer's geometry: the outputs of `R_ExecuteSetViewSize`,
/// `R_InitBuffer` and `R_InitTextureMapping`.
#[derive(Default, Clone)]
pub struct Render {
    /// `detailshift`.
    pub detailshift: i32,
    /// `centerx`.
    pub centerx: i32,
    /// `centery`.
    pub centery: i32,
    /// `centerxfrac`.
    pub centerxfrac: i32,
    /// `centeryfrac`.
    pub centeryfrac: i32,
    /// `projection`.
    pub projection: i32,
    /// `viewangletox[FINEANGLES/2]` (r_main.c).
    pub viewangletox: Vec<i32>,
    /// `xtoviewangle[SCREENWIDTH+1]` (r_main.c).
    pub xtoviewangle: Vec<i32>,
    /// `clipangle` (r_main.c).
    pub clipangle: u32,
    /// `columnofs[SCREENWIDTH]` (r_draw.c): the column's x on screen.
    pub columnofs: Vec<i32>,
    /// `ylookup[SCREENHEIGHT]` (r_draw.c): each row's offset into the
    /// screen buffer, `I_VideoBuffer` excluded.
    pub ylookup: Vec<i32>,
    /// `scalelight[LIGHTLEVELS][MAXLIGHTSCALE]` (r_main.c).
    pub scalelight: Vec<i32>,
    /// `screenheightarray[SCREENWIDTH]` (r_main.c).
    pub screenheightarray: Vec<i32>,
    /// `yslope[SCREENHEIGHT]` (r_main.c).
    pub yslope: Vec<i32>,
    /// `distscale[SCREENWIDTH]` (r_main.c).
    pub distscale: Vec<i32>,
    /// `pspritescale` (r_main.c).
    pub pspritescale: i32,
    /// `pspriteiscale` (r_main.c).
    pub pspriteiscale: i32,
}

impl Render {
    /// C's BSS: the arrays are zero filled and the scalars zero.
    pub fn new() -> Render {
        Render {
            detailshift: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            viewangletox: vec![0i32; (FINEANGLES / 2) as usize],
            xtoviewangle: vec![0i32; SCREENWIDTH + 1],
            clipangle: 0,
            columnofs: vec![0i32; SCREENWIDTH],
            ylookup: vec![0i32; SCREENHEIGHT],
            scalelight: vec![0i32; LIGHTLEVELS * MAXLIGHTSCALE],
            screenheightarray: vec![0i32; SCREENWIDTH],
            yslope: vec![0i32; SCREENHEIGHT],
            distscale: vec![0i32; SCREENWIDTH],
            pspritescale: 0,
            pspriteiscale: 0,
        }
    }
}