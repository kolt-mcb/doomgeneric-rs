//! `d_iwad.c`: search for and locate an IWAD file, and initialize according
//! to the IWAD type.
//!
//! C keeps `iwad_dirs`, `num_iwad_dirs` and `iwad_dirs_built` as file-scope
//! variables; here they are the fields of [`Iwad`]. `GameMission_t` and
//! `GameMode_t` come from d_mode.h, which is not ported yet, so those enums
//! live here. `DEH_String` is the identity (FEATURE_DEHACKED is undefined),
//! and the `ORIGCODE` branches — DOOMWADDIR, DOOMWADPATH, the Windows
//! registry search — compile out (config.h undefines ORIGCODE).

use crate::engine::Engine;
use crate::m_config::{
    DIR_SEPARATOR, DIR_SEPARATOR_S, m_file_exists, m_snprintf, m_string_join, SnprintfArg,
};

/// `GameMission_t` (d_mode.h).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum GameMission {
    /// `doom`.
    #[default]
    Doom,
    /// `doom2`.
    Doom2,
    /// `pack_tnt`.
    PackTnt,
    /// `pack_plut`.
    PackPlut,
    /// `pack_chex`.
    PackChex,
    /// `pack_hacx`.
    PackHacx,
    /// `heretic`.
    Heretic,
    /// `hexen`.
    Hexen,
    /// `strife`.
    Strife,
    /// `none`.
    None,
}

/// `GameMode_t` (d_mode.h).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    /// `shareware`.
    Shareware,
    /// `registered`.
    Registered,
    /// `commercial`.
    Commercial,
    /// `retail`.
    Retail,
    /// `indetermined`.
    Indetermined,
}

/// `IWAD_MASK_DOOM` (d_iwad.h).
pub const IWAD_MASK_DOOM: i32 = (1i32 << (GameMission::Doom as i32))
    | (1i32 << (GameMission::Doom2 as i32))
    | (1i32 << (GameMission::PackTnt as i32))
    | (1i32 << (GameMission::PackPlut as i32))
    | (1i32 << (GameMission::PackChex as i32))
    | (1i32 << (GameMission::PackHacx as i32));

/// `IWAD_MASK_HERETIC` (d_iwad.h).
pub const IWAD_MASK_HERETIC: i32 = 1i32 << (GameMission::Heretic as i32);

/// `IWAD_MASK_HEXEN` (d_iwad.h).
pub const IWAD_MASK_HEXEN: i32 = 1i32 << (GameMission::Hexen as i32);

/// `IWAD_MASK_STRIFE` (d_iwad.h).
pub const IWAD_MASK_STRIFE: i32 = 1i32 << (GameMission::Strife as i32);

/// `iwad_t` (d_iwad.h).
#[derive(Clone, Copy)]
pub struct IwadEntry {
    /// The file name of the IWAD.
    pub name: &'static str,
    /// The game mission the IWAD belongs to.
    pub mission: GameMission,
    /// The game mode the IWAD represents.
    pub mode: GameMode,
    /// The description of the IWAD.
    pub description: &'static str,
}

/// `iwads[]` (d_iwad.c).
pub const IWADS: &[IwadEntry] = &[
    IwadEntry {
        name: "doom2.wad",
        mission: GameMission::Doom2,
        mode: GameMode::Commercial,
        description: "Doom II",
    },
    IwadEntry {
        name: "plutonia.wad",
        mission: GameMission::PackPlut,
        mode: GameMode::Commercial,
        description: "Final Doom: Plutonia Experiment",
    },
    IwadEntry {
        name: "tnt.wad",
        mission: GameMission::PackTnt,
        mode: GameMode::Commercial,
        description: "Final Doom: TNT: Evilution",
    },
    IwadEntry {
        name: "doom.wad",
        mission: GameMission::Doom,
        mode: GameMode::Retail,
        description: "Doom",
    },
    IwadEntry {
        name: "doom1.wad",
        mission: GameMission::Doom,
        mode: GameMode::Shareware,
        description: "Doom Shareware",
    },
    IwadEntry {
        name: "chex.wad",
        mission: GameMission::PackChex,
        mode: GameMode::Shareware,
        description: "Chex Quest",
    },
    IwadEntry {
        name: "hacx.wad",
        mission: GameMission::PackHacx,
        mode: GameMode::Commercial,
        description: "Hacx",
    },
    IwadEntry {
        name: "freedm.wad",
        mission: GameMission::Doom2,
        mode: GameMode::Commercial,
        description: "FreeDM",
    },
    IwadEntry {
        name: "freedoom2.wad",
        mission: GameMission::Doom2,
        mode: GameMode::Commercial,
        description: "Freedoom: Phase 2",
    },
    IwadEntry {
        name: "freedoom1.wad",
        mission: GameMission::Doom,
        mode: GameMode::Retail,
        description: "Freedoom: Phase 1",
    },
    IwadEntry {
        name: "heretic.wad",
        mission: GameMission::Heretic,
        mode: GameMode::Retail,
        description: "Heretic",
    },
    IwadEntry {
        name: "heretic1.wad",
        mission: GameMission::Heretic,
        mode: GameMode::Shareware,
        description: "Heretic Shareware",
    },
    IwadEntry {
        name: "hexen.wad",
        mission: GameMission::Hexen,
        mode: GameMode::Commercial,
        description: "Hexen",
    },
    // { "strife0.wad",  strife,    commercial, "Strife" }, // haleyjd: STRIFE-FIXME
    IwadEntry {
        name: "strife1.wad",
        mission: GameMission::Strife,
        mode: GameMode::Commercial,
        description: "Strife",
    },
];

// Array of locations to search for IWAD files
//
// "128 IWAD search directories should be enough for anybody".

/// `MAX_IWAD_DIRS` (d_iwad.c).
const MAX_IWAD_DIRS: i32 = 128;

/// `FILES_DIR` (config.h).
const FILES_DIR: &str = ".";

/// The file globals of `d_iwad.c`.
#[derive(Default, Clone)]
pub struct Iwad {
    /// `iwad_dirs_built`.
    pub iwad_dirs_built: bool,
    /// `iwad_dirs`: the locations searched for IWAD files.
    pub iwad_dirs: Vec<String>,
    /// `num_iwad_dirs`, i.e. the length of `iwad_dirs`.
    pub num_iwad_dirs: i32,
}

/// `AddIWADDir`. C stores the caller's string; the entry owns a copy.
fn add_iwad_dir(eng: &mut Engine, dir: &str) {
    if eng.d_iwad.num_iwad_dirs < MAX_IWAD_DIRS {
        eng.d_iwad.iwad_dirs.push(dir.to_string());
        eng.d_iwad.num_iwad_dirs = eng.d_iwad.num_iwad_dirs.wrapping_add(1);
    }
}

/// `DirIsFile`: true when `path` is a path that ends in a file named
/// `filename`.
fn dir_is_file(path: &str, filename: &str) -> bool {
    let path_len = path.len();
    let filename_len = filename.len();

    path_len >= filename_len.wrapping_add(1)
        && path.as_bytes()[path_len.wrapping_sub(filename_len).wrapping_sub(1)]
            == DIR_SEPARATOR as u8
        && path[path_len.wrapping_sub(filename_len)..].eq_ignore_ascii_case(filename)
}

/// `CheckDirectoryHasIWAD`: the full path of `iwadname` inside `dir`, when
/// that file exists. C returns a fresh allocation or NULL; here the result
/// is owned or None.
fn check_directory_has_iwad(dir: &str, iwadname: &str) -> Option<String> {
    // As a special case, the "directory" may refer directly to an
    // IWAD file if the path comes from DOOMWADDIR or DOOMWADPATH.

    if dir_is_file(dir, iwadname) && m_file_exists(dir) {
        return Some(dir.to_string());
    }

    // Construct the full path to the IWAD if it is located in
    // this directory, and check if it exists.

    let filename = if dir == "." {
        iwadname.to_string()
    } else {
        m_string_join(&[dir, DIR_SEPARATOR_S, iwadname])
    };

    let mut buf = vec![0u8; filename.len().wrapping_add(32)];
    let written =
        m_snprintf(&mut buf, "Trying IWAD file:%s\n", &[SnprintfArg::Str(&filename)]);
    print!("{}", String::from_utf8_lossy(&buf[..written.max(0) as usize]));

    if m_file_exists(&filename) {
        return Some(filename);
    }

    None
}

/// `SearchDirectoryForIWAD`: the location of an IWAD matching `mask` inside
/// `dir`; `*mission` is set exactly where C sets it, on success only.
fn search_directory_for_iwad(dir: &str, mask: i32, mission: &mut GameMission) -> Option<String> {
    for entry in IWADS {
        if ((1i32 << (entry.mission as i32)) & mask) == 0 {
            continue;
        }

        // DEH_String is the identity: FEATURE_DEHACKED is undefined.

        let filename = check_directory_has_iwad(dir, entry.name);

        if let Some(filename) = filename {
            *mission = entry.mission;

            return Some(filename);
        }
    }

    None
}

/// `IdentifyIWADByName`: the mission of an IWAD named by `-iwad`, taken from
/// its file name.
fn identify_iwad_by_name(name: &str, mask: i32) -> GameMission {
    let name = match name.rfind(DIR_SEPARATOR) {
        Some(p) => &name[(p + DIR_SEPARATOR.len_utf8())..],
        None => name,
    };

    let mut mission = GameMission::None;

    for entry in IWADS {
        // Check if the filename is this IWAD name.

        // Only use supported missions:

        if ((1i32 << (entry.mission as i32)) & mask) == 0 {
            continue;
        }

        // Check if it ends in this IWAD name.

        if name.eq_ignore_ascii_case(entry.name) {
            mission = entry.mission;
            break;
        }
    }

    mission
}

/// `BuildIWADDirList`. The `ORIGCODE` body — the `iwad_dirs_built` guard,
/// DOOMWADDIR, DOOMWADPATH and the registry search — compiles out; the live
/// branch appends `FILES_DIR` on every call, and the guard variable is kept
/// but never read again.
fn build_iwad_dir_list(eng: &mut Engine) {
    add_iwad_dir(eng, FILES_DIR);

    // Don't run this function again.

    eng.d_iwad.iwad_dirs_built = true;
}

/// `D_FindWADByName`: search the WAD search paths for a WAD with a specific
/// filename. C returns the caller's string when `name` exists as given and a
/// fresh allocation otherwise; here the result is always owned.
pub fn d_find_wad_by_name(eng: &mut Engine, name: &str) -> Option<String> {
    // Absolute path?

    if m_file_exists(name) {
        return Some(name.to_string());
    }

    build_iwad_dir_list(eng);

    // Search through all IWAD paths for a file with the given name.

    let mut i = 0i32;
    while i < eng.d_iwad.num_iwad_dirs {
        let dir: &str = &eng.d_iwad.iwad_dirs[i as usize];

        // As a special case, if this is in DOOMWADDIR or DOOMWADPATH,
        // the "directory" may actually refer directly to an IWAD
        // file.

        if dir_is_file(dir, name) && m_file_exists(dir) {
            return Some(dir.to_string());
        }

        // Construct a string for the full path

        let path = m_string_join(&[dir, DIR_SEPARATOR_S, name]);

        if m_file_exists(&path) {
            return Some(path);
        }

        i = i.wrapping_add(1);
    }

    // File not found

    None
}

/// `D_TryFindWADByName`: search for a WAD by its filename, or pass the
/// filename through when it is not found.
pub fn d_try_find_wad_by_name(eng: &mut Engine, filename: &str) -> String {
    match d_find_wad_by_name(eng, filename) {
        Some(result) => result,
        None => filename.to_string(),
    }
}

/// `D_FindIWAD`: check the availability of IWAD files by name, to determine
/// whether registered/commercial features should be executed (notably
/// loading PWADs).
pub fn d_find_iwad(eng: &mut Engine, mask: i32, mission: &mut GameMission) -> Option<String> {
    // Check for the -iwad parameter

    let iwadparm = eng.m_argv.m_check_parm_with_args("-iwad", 1);

    if iwadparm != 0 {
        // Search through IWAD dirs for an IWAD with the given name.

        let iwadfile = eng.m_argv.myargv[iwadparm.wrapping_add(1) as usize].clone();

        let result = d_find_wad_by_name(eng, &iwadfile);

        let result = match result {
            Some(result) => result,
            None => eng.i_error(&format!("IWAD file '{iwadfile}' not found!")),
        };

        *mission = identify_iwad_by_name(&result, mask);

        return Some(result);
    }

    // Search through the list and look for an IWAD

    let mut buf = [0u8; 64];
    let written = m_snprintf(&mut buf, "-iwad not specified, trying a few iwad names\n", &[]);
    print!("{}", String::from_utf8_lossy(&buf[..written.max(0) as usize]));

    build_iwad_dir_list(eng);

    let mut result = None;

    let mut i = 0i32;
    while result.is_none() && i < eng.d_iwad.num_iwad_dirs {
        let dir: &str = &eng.d_iwad.iwad_dirs[i as usize];
        result = search_directory_for_iwad(dir, mask, mission);
        i = i.wrapping_add(1);
    }

    result
}

/// `D_FindAllIWADs`: every IWAD in the search path matching `mask`, as
/// indices into [`IWADS`] — C's pointers into the static table and its NULL
/// terminator become the vector and its end.
pub fn d_find_all_iwads(eng: &mut Engine, mask: i32) -> Vec<usize> {
    let mut result: Vec<usize> = Vec::new();

    // Try to find all IWADs

    for (i, entry) in IWADS.iter().enumerate() {
        if ((1i32 << (entry.mission as i32)) & mask) == 0 {
            continue;
        }

        if d_find_wad_by_name(eng, entry.name).is_some() {
            result.push(i);
        }
    }

    // End of list

    result
}

/// `D_SaveGameIWADName`: the IWAD name used for savegames. This determines
/// the directory the savegame files get put into.
pub fn d_save_game_iwad_name(gamemission: GameMission) -> &'static str {
    // Determine the IWAD name to use for savegames.
    // This determines the directory the savegame files get put into.
    //
    // Note that we match on gamemission rather than on IWAD name.
    // This ensures that doom1.wad and doom.wad saves are stored
    // in the same place.

    for entry in IWADS {
        if gamemission == entry.mission {
            return entry.name;
        }
    }

    // Default fallback:

    "unknown.wad"
}

/// `D_SuggestIWADName`.
pub fn d_suggest_iwad_name(mission: GameMission, mode: GameMode) -> &'static str {
    for entry in IWADS {
        if entry.mission == mission && entry.mode == mode {
            return entry.name;
        }
    }

    "unknown.wad"
}

/// `D_SuggestGameName`.
pub fn d_suggest_game_name(mission: GameMission, mode: GameMode) -> &'static str {
    for entry in IWADS {
        if entry.mission == mission && (mode == GameMode::Indetermined || entry.mode == mode) {
            return entry.description;
        }
    }

    "Unknown game?"
}