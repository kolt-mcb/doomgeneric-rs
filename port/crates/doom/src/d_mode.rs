//! The game type and operational mode (d_mode.c).

use crate::d_iwad::{GameMission, GameMode};

/// `PROGRAM_PREFIX` (config.h).
pub const PROGRAM_PREFIX: &str = "doomgeneric";
/// `PACKAGE_STRING` (config.h).
pub const PACKAGE_STRING: &str = "Doom Generic 0.1";

/// `sk_noitems` (d_mode.h): the `-skill 0` hack.
pub const SK_NOITEMS: i32 = -1;
/// `sk_baby` (d_mode.h).
pub const SK_BABY: i32 = 0;
/// `sk_easy` (d_mode.h).
pub const SK_EASY: i32 = 1;
/// `sk_medium` (d_mode.h): the skill `D_DoomMain` starts on.
pub const SK_MEDIUM: i32 = 2;
/// `sk_hard` (d_mode.h).
pub const SK_HARD: i32 = 3;
/// `sk_nightmare` (d_mode.h).
pub const SK_NIGHTMARE: i32 = 4;

/// A `valid_modes` entry (d_mode.c): a mission/mode pair and the number of
/// episodes and maps it has.
pub struct ValidMode {
    /// `mission`.
    pub mission: GameMission,
    /// `mode`.
    pub mode: GameMode,
    /// `episode`.
    pub episode: i32,
    /// `map`.
    pub map: i32,
}

/// `valid_modes[]` (d_mode.c).
pub const VALID_MODES: [ValidMode; 13] = [
    ValidMode { mission: GameMission::PackChex, mode: GameMode::Shareware, episode: 1, map: 5 },
    ValidMode { mission: GameMission::Doom, mode: GameMode::Shareware, episode: 1, map: 9 },
    ValidMode { mission: GameMission::Doom, mode: GameMode::Registered, episode: 3, map: 9 },
    ValidMode { mission: GameMission::Doom, mode: GameMode::Retail, episode: 4, map: 9 },
    ValidMode { mission: GameMission::Doom2, mode: GameMode::Commercial, episode: 1, map: 32 },
    ValidMode { mission: GameMission::PackTnt, mode: GameMode::Commercial, episode: 1, map: 32 },
    ValidMode { mission: GameMission::PackPlut, mode: GameMode::Commercial, episode: 1, map: 32 },
    ValidMode { mission: GameMission::PackHacx, mode: GameMode::Commercial, episode: 1, map: 32 },
    ValidMode { mission: GameMission::Heretic, mode: GameMode::Shareware, episode: 1, map: 9 },
    ValidMode { mission: GameMission::Heretic, mode: GameMode::Registered, episode: 3, map: 9 },
    ValidMode { mission: GameMission::Heretic, mode: GameMode::Retail, episode: 5, map: 9 },
    ValidMode { mission: GameMission::Hexen, mode: GameMode::Commercial, episode: 1, map: 60 },
    ValidMode { mission: GameMission::Strife, mode: GameMode::Commercial, episode: 1, map: 34 },
];

/// `D_ValidGameMode`: is this mission/mode combination playable?
pub fn d_valid_game_mode(mission: GameMission, mode: GameMode) -> bool {
    VALID_MODES
        .iter()
        .any(|m| m.mode == mode && m.mission == mission)
}

/// `D_GetGameMode`: the mode a mission is played in, or `indetermined`.
pub fn d_get_game_mode(mission: GameMission) -> GameMode {
    for m in &VALID_MODES {
        if m.mission == mission {
            return m.mode;
        }
    }

    GameMode::Indetermined
}

/// `D_ValidEpisodeMap`.
pub fn d_valid_episode_map(mission: GameMission, episode: i32, map: i32) -> bool {
    for m in &VALID_MODES {
        if m.mission != mission {
            continue;
        }

        if episode >= 1 && episode <= m.episode && map >= 1 && map <= m.map {
            return true;
        }
    }

    false
}

/// `D_IsEpisodeMap`: does this mission use `ExMy` rather than `MAPxy`?
pub fn d_is_episode_map(mission: GameMission) -> bool {
    matches!(mission, GameMission::Doom | GameMission::Heretic | GameMission::PackChex)
}

/// `D_GameMissionString`.
pub fn d_game_mission_string(mission: GameMission) -> &'static str {
    match mission {
        GameMission::None => "none",
        GameMission::Doom => "doom",
        GameMission::Doom2 => "doom2",
        GameMission::PackTnt => "tnt",
        GameMission::PackPlut => "plutonia",
        GameMission::PackHacx => "hacx",
        GameMission::PackChex => "chex",
        GameMission::Heretic => "heretic",
        GameMission::Hexen => "hexen",
        GameMission::Strife => "strife",
    }
}

/// `GameVersion_t` (d_mode.h).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum GameVersion {
    /// `exe_doom_1_2`.
    ExeDoom12,
    /// `exe_doom_1_666`.
    ExeDoom1666,
    /// `exe_doom_1_7`.
    ExeDoom17,
    /// `exe_doom_1_8`.
    ExeDoom18,
    /// `exe_doom_1_9`.
    ExeDoom19,
    /// `exe_hacx`.
    ExeHacx,
    /// `exe_ultimate`.
    ExeUltimate,
    /// `exe_final`.
    ExeFinal,
    /// `exe_final2`: what `gameversion` holds in `doomstat.c` until
    /// `InitGameVersion` has picked one.
    #[default]
    ExeFinal2,
    /// `exe_chex`.
    ExeChex,
    /// `exe_heretic_1_3`.
    ExeHeretic13,
    /// `exe_hexen_1_1`.
    ExeHexen11,
    /// `exe_strife_1_2`.
    ExeStrife12,
    /// `exe_strife_1_31`.
    ExeStrife131,
}

/// A `gameversions[]` entry (d_main.c): the `-gameversion` names and the
/// `GameVersion_t` each selects.
pub struct GameVersionEntry {
    /// The human readable name `PrintGameVersion` reports.
    pub name: &'static str,
    /// The `-gameversion` argument.
    pub cmdline: &'static str,
    /// The version it selects.
    pub version: GameVersion,
}

/// `gameversions[]` (d_main.c).
pub const GAME_VERSIONS: [GameVersionEntry; 9] = [
    GameVersionEntry { name: "Doom 1.666", cmdline: "1.666", version: GameVersion::ExeDoom1666 },
    GameVersionEntry { name: "Doom 1.7/1.7a", cmdline: "1.7", version: GameVersion::ExeDoom17 },
    GameVersionEntry { name: "Doom 1.8", cmdline: "1.8", version: GameVersion::ExeDoom18 },
    GameVersionEntry { name: "Doom 1.9", cmdline: "1.9", version: GameVersion::ExeDoom19 },
    GameVersionEntry { name: "Hacx", cmdline: "hacx", version: GameVersion::ExeHacx },
    GameVersionEntry { name: "Ultimate Doom", cmdline: "ultimate", version: GameVersion::ExeUltimate },
    GameVersionEntry { name: "Final Doom", cmdline: "final", version: GameVersion::ExeFinal },
    GameVersionEntry { name: "Final Doom (alt)", cmdline: "final2", version: GameVersion::ExeFinal2 },
    GameVersionEntry { name: "Chex Quest", cmdline: "chex", version: GameVersion::ExeChex },
];

/// `D_GameVersionString` (d_mode.c).
pub fn d_game_version_string(version: GameVersion) -> &'static str {
    match version {
        GameVersion::ExeDoom12 => "doom 1.2",
        GameVersion::ExeDoom1666 => "doom 1.666",
        GameVersion::ExeDoom17 => "doom 1.7/1.7a",
        GameVersion::ExeDoom18 => "doom 1.8",
        GameVersion::ExeDoom19 => "doom 1.9",
        GameVersion::ExeHacx => "hacx",
        GameVersion::ExeUltimate => "ultimate doom",
        GameVersion::ExeFinal => "final doom",
        GameVersion::ExeFinal2 => "final doom (alt)",
        GameVersion::ExeChex => "chex quest",
        GameVersion::ExeHeretic13 => "heretic 1.3",
        GameVersion::ExeHexen11 => "hexen 1.1",
        GameVersion::ExeStrife12 => "strife 1.2",
        GameVersion::ExeStrife131 => "strife 1.31",
    }
}

/// `D_ValidGameVersion` (d_mode.c).
pub fn d_valid_game_version(mission: GameMission, version: GameVersion) -> bool {
    match mission {
        GameMission::Doom => matches!(
            version,
            GameVersion::ExeDoom12
                | GameVersion::ExeDoom1666
                | GameVersion::ExeDoom17
                | GameVersion::ExeDoom18
                | GameVersion::ExeDoom19
                | GameVersion::ExeUltimate
        ),
        GameMission::Doom2 => matches!(
            version,
            GameVersion::ExeFinal | GameVersion::ExeFinal2
        ),
        GameMission::PackTnt | GameMission::PackPlut => {
            matches!(version, GameVersion::ExeFinal | GameVersion::ExeFinal2)
        }
        GameMission::PackHacx => version == GameVersion::ExeHacx,
        GameMission::PackChex => version == GameVersion::ExeChex,
        GameMission::Heretic => matches!(version, GameVersion::ExeHeretic13),
        GameMission::Hexen => matches!(version, GameVersion::ExeHexen11),
        GameMission::Strife => {
            matches!(version, GameVersion::ExeStrife12 | GameVersion::ExeStrife131)
        }
        GameMission::None => false,
    }
}