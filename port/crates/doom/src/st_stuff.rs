//! `st_stuff.c`.

use crate::engine::Engine;
use crate::z_zone::PU_STATIC;

/// `ST_NUMPAINFACES` (st_stuff.c).
pub const ST_NUM_PAIN_FACES: usize = 5;
/// `ST_NUMSTRAIGHTFACES` (st_stuff.c).
pub const ST_NUM_STRAIGHT_FACES: usize = 3;
/// `ST_HEIGHT` (st_stuff.h).
pub const ST_HEIGHT: usize = 32;
/// `ST_WIDTH` (st_stuff.h): `SCREENWIDTH`.
pub const ST_WIDTH: usize = crate::engine::SCREENWIDTH;

/// The cached graphics `ST_loadUnloadGraphics` fills in.
#[derive(Default, Clone)]
pub struct StatusBar {
    /// `luPalette`.
    pub lu_palette: i32,
    /// `tallNum[10]`.
    pub tall_num: Vec<u32>,
    /// `shortNum[10]`.
    pub short_num: Vec<u32>,
    /// `tallPercent`.
    pub tall_percent: u32,
    /// `keys[NUMCARDS]`.
    pub keys: Vec<u32>,
    /// `armsBg`.
    pub arms_bg: u32,
    /// `arms[6][2]`.
    pub arms: Vec<[u32; 2]>,
    /// `faceBack`.
    pub face_back: u32,
    /// `sbar`.
    pub sbar: u32,
    /// `faces[]`, `ST_NUMPAINFACES*8 + 2` entries.
    pub faces: Vec<u32>,
    /// `stBackingScreen`.
    pub st_backing_screen: u32,
}

/// `ST_Init`.
pub fn st_init(eng: &mut Engine) {
    st_load_data(eng);
    eng.st_stuff.st_backing_screen =
        eng.zone.z_malloc((ST_WIDTH * ST_HEIGHT) as u32, PU_STATIC, None);
}

/// `ST_loadData`.
pub fn st_load_data(eng: &mut Engine) {
    eng.st_stuff.lu_palette = eng.wads.get_num_for_name(&eng.zone, b"PLAYPAL");
    st_load_graphics(eng);
}

/// `ST_loadUnloadGraphics` with the loading callback: every lump is cached
/// with `PU_STATIC`.
pub fn st_load_graphics(eng: &mut Engine) {
    let mut tall_num = vec![0u32; 10];
    let mut short_num = vec![0u32; 10];

    for i in 0..10usize {
        tall_num[i] = cache(eng, format!("STTNUM{i}"));
        short_num[i] = cache(eng, format!("STYSNUM{i}"));
    }

    let tall_percent = cache(eng, "STTPRCNT".to_string());

    let keys = (0..crate::g_game::NUMCARDS)
        .map(|i| cache(eng, format!("STKEYS{i}")))
        .collect::<Vec<_>>();

    let arms_bg = cache(eng, "STARMS".to_string());

    let mut arms = vec![[0u32; 2]; 6];
    for i in 0..6usize {
        arms[i][0] = cache(eng, format!("STGNUM{}", i + 2));
        arms[i][1] = short_num[i + 2];
    }

    let consoleplayer = eng.game.consoleplayer as usize;
    let face_back = cache(eng, format!("STFB{consoleplayer}"));

    let sbar = cache(eng, "STBAR".to_string());

    let mut faces = vec![0u32; ST_NUM_PAIN_FACES * 8 + 2];
    let mut facenum = 0usize;
    for i in 0..ST_NUM_PAIN_FACES {
        for j in 0..ST_NUM_STRAIGHT_FACES {
            faces[facenum] = cache(eng, format!("STFST{i}{j}"));
            facenum += 1;
        }
        faces[facenum] = cache(eng, format!("STFTR{i}0"));
        facenum += 1;
        faces[facenum] = cache(eng, format!("STFTL{i}0"));
        facenum += 1;
        faces[facenum] = cache(eng, format!("STFOUCH{i}"));
        facenum += 1;
        faces[facenum] = cache(eng, format!("STFEVL{i}"));
        facenum += 1;
        faces[facenum] = cache(eng, format!("STFKILL{i}"));
        facenum += 1;
    }
    faces[facenum] = cache(eng, "STFGOD0".to_string());
    facenum += 1;
    faces[facenum] = cache(eng, "STFDEAD0".to_string());

    eng.st_stuff.tall_num = tall_num;
    eng.st_stuff.short_num = short_num;
    eng.st_stuff.tall_percent = tall_percent;
    eng.st_stuff.keys = keys;
    eng.st_stuff.arms_bg = arms_bg;
    eng.st_stuff.arms = arms;
    eng.st_stuff.face_back = face_back;
    eng.st_stuff.sbar = sbar;
    eng.st_stuff.faces = faces;
}

/// `ST_loadCallback`: `W_CacheLumpName(name, PU_STATIC)`.
fn cache(eng: &mut Engine, name: String) -> u32 {
    eng.wads.cache_lump_name(&mut eng.zone, name.as_bytes(), PU_STATIC)
}
/// `ST_Ticker`.
pub fn st_ticker(_eng: &mut Engine) {
    todo!("ST_Ticker")
}

/// `ST_Drawer`: only reached from `D_Display`'s `GS_LEVEL` arm, which the
/// title screen never takes.
pub fn st_drawer(eng: &mut Engine, fullscreen: bool, refresh: bool) {
    let _ = (eng, fullscreen, refresh);
    todo!("ST_Drawer")
}
