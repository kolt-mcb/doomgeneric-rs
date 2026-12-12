//! Port of doomgeneric's `s_sound.c`, plus the sound and music halves of
//! `i_sound.c`.
//!
//! The C `sound_module_t` / `music_module_t` vtables are the [`Platform`]
//! trait, so the `I_*` wrappers here call `eng.platform` directly and are
//! guarded on the module being initialised, exactly as C guards on
//! `sound_module != NULL` / `music_module != NULL`.
//!
//! A `channel_t *` or `musicinfo_t *` is an index into [`Sound::channels`] /
//! [`Sound::music`]; C's NULL pointer is Rust's `None`. An `mobj_t *` is a
//! zone block index, 0 for NULL.
//!
//! [`Platform`]: crate::Platform

use crate::d_iwad::GameMode;
use crate::engine::Engine;
use crate::m_config::m_snprintf;
use crate::m_fixed::{fixed_mul, FRACBITS, FRACUNIT};
use crate::z_zone::PU_STATIC;

/// `snddevice_t` (i_sound.h).
pub const SNDDEVICE_NONE: i32 = 0;
pub const SNDDEVICE_PCSPEAKER: i32 = 1;
pub const SNDDEVICE_ADLIB: i32 = 2;
pub const SNDDEVICE_SB: i32 = 3;
pub const SNDDEVICE_PAS: i32 = 4;
pub const SNDDEVICE_GUS: i32 = 5;
pub const SNDDEVICE_WAVEBLASTER: i32 = 6;
pub const SNDDEVICE_SOUNDCANVAS: i32 = 7;
pub const SNDDEVICE_GENMIDI: i32 = 8;
pub const SNDDEVICE_AWE32: i32 = 9;
pub const SNDDEVICE_CD: i32 = 10;

/// `NUMSFX` (sounds.h): the length of `S_sfx[]`.
pub const NUMSFX: usize = 109;
/// `NUMMUSIC` (sounds.h): the length of `S_music[]`.
pub const NUMMUSIC: usize = 68;

/// The `musicenum_t` identifiers this module needs (sounds.h). The enum is
/// contiguous, so `mus_None == 0` and `mus_e1m1 == 1`.
pub const MUS_NONE: usize = 0;
pub const MUS_E1M1: usize = 1;
pub const MUS_E1M5: usize = 5;
pub const MUS_E1M9: usize = 9;
pub const MUS_E2M4: usize = 13;
pub const MUS_E2M5: usize = 14;
pub const MUS_E2M6: usize = 15;
pub const MUS_E2M7: usize = 16;
pub const MUS_E3M2: usize = 20;
pub const MUS_E3M3: usize = 21;
pub const MUS_E3M4: usize = 22;
pub const MUS_INTER: usize = 28;
pub const MUS_INTRO: usize = 29;
pub const MUS_INTROA: usize = 32;
pub const MUS_RUNNIN: usize = 33;
pub const MUS_DM2TTL: usize = 66;

/// `S_CLIPPING_DIST` (s_sound.c).
pub const S_CLIPPING_DIST: i32 = 1200 * FRACUNIT;
/// `S_CLOSE_DIST` (s_sound.c).
pub const S_CLOSE_DIST: i32 = 200 * FRACUNIT;
/// `S_ATTENUATOR` (s_sound.c).
pub const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> FRACBITS;
/// `S_STEREO_SWING` (s_sound.c).
pub const S_STEREO_SWING: i32 = 96 * FRACUNIT;
/// `NORM_PITCH` (s_sound.c).
#[allow(dead_code)]
pub const NORM_PITCH: i32 = 128;
/// `NORM_PRIORITY` (s_sound.c).
#[allow(dead_code)]
pub const NORM_PRIORITY: i32 = 64;
/// `NORM_SEP` (s_sound.c).
pub const NORM_SEP: i32 = 128;

/// `S_music[].name` (sounds.c). Index 0 is the `NULL` name of `mus_None`.
pub static MUSIC_NAMES: [&[u8]; NUMMUSIC] = [
    b"",
    b"e1m1",
    b"e1m2",
    b"e1m3",
    b"e1m4",
    b"e1m5",
    b"e1m6",
    b"e1m7",
    b"e1m8",
    b"e1m9",
    b"e2m1",
    b"e2m2",
    b"e2m3",
    b"e2m4",
    b"e2m5",
    b"e2m6",
    b"e2m7",
    b"e2m8",
    b"e2m9",
    b"e3m1",
    b"e3m2",
    b"e3m3",
    b"e3m4",
    b"e3m5",
    b"e3m6",
    b"e3m7",
    b"e3m8",
    b"e3m9",
    b"inter",
    b"intro",
    b"bunny",
    b"victor",
    b"introa",
    b"runnin",
    b"stalks",
    b"countd",
    b"betwee",
    b"doom",
    b"the_da",
    b"shawn",
    b"ddtblu",
    b"in_cit",
    b"dead",
    b"stlks2",
    b"theda2",
    b"doom2",
    b"ddtbl2",
    b"runni2",
    b"dead2",
    b"stlks3",
    b"romero",
    b"shawn2",
    b"messag",
    b"count2",
    b"ddtbl3",
    b"ampie",
    b"theda3",
    b"adrian",
    b"messg2",
    b"romer2",
    b"tense",
    b"shawn3",
    b"openin",
    b"evil",
    b"ultima",
    b"read_m",
    b"dm2ttl",
    b"dm2int",
];

/// `sfxinfo_t` (i_sound.h): the fields this engine reads. `tagname` and
/// `data` belong to the C sound mixer and are not ported.
#[derive(Clone, Copy)]
pub struct SfxInfo {
    /// `name[9]`.
    pub name: &'static [u8],
    /// `priority`.
    pub priority: i32,
    /// `link`: the index in [`Sound::sfx`] this sound is a variant of.
    pub link: Option<usize>,
    /// `pitch`.
    pub pitch: i32,
    /// `volume`.
    pub volume: i32,
    /// `usefulness`.
    pub usefulness: i32,
    /// `lumpnum`, -1 until the sound has been cached.
    pub lumpnum: i32,
}

/// The `SOUND(name, priority)` macro (sounds.h).
const fn sfx_info(name: &'static [u8], priority: i32) -> SfxInfo {
    SfxInfo {
        name,
        priority,
        link: None,
        pitch: -1,
        volume: -1,
        usefulness: 0,
        lumpnum: 0,
    }
}

/// The `SOUND_LINK(name, priority, link_id, pitch, volume)` macro.
const fn sfx_link(
    name: &'static [u8],
    priority: i32,
    link: usize,
    pitch: i32,
    volume: i32,
) -> SfxInfo {
    SfxInfo {
        name,
        priority,
        link: Some(link),
        pitch,
        volume,
        usefulness: 0,
        lumpnum: 0,
    }
}

/// `S_sfx[]` (sounds.c), in the order the `SOUND` / `SOUND_LINK` macros
/// appear in the source. `S_sfx[0]` is the unused `none` entry.
pub fn s_sfx_table() -> Vec<SfxInfo> {
    vec![
        sfx_info(b"none", 0),
        sfx_info(b"pistol", 64),
        sfx_info(b"shotgn", 64),
        sfx_info(b"sgcock", 64),
        sfx_info(b"dshtgn", 64),
        sfx_info(b"dbopn", 64),
        sfx_info(b"dbcls", 64),
        sfx_info(b"dbload", 64),
        sfx_info(b"plasma", 64),
        sfx_info(b"bfg", 64),
        sfx_info(b"sawup", 64),
        sfx_info(b"sawidl", 118),
        sfx_info(b"sawful", 64),
        sfx_info(b"sawhit", 64),
        sfx_info(b"rlaunc", 64),
        sfx_info(b"rxplod", 70),
        sfx_info(b"firsht", 70),
        sfx_info(b"firxpl", 70),
        sfx_info(b"pstart", 100),
        sfx_info(b"pstop", 100),
        sfx_info(b"doropn", 100),
        sfx_info(b"dorcls", 100),
        sfx_info(b"stnmov", 119),
        sfx_info(b"swtchn", 78),
        sfx_info(b"swtchx", 78),
        sfx_info(b"plpain", 96),
        sfx_info(b"dmpain", 96),
        sfx_info(b"popain", 96),
        sfx_info(b"vipain", 96),
        sfx_info(b"mnpain", 96),
        sfx_info(b"pepain", 96),
        sfx_info(b"slop", 78),
        sfx_info(b"itemup", 78),
        sfx_info(b"wpnup", 78),
        sfx_info(b"oof", 96),
        sfx_info(b"telept", 32),
        sfx_info(b"posit1", 98),
        sfx_info(b"posit2", 98),
        sfx_info(b"posit3", 98),
        sfx_info(b"bgsit1", 98),
        sfx_info(b"bgsit2", 98),
        sfx_info(b"sgtsit", 98),
        sfx_info(b"cacsit", 98),
        sfx_info(b"brssit", 94),
        sfx_info(b"cybsit", 92),
        sfx_info(b"spisit", 90),
        sfx_info(b"bspsit", 90),
        sfx_info(b"kntsit", 90),
        sfx_info(b"vilsit", 90),
        sfx_info(b"mansit", 90),
        sfx_info(b"pesit", 90),
        sfx_info(b"sklatk", 70),
        sfx_info(b"sgtatk", 70),
        sfx_info(b"skepch", 70),
        sfx_info(b"vilatk", 70),
        sfx_info(b"claw", 70),
        sfx_info(b"skeswg", 70),
        sfx_info(b"pldeth", 32),
        sfx_info(b"pdiehi", 32),
        sfx_info(b"podth1", 70),
        sfx_info(b"podth2", 70),
        sfx_info(b"podth3", 70),
        sfx_info(b"bgdth1", 70),
        sfx_info(b"bgdth2", 70),
        sfx_info(b"sgtdth", 70),
        sfx_info(b"cacdth", 70),
        sfx_info(b"skldth", 70),
        sfx_info(b"brsdth", 32),
        sfx_info(b"cybdth", 32),
        sfx_info(b"spidth", 32),
        sfx_info(b"bspdth", 32),
        sfx_info(b"vildth", 32),
        sfx_info(b"kntdth", 32),
        sfx_info(b"pedth", 32),
        sfx_info(b"skedth", 32),
        sfx_info(b"posact", 120),
        sfx_info(b"bgact", 120),
        sfx_info(b"dmact", 120),
        sfx_info(b"bspact", 100),
        sfx_info(b"bspwlk", 100),
        sfx_info(b"vilact", 100),
        sfx_info(b"noway", 78),
        sfx_info(b"barexp", 60),
        sfx_info(b"punch", 64),
        sfx_info(b"hoof", 70),
        sfx_info(b"metal", 70),
        sfx_info(b"tink", 60),
        sfx_link(b"chgun", 64, 1, 150, 0),
        sfx_info(b"bdopn", 100),
        sfx_info(b"bdcls", 100),
        sfx_info(b"itmbk", 100),
        sfx_info(b"flame", 32),
        sfx_info(b"flamst", 32),
        sfx_info(b"getpow", 60),
        sfx_info(b"bospit", 70),
        sfx_info(b"boscub", 70),
        sfx_info(b"bossit", 70),
        sfx_info(b"bospn", 70),
        sfx_info(b"bosdth", 70),
        sfx_info(b"manatk", 70),
        sfx_info(b"mandth", 70),
        sfx_info(b"sssit", 70),
        sfx_info(b"ssdth", 70),
        sfx_info(b"keenpn", 70),
        sfx_info(b"keendt", 70),
        sfx_info(b"skeact", 70),
        sfx_info(b"skesit", 70),
        sfx_info(b"skeatk", 70),
        sfx_info(b"radio", 60),
    ]
}

/// `channel_t` (s_sound.c).
#[derive(Clone, Copy, Default)]
pub struct Channel {
    /// `sfxinfo`: the index into [`Sound::sfx`], C's NULL is `None`.
    pub sfxinfo: Option<usize>,
    /// `origin`: the zone block standing in for C's `mobj_t *`, 0 is NULL.
    pub origin: u32,
    /// `handle`.
    pub handle: i32,
}

/// `musicinfo_t` (i_sound.h): the mutable part. `name` comes from
/// [`MUSIC_NAMES`], `data` is a zone block.
#[derive(Clone, Copy, Default)]
pub struct MusicInfo {
    /// `lumpnum`, 0 until it has been looked up.
    pub lumpnum: i32,
    /// `data`: the zone block holding the song, 0 is NULL.
    pub data: u32,
    /// `handle`: whatever [`Platform::mus_register_song`] returned.
    ///
    /// [`Platform`]: crate::Platform
    pub handle: i32,
}

/// Everything `s_sound.c` and `i_sound.c` keep global.
#[derive(Clone)]
pub struct Sound {
    /// `snd_SfxVolume` (s_sound.c): the internal 0-127 sound volume.
    pub snd_sfxvolume: i32,
    /// `channels` (s_sound.c).
    pub channels: Vec<Channel>,
    /// `S_sfx[]` (sounds.c).
    pub sfx: Vec<SfxInfo>,
    /// `S_music[]` (sounds.c).
    pub music: Vec<MusicInfo>,
    /// `mus_playing` (s_sound.c): the index into [`Sound::music`], C's NULL
    /// is `None`.
    pub mus_playing: Option<usize>,
    /// `mus_paused` (s_sound.c).
    pub mus_paused: bool,
    /// C's static `sound_module`: false while no sound module is loaded.
    pub sfx_module: bool,
    /// C's static `music_module`.
    pub music_module: bool,
    /// The `use_sfx_prefix` argument `I_InitSound` was called with. C's
    /// sound module keeps its own copy; the engine needs it to build the
    /// `ds*` lump names `I_GetSfxLumpNum` returns.
    pub sfx_prefix: bool,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            snd_sfxvolume: 0,
            channels: Vec::new(),
            sfx: s_sfx_table(),
            music: vec![MusicInfo::default(); NUMMUSIC],
            mus_playing: None,
            mus_paused: false,
            sfx_module: false,
            music_module: false,
            sfx_prefix: false,
        }
    }
}

//
// s_sound.c
//

/// `S_Init` (s_sound.c). `sfxvolume` and `musicvolume` arrive already
/// scaled by 8 from `D_DoomMain`.
pub fn s_init(eng: &mut Engine, sfxvolume: i32, musicvolume: i32) {
    // I_PrecacheSounds(S_sfx, NUMSFX).
    i_precache_sounds(eng);

    s_set_sfx_volume(eng, sfxvolume);
    s_set_music_volume(eng, musicvolume);

    // Allocating the internal channels for mixing.
    let n = usize::try_from(eng.m_config.snd_channels).unwrap_or(0);
    eng.s_sound.channels = vec![Channel::default(); n];

    // no sounds are playing, and they are not mus_paused
    eng.s_sound.mus_paused = false;

    // Note that sounds have not been cached (yet).
    for s in eng.s_sound.sfx.iter_mut().skip(1) {
        s.lumpnum = -1;
        s.usefulness = -1;
    }

    eng.i_at_exit(s_shutdown, true);
}

/// `S_Shutdown` (s_sound.c).
pub fn s_shutdown(eng: &mut Engine) {
    i_shutdown_sound(eng);
    i_shutdown_music(eng);
}

/// `S_StopChannel` (s_sound.c).
pub fn s_stop_channel(eng: &mut Engine, cnum: usize) {
    if let Some(sfx) = eng.s_sound.channels[cnum].sfxinfo {
        // stop the sound playing
        let handle = eng.s_sound.channels[cnum].handle;
        if i_sound_is_playing(eng, handle) {
            i_stop_sound(eng, handle);
        }

        // degrade usefulness of sound data
        eng.s_sound.sfx[sfx].usefulness = eng.s_sound.sfx[sfx].usefulness.wrapping_sub(1);
        eng.s_sound.channels[cnum].sfxinfo = None;
    }
}

/// `S_StopSound` (s_sound.c).
pub fn s_stop_sound(eng: &mut Engine, origin: u32) {
    let n = eng.s_sound.channels.len();
    for cnum in 0..n {
        if eng.s_sound.channels[cnum].sfxinfo.is_some()
            && eng.s_sound.channels[cnum].origin == origin
        {
            s_stop_channel(eng, cnum);
            break;
        }
    }
}

/// `S_GetChannel` (s_sound.c): -1 if none is available.
fn s_get_channel(eng: &mut Engine, origin: u32, sfxinfo: usize) -> i32 {
    let snd_channels = eng.s_sound.channels.len();
    let mut cnum = 0usize;

    // Find an open channel.
    while cnum < snd_channels {
        if eng.s_sound.channels[cnum].sfxinfo.is_none() {
            break;
        } else if origin != 0 && eng.s_sound.channels[cnum].origin == origin {
            s_stop_channel(eng, cnum);
            break;
        }
        cnum += 1;
    }

    // None available.
    if cnum == snd_channels {
        // Look for lower priority.
        let priority = eng.s_sound.sfx[sfxinfo].priority;
        while cnum < snd_channels {
            if eng.s_sound.channels[cnum]
                .sfxinfo
                .is_some_and(|s| eng.s_sound.sfx[s].priority >= priority)
            {
                break;
            }
            cnum += 1;
        }

        if cnum == snd_channels {
            // No lower priority.  Sorry, Charlie.
            return -1;
        }

        // Otherwise, kick out lower priority.
        s_stop_channel(eng, cnum);
    }

    let c = &mut eng.s_sound.channels[cnum];
    c.sfxinfo = Some(sfxinfo);
    c.origin = origin;

    cnum as i32
}

/// `S_AdjustSoundParams` (s_sound.c). Needs `mobj_t`, which is not ported
/// yet; nothing on the title screen path reaches it, because every channel
/// has a NULL `origin` until a level starts.
pub fn s_adjust_sound_params(
    _eng: &Engine,
    _listener: u32,
    _source: u32,
    _vol: &mut i32,
    _sep: &mut i32,
) -> bool {
    todo!("S_AdjustSoundParams needs mobj_t")
}

/// `S_Start` (s_sound.c): per level startup. Kills playing sounds, then
/// changes music to the level's.
pub fn s_start(eng: &mut Engine) {
    // kill all playing sounds at start of level (trust me - a good idea)
    let n = eng.s_sound.channels.len();
    for cnum in 0..n {
        if eng.s_sound.channels[cnum].sfxinfo.is_some() {
            s_stop_channel(eng, cnum);
        }
    }

    // start new music for the level
    eng.s_sound.mus_paused = false;

    let mnum = if eng.game.gamemode == GameMode::Commercial {
        MUS_RUNNIN + eng.gamemap as usize - 1
    } else {
        // Song - Who? - Where?
        #[allow(clippy::approx_constant)]
        let spmus = [
            MUS_E3M4, // American     e4m1
            MUS_E3M2, // Romero       e4m2
            MUS_E3M3, // Shawn        e4m3
            MUS_E1M5, // American     e4m4
            MUS_E2M7, // Tim          e4m5
            MUS_E2M4, // Romero       e4m6
            MUS_E2M6, // J.Anderson   e4m7 CHIRON.WAD
            MUS_E2M5, // Shawn        e4m8
            MUS_E1M9, // Tim          e4m9
        ];

        if eng.gameepisode < 4 {
            MUS_E1M1 + (eng.gameepisode as usize - 1) * 9 + eng.gamemap as usize - 1
        } else {
            spmus[eng.gamemap as usize - 1]
        }
    };

    s_change_music(eng, mnum, true);
}

/// `S_StartSound` (s_sound.c). `origin` is C's `void *`, 0 for NULL.
pub fn s_start_sound(eng: &mut Engine, origin: u32, sfx_id: usize) {
    let mut volume = eng.s_sound.snd_sfxvolume;
    let mut sep = 0i32;

    // check for bogus sound #
    if sfx_id < 1 || sfx_id >= NUMSFX {
        eng.i_error(&format!("Bad sfx #: {sfx_id}"));
    }

    // Initialize sound parameters.
    if let Some(link) = eng.s_sound.sfx[sfx_id].link {
        volume += eng.s_sound.sfx[link].volume;

        if volume < 1 {
            return;
        }

        if volume > eng.s_sound.snd_sfxvolume {
            volume = eng.s_sound.snd_sfxvolume;
        }
    }

    // Check to see if it is audible, and if not, modify the params.
    let listener = eng.game.players[eng.game.consoleplayer as usize].mo;
    if origin != 0 && origin != listener {
        let audible = s_adjust_sound_params(eng, listener, origin, &mut volume, &mut sep);

        if !audible {
            return;
        }
    } else {
        sep = NORM_SEP;
    }

    // kill old sound
    s_stop_sound(eng, origin);

    // try to find a channel
    let cnum = s_get_channel(eng, origin, sfx_id);

    if cnum < 0 {
        return;
    }
    let cnum = cnum as usize;

    // increase the usefulness
    {
        let sfx = &mut eng.s_sound.sfx[sfx_id];
        let was = sfx.usefulness;
        sfx.usefulness = sfx.usefulness.wrapping_add(1);
        if was < 0 {
            sfx.usefulness = 1;
        }
    }

    if eng.s_sound.sfx[sfx_id].lumpnum < 0 {
        let lump = i_get_sfx_lump_num(eng, sfx_id);
        eng.s_sound.sfx[sfx_id].lumpnum = lump;
    }

    eng.s_sound.channels[cnum].handle =
        i_start_sound(eng, sfx_id, cnum as i32, volume, sep);
}

/// `S_PauseSound` (s_sound.c).
pub fn s_pause_sound(eng: &mut Engine) {
    if eng.s_sound.mus_playing.is_some() && !eng.s_sound.mus_paused {
        i_pause_song(eng);
        eng.s_sound.mus_paused = true;
    }
}

/// `S_ResumeSound` (s_sound.c).
pub fn s_resume_sound(eng: &mut Engine) {
    if eng.s_sound.mus_playing.is_some() && eng.s_sound.mus_paused {
        i_resume_song(eng);
        eng.s_sound.mus_paused = false;
    }
}

/// `S_UpdateSounds` (s_sound.c).
pub fn s_update_sounds(eng: &mut Engine, listener: u32) {
    i_update_sound(eng);

    let snd_channels = eng.s_sound.channels.len();
    for cnum in 0..snd_channels {
        let Some(sfx) = eng.s_sound.channels[cnum].sfxinfo else {
            continue;
        };

        if i_sound_is_playing(eng, eng.s_sound.channels[cnum].handle) {
            // initialize parameters
            let mut volume = eng.s_sound.snd_sfxvolume;
            let mut sep = NORM_SEP;

            if eng.s_sound.sfx[sfx].link.is_some() {
                volume += eng.s_sound.sfx[sfx].volume;
                if volume < 1 {
                    s_stop_channel(eng, cnum);
                    continue;
                } else if volume > eng.s_sound.snd_sfxvolume {
                    volume = eng.s_sound.snd_sfxvolume;
                }
            }

            // check non-local sounds for distance clipping or modify params
            if eng.s_sound.channels[cnum].origin != 0 && listener != eng.s_sound.channels[cnum].origin
            {
                let handle = eng.s_sound.channels[cnum].handle;
                if s_adjust_sound_params(eng, listener, eng.s_sound.channels[cnum].origin, &mut volume, &mut sep)
                {
                    i_update_sound_params(eng, handle, volume, sep);
                } else {
                    s_stop_channel(eng, cnum);
                }
            }
        } else {
            // if channel is allocated but sound has stopped, free it
            s_stop_channel(eng, cnum);
        }
    }
}

/// `S_SetMusicVolume` (s_sound.c).
pub fn s_set_music_volume(eng: &mut Engine, volume: i32) {
    if volume < 0 || volume > 127 {
        eng.i_error(&format!("Attempt to set music volume at {volume}"));
    }

    i_set_music_volume(eng, volume);
}

/// `S_SetSfxVolume` (s_sound.c).
pub fn s_set_sfx_volume(eng: &mut Engine, volume: i32) {
    if volume < 0 || volume > 127 {
        eng.i_error(&format!("Attempt to set sfx volume at {volume}"));
    }

    eng.s_sound.snd_sfxvolume = volume;
}

/// `S_StartMusic` (s_sound.c).
pub fn s_start_music(eng: &mut Engine, m_id: usize) {
    s_change_music(eng, m_id, false);
}

/// `S_ChangeMusic` (s_sound.c).
pub fn s_change_music(eng: &mut Engine, musicnum: usize, looping: bool) {
    // The Doom IWAD file has two versions of the intro music: d_intro and
    // d_introa.  The latter is used for OPL playback.
    let mut musicnum = musicnum;
    if musicnum == MUS_INTRO
        && (eng.m_config.snd_musicdevice == SNDDEVICE_ADLIB
            || eng.m_config.snd_musicdevice == SNDDEVICE_SB)
    {
        musicnum = MUS_INTROA;
    }

    if musicnum <= MUS_NONE || musicnum >= NUMMUSIC {
        eng.i_error(&format!("Bad music number {musicnum}"));
    }

    if eng.s_sound.mus_playing == Some(musicnum) {
        // music is already playing - return
        return;
    }

    // shutdown old music
    s_stop_music(eng);

    // get lumpnum if neccessary
    if eng.s_sound.music[musicnum].lumpnum == 0 {
        let mut namebuf = [0u8; 9];
        let name = String::from_utf8_lossy(MUSIC_NAMES[musicnum]).into_owned();
        m_snprintf(&mut namebuf, &format!("d_{name}"), &[]);
        let end = namebuf.iter().position(|&c| c == 0).unwrap_or(namebuf.len());
        eng.s_sound.music[musicnum].lumpnum =
            eng.wads.get_num_for_name(&eng.zone, &namebuf[..end]);
    }
    let lumpnum = eng.s_sound.music[musicnum].lumpnum as usize;

    eng.s_sound.music[musicnum].data = eng.wads.cache_lump_num(&mut eng.zone, lumpnum, PU_STATIC);

    let length = eng.wads.lump_length(lumpnum).max(0) as usize;
    let data: Vec<u8> = eng
        .wads
        .read_lump(lumpnum)
        .map(|d| d.iter().take(length).copied().collect())
        .unwrap_or_default();

    let handle = i_register_song(eng, &data, length);
    eng.s_sound.music[musicnum].handle = handle;
    i_play_song(eng, handle, looping);

    eng.s_sound.mus_playing = Some(musicnum);
}

/// `S_MusicPlaying` (s_sound.c).
pub fn s_music_playing(eng: &mut Engine) -> bool {
    i_music_is_playing(eng)
}

/// `S_StopMusic` (s_sound.c).
pub fn s_stop_music(eng: &mut Engine) {
    if let Some(m) = eng.s_sound.mus_playing {
        if eng.s_sound.mus_paused {
            i_resume_song(eng);
        }

        i_stop_song(eng);
        i_unregister_song(eng, eng.s_sound.music[m].handle);
        eng.wads.release_lump_num(&mut eng.zone, eng.s_sound.music[m].lumpnum as usize);
        eng.s_sound.music[m].data = 0;
        eng.s_sound.mus_playing = None;
    }
}

//
// The sound half of i_sound.c.
//

/// `I_BindSoundVariables` (i_sound.c). `FEATURE_SOUND` is defined, so the
/// `use_libsamplerate` / `libsamplerate_scale` pair is bound too.
pub fn i_bind_sound_variables(eng: &mut Engine) {
    use crate::m_config::{m_bind_variable, Location};

    m_bind_variable(eng, "snd_musicdevice", Location::SndMusicdevice);
    m_bind_variable(eng, "snd_sfxdevice", Location::SndSfxdevice);
    m_bind_variable(eng, "snd_sbport", Location::SndSbport);
    m_bind_variable(eng, "snd_sbirq", Location::SndSbirq);
    m_bind_variable(eng, "snd_sbdma", Location::SndSbdma);
    m_bind_variable(eng, "snd_mport", Location::SndMport);
    m_bind_variable(eng, "snd_maxslicetime_ms", Location::SndMaxslicetimeMs);
    m_bind_variable(eng, "snd_musiccmd", Location::SndMusiccmd);
    m_bind_variable(eng, "snd_samplerate", Location::SndSamplerate);
    m_bind_variable(eng, "snd_cachesize", Location::SndCachesize);
    m_bind_variable(eng, "use_libsamplerate", Location::UseLibsamplerate);
    m_bind_variable(eng, "libsamplerate_scale", Location::LibsamplerateScale);
}

/// `I_InitSound` (i_sound.c).
pub fn i_init_sound(eng: &mut Engine, use_sfx_prefix: bool) {
    let nosound = eng.m_argv.m_check_parm("-nosound") != 0;
    let nosfx = eng.m_argv.m_check_parm("-nosfx") != 0;
    let nomusic = eng.m_argv.m_check_parm("-nomusic") != 0;

    // Initialize the sound and music subsystems.
    if !nosound && !eng.screensaver_mode {
        // This is kind of a hack. If native MIDI is enabled, set up the
        // TIMIDITY_CFG environment variable here before SDL_mixer is opened.
        if !nomusic
            && (eng.m_config.snd_musicdevice == SNDDEVICE_GENMIDI
                || eng.m_config.snd_musicdevice == SNDDEVICE_GUS)
        {
            // I_InitTimidityConfig();
        }

        if !nosfx {
            i_init_sfx_module(eng, use_sfx_prefix);
        }

        if !nomusic {
            i_init_music_module(eng);
        }
    }
}

/// `InitSfxModule` (i_sound.c). The compiled-in module list has one entry,
/// the harness's sound module, and it claims every device.
fn i_init_sfx_module(eng: &mut Engine, use_sfx_prefix: bool) {
    eng.s_sound.sfx_prefix = use_sfx_prefix;
    eng.s_sound.sfx_module = eng.platform.snd_init(use_sfx_prefix);
}

/// `InitMusicModule` (i_sound.c).
fn i_init_music_module(eng: &mut Engine) {
    eng.s_sound.music_module = true;
}

/// `I_InitMusic` (i_sound.c).
pub fn i_init_music(eng: &mut Engine) {
    if eng.s_sound.music_module {
        eng.platform.mus_init();
    }
}

/// `I_ShutdownSound` (i_sound.c).
pub fn i_shutdown_sound(eng: &mut Engine) {
    if eng.s_sound.sfx_module {
        eng.platform.snd_shutdown();
    }

    if eng.s_sound.music_module {
        eng.platform.mus_shutdown();
    }
}

/// `I_ShutdownMusic` (i_sound.c): empty in this tree.
pub fn i_shutdown_music(_eng: &mut Engine) {}

/// `I_GetSfxLumpNum` (i_sound.c). The harness's `Snd_GetSfxLumpNum` is not
/// part of the [`Platform`] trait, so the name it builds is built here.
///
/// [`Platform`]: crate::Platform
pub fn i_get_sfx_lump_num(eng: &mut Engine, sfx_id: usize) -> i32 {
    if !eng.s_sound.sfx_module {
        return 0;
    }

    let mut sfx = sfx_id;
    if let Some(link) = eng.s_sound.sfx[sfx].link {
        sfx = link;
    }

    let mut namebuf = [0u8; 9];
    let name = String::from_utf8_lossy(eng.s_sound.sfx[sfx].name).into_owned();
    if eng.s_sound.sfx_prefix {
        m_snprintf(&mut namebuf, &format!("ds{name}"), &[]);
    } else {
        m_snprintf(&mut namebuf, &name, &[]);
    }

    let end = namebuf.iter().position(|&c| c == 0).unwrap_or(namebuf.len());
    eng.wads.get_num_for_name(&eng.zone, &namebuf[..end])
}

/// `I_UpdateSound` (i_sound.c).
pub fn i_update_sound(eng: &mut Engine) {
    if eng.s_sound.sfx_module {
        eng.platform.snd_update();
    }

    if eng.s_sound.music_module {
        eng.platform.mus_poll();
    }
}

/// `CheckVolumeSeparation` (i_sound.c).
fn check_volume_separation(vol: &mut i32, sep: &mut i32) {
    *sep = if *sep < 0 {
        0
    } else if *sep > 254 {
        254
    } else {
        *sep
    };

    *vol = if *vol < 0 {
        0
    } else if *vol > 127 {
        127
    } else {
        *vol
    };
}

/// `I_UpdateSoundParams` (i_sound.c).
pub fn i_update_sound_params(eng: &mut Engine, channel: i32, vol: i32, sep: i32) {
    if !eng.s_sound.sfx_module {
        return;
    }

    let mut vol = vol;
    let mut sep = sep;
    check_volume_separation(&mut vol, &mut sep);
    eng.platform.snd_update_sound_params(channel, vol, sep);
}

/// `I_StartSound` (i_sound.c). The harness derives a sound's duration from
/// its lump inside `Snd_StartSound`, so the engine computes it here.
fn i_start_sound(eng: &mut Engine, sfx_id: usize, channel: i32, vol: i32, sep: i32) -> i32 {
    if !eng.s_sound.sfx_module {
        return 0;
    }

    let mut vol = vol;
    let mut sep = sep;
    check_volume_separation(&mut vol, &mut sep);

    let duration = sfx_duration_ms(eng, eng.s_sound.sfx[sfx_id].lumpnum.max(0) as usize);

    eng.platform
        .snd_start_sound(eng.s_sound.sfx[sfx_id].name, channel, vol, sep, duration)
}

/// `I_StopSound` (i_sound.c).
pub fn i_stop_sound(eng: &mut Engine, channel: i32) {
    if eng.s_sound.sfx_module {
        eng.platform.snd_stop_sound(channel);
    }
}

/// `I_SoundIsPlaying` (i_sound.c).
pub fn i_sound_is_playing(eng: &mut Engine, channel: i32) -> bool {
    if !eng.s_sound.sfx_module {
        return false;
    }

    eng.platform.snd_sound_is_playing(channel)
}

/// `I_PrecacheSounds` (i_sound.c).
pub fn i_precache_sounds(eng: &mut Engine) {
    if eng.s_sound.sfx_module {
        eng.platform.snd_cache_sounds();
    }
}

/// `I_SetMusicVolume` (i_sound.c).
pub fn i_set_music_volume(eng: &mut Engine, volume: i32) {
    if eng.s_sound.music_module {
        eng.platform.mus_set_music_volume(volume);
    }
}

/// `I_PauseSong` (i_sound.c).
pub fn i_pause_song(eng: &mut Engine) {
    if eng.s_sound.music_module {
        eng.platform.mus_pause();
    }
}

/// `I_ResumeSong` (i_sound.c).
pub fn i_resume_song(eng: &mut Engine) {
    if eng.s_sound.music_module {
        eng.platform.mus_resume();
    }
}

/// `I_RegisterSong` (i_sound.c).
pub fn i_register_song(eng: &mut Engine, data: &[u8], _len: usize) -> i32 {
    if !eng.s_sound.music_module {
        return 0;
    }

    eng.platform.mus_register_song(data)
}

/// `I_UnRegisterSong` (i_sound.c).
pub fn i_unregister_song(eng: &mut Engine, handle: i32) {
    if eng.s_sound.music_module {
        eng.platform.mus_unregister_song(handle);
    }
}

/// `I_PlaySong` (i_sound.c).
pub fn i_play_song(eng: &mut Engine, handle: i32, looping: bool) {
    if eng.s_sound.music_module {
        eng.platform.mus_play_song(handle, looping);
    }
}

/// `I_StopSong` (i_sound.c).
pub fn i_stop_song(eng: &mut Engine) {
    if eng.s_sound.music_module {
        eng.platform.mus_stop_song();
    }
}

/// `I_MusicIsPlaying` (i_sound.c).
pub fn i_music_is_playing(eng: &mut Engine) -> bool {
    if !eng.s_sound.music_module {
        return false;
    }

    eng.platform.mus_music_is_playing()
}

//
// helpers
//

impl Sound {
    /// The `sfx_prefix` argument `I_InitSound` was called with.
    pub fn set_sfx_prefix(&mut self, use_sfx_prefix: bool) {
        self.sfx_prefix = use_sfx_prefix;
    }
}

/// `sfx_duration_ms` (harness.c): the DMX header's sample count times 1000
/// divided by its sample rate, 0 if the lump is not a DMX sound.
fn sfx_duration_ms(eng: &Engine, lumpnum: usize) -> u32 {
    let len = eng.wads.lump_length(lumpnum);
    if len < 8 {
        return 0;
    }

    let Ok(data) = eng.wads.read_lump(lumpnum) else {
        return 0;
    };

    if data[0] != 3 || data[1] != 0 {
        return 0;
    }

    let rate = u32::from(u16::from_le_bytes([data[2], data[3]]));
    let count = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);

    if rate == 0 {
        return 0;
    }

    u32::try_from((u64::from(count) * 1000) / u64::from(rate)).unwrap_or(0)
}

/// `fixed_mul`, used by [`s_adjust_sound_params`] once `mobj_t` exists.
#[allow(dead_code)]
pub fn s_fixed_mul(a: i32, b: i32) -> i32 {
    fixed_mul(a, b)
}