//! `m_misc.c`, `m_config.c` and `m_controls.c`: the string and file helpers,
//! the configuration file interface and the control bindings.
//!
//! C keeps the `m_controls.c` globals, `configdir`, the two `default_collection_t`s
//! and `default_main_config` / `default_extra_config` as file-scope variables
//! and reaches a variable's value through a `void *` stored in its
//! `default_t.location`. Here every one of those globals is a field of
//! [`Misc`], and a `default_t` names its variable by a [`Location`] enum
//! variant instead of holding a pointer, so [`Location::get`] and
//! [`Location::set`] stand in for C's `* (int *) def->location`.
//!
//! [`Location`] does cover the `DEFAULT_STRING` and `DEFAULT_FLOAT` variables
//! this tree binds — `chatmacro0..9`, `snd_musiccmd` and
//! `libsamplerate_scale` — but their values are only ever written to the
//! defaults: the internal `set_variable` leaves those locations as no-ops and
//! the string and float getters are `todo!()`, so a configuration file that
//! overrides them is ignored. Nothing on the title path reads them back.
//!
//! The three `#if ORIGCODE` bodies (`SaveDefaultCollection`,
//! `LoadDefaultCollection` and the `M_GetSaveGameDir` top-directory branch)
//! are empty, because doomgeneric builds with `ORIGCODE` undefined.
//! `M_OEMToUTF8` is `#ifdef _WIN32` and is not ported.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};

use crate::doomkeys::{
    KEY_BACKSPACE, KEY_CAPSLOCK, KEY_DEL, KEY_DOWNARROW, KEY_END, KEY_ENTER, KEY_EQUALS,
    KEY_ESCAPE, KEY_F1, KEY_F10, KEY_F11, KEY_F12, KEY_F2, KEY_F3, KEY_F4, KEY_F5, KEY_F6, KEY_F7,
    KEY_F8, KEY_F9, KEY_FIRE, KEY_HOME, KEY_INS, KEY_LEFTARROW, KEY_MINUS, KEY_PAUSE, KEY_PRTSCR,
    KEY_PGDN, KEY_PGUP, KEY_RIGHTARROW, KEY_RALT, KEY_RCTRL, KEY_RSHIFT, KEY_SCRLCK, KEY_STRAFE_L,
    KEY_STRAFE_R, KEY_TAB, KEY_UPARROW, KEY_USE, KEYP_5, KEYP_MULTIPLY, KEYP_PLUS,
};
use crate::engine::Engine;
use crate::z_zone::PU_STATIC;

/// `DIR_SEPARATOR` (doomtype.h): the Linux build uses `/`.
pub const DIR_SEPARATOR: char = '/';
/// `DIR_SEPARATOR_S` (doomtype.h).
pub const DIR_SEPARATOR_S: &str = "/";

/// `NUM_VIRTUAL_BUTTONS` (i_joystick.h:25).
pub const NUM_VIRTUAL_BUTTONS: usize = 10;

/// `default_type_t`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefaultType {
    Int,
    IntHex,
    String,
    Float,
    Key,
}

/// Which `default_collection_t` a variable was found in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Collection {
    Doom,
    Extra,
}

/// `default_t`: one configuration file variable.
#[derive(Clone)]
pub struct Default {
    /// `default_t.name`.
    pub name: String,
    /// `default_t.location`: `NULL` until [`m_bind_variable`] sets it.
    pub location: Option<Location>,
    /// `default_t.type`.
    pub r#type: DefaultType,
    /// `default_t.untranslated`.
    pub untranslated: i32,
    /// `default_t.original_translated`.
    pub original_translated: i32,
    /// `default_t.bound`.
    pub bound: bool,
}

/// `default_collection_t`.
#[derive(Clone)]
pub struct DefaultCollection {
    /// `default_collection_t.defaults`.
    pub defaults: Vec<Default>,
    /// `default_collection_t.numdefaults`, i.e. `arrlen` of the list.
    pub numdefaults: i32,
    /// `default_collection_t.filename`.
    pub filename: String,
}

/// Where a bound variable lives inside [`Misc`]: the Rust form of C's
/// `void *location`, one variant per `m_controls.c` global.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Location {
    KeyRight,
    KeyLeft,
    KeyUp,
    KeyDown,
    KeyStrafeleft,
    KeyStraferight,
    KeyFire,
    KeyUse,
    KeyStrafe,
    KeySpeed,
    KeyFlyup,
    KeyFlydown,
    KeyFlycenter,
    KeyLookup,
    KeyLookdown,
    KeyLookcenter,
    KeyInvleft,
    KeyInvright,
    KeyUseartifact,
    KeyJump,
    KeyArtiAll,
    KeyArtiHealth,
    KeyArtiPoisonbag,
    KeyArtiBlastradius,
    KeyArtiTeleport,
    KeyArtiTeleportother,
    KeyArtiEgg,
    KeyArtiInvulnerability,
    KeyUsehealth,
    KeyInvquery,
    KeyMission,
    KeyInvpop,
    KeyInvkey,
    KeyInvhome,
    KeyInvend,
    KeyInvuse,
    KeyInvdrop,
    Mousebfire,
    Mousebstrafe,
    Mousebforward,
    Mousebjump,
    Mousebstrafeleft,
    Mousebstraferight,
    Mousebbackward,
    Mousebuse,
    Mousebprevweapon,
    Mousebnextweapon,
    KeyMessageRefresh,
    KeyPause,
    KeyDemoQuit,
    KeySpy,
    KeyMultiMsg,
    KeyMultiMsgPlayer(usize),
    KeyWeapon1,
    KeyWeapon2,
    KeyWeapon3,
    KeyWeapon4,
    KeyWeapon5,
    KeyWeapon6,
    KeyWeapon7,
    KeyWeapon8,
    KeyPrevweapon,
    KeyNextweapon,
    KeyMapNorth,
    KeyMapSouth,
    KeyMapEast,
    KeyMapWest,
    KeyMapZoomin,
    KeyMapZoomout,
    KeyMapToggle,
    KeyMapMaxzoom,
    KeyMapFollow,
    KeyMapGrid,
    KeyMapMark,
    KeyMapClearmark,
    KeyMenuActivate,
    KeyMenuUp,
    KeyMenuDown,
    KeyMenuLeft,
    KeyMenuRight,
    KeyMenuBack,
    KeyMenuForward,
    KeyMenuConfirm,
    KeyMenuAbort,
    KeyMenuHelp,
    KeyMenuSave,
    KeyMenuLoad,
    KeyMenuVolume,
    KeyMenuDetail,
    KeyMenuQsave,
    KeyMenuEndgame,
    KeyMenuMessages,
    KeyMenuQload,
    KeyMenuQuit,
    KeyMenuGamma,
    KeyMenuIncscreen,
    KeyMenuDecscreen,
    KeyMenuScreenshot,
    Joybfire,
    Joybstrafe,
    Joybuse,
    Joybspeed,
    Joybstrafeleft,
    Joybstraferight,
    Joybjump,
    Joybprevweapon,
    Joybnextweapon,
    Joybmenu,
    DclickUse,
    MouseSensitivity,
    SfxVolume,
    MusicVolume,
    ShowMessages,
    Screenblocks,
    Screensize,
    Detaillevel,
    SndChannels,
    SndMusicdevice,
    SndSfxdevice,
    ShowEndoom,
    VanillaSavegameLimit,
    VanillaDemoLimit,
    /// `&snd_musiccmd` (i_sound.c): a `char *`, which the integer accessors
    /// below cannot represent.
    SndMusiccmd,
    /// `&libsamplerate_scale` (i_sdlsound.c): a `float`, which the integer
    /// accessors below cannot represent.
    LibsamplerateScale,
    SndSbport,
    SndSbirq,
    SndSbdma,
    SndMport,
    SndMaxslicetimeMs,
    SndSamplerate,
    SndCachesize,
    UseLibsamplerate,
    UseJoystick,
    JoystickIndex,
    JoystickXAxis,
    JoystickYAxis,
    JoystickStrafeAxis,
    JoystickXInvert,
    JoystickYInvert,
    JoystickStrafeInvert,
    JoystickPhysicalButton(usize),
    /// `&chat_macros[i]` (hu_stuff.c): a `char *`, which the integer
    /// accessors below cannot represent.
    ChatMacro(usize),
}

impl Location {
    /// `* (int *) def->location`.
    pub fn get(self, misc: &Misc) -> i32 {
        match self {
            Location::KeyRight => misc.key_right,
            Location::KeyLeft => misc.key_left,
            Location::KeyUp => misc.key_up,
            Location::KeyDown => misc.key_down,
            Location::KeyStrafeleft => misc.key_strafeleft,
            Location::KeyStraferight => misc.key_straferight,
            Location::KeyFire => misc.key_fire,
            Location::KeyUse => misc.key_use,
            Location::KeyStrafe => misc.key_strafe,
            Location::KeySpeed => misc.key_speed,
            Location::KeyFlyup => misc.key_flyup,
            Location::KeyFlydown => misc.key_flydown,
            Location::KeyFlycenter => misc.key_flycenter,
            Location::KeyLookup => misc.key_lookup,
            Location::KeyLookdown => misc.key_lookdown,
            Location::KeyLookcenter => misc.key_lookcenter,
            Location::KeyInvleft => misc.key_invleft,
            Location::KeyInvright => misc.key_invright,
            Location::KeyUseartifact => misc.key_useartifact,
            Location::KeyJump => misc.key_jump,
            Location::KeyArtiAll => misc.key_arti_all,
            Location::KeyArtiHealth => misc.key_arti_health,
            Location::KeyArtiPoisonbag => misc.key_arti_poisonbag,
            Location::KeyArtiBlastradius => misc.key_arti_blastradius,
            Location::KeyArtiTeleport => misc.key_arti_teleport,
            Location::KeyArtiTeleportother => misc.key_arti_teleportother,
            Location::KeyArtiEgg => misc.key_arti_egg,
            Location::KeyArtiInvulnerability => misc.key_arti_invulnerability,
            Location::KeyUsehealth => misc.key_use_health,
            Location::KeyInvquery => misc.key_inv_query,
            Location::KeyMission => misc.key_mission,
            Location::KeyInvpop => misc.key_inv_pop,
            Location::KeyInvkey => misc.key_inv_key,
            Location::KeyInvhome => misc.key_inv_home,
            Location::KeyInvend => misc.key_inv_end,
            Location::KeyInvuse => misc.key_inv_use,
            Location::KeyInvdrop => misc.key_inv_drop,
            Location::Mousebfire => misc.mouseb_fire,
            Location::Mousebstrafe => misc.mouseb_strafe,
            Location::Mousebforward => misc.mouseb_forward,
            Location::Mousebjump => misc.mouseb_jump,
            Location::Mousebstrafeleft => misc.mouseb_strafeleft,
            Location::Mousebstraferight => misc.mouseb_straferight,
            Location::Mousebbackward => misc.mouseb_backward,
            Location::Mousebuse => misc.mouseb_use,
            Location::Mousebprevweapon => misc.mouseb_prevweapon,
            Location::Mousebnextweapon => misc.mouseb_nextweapon,
            Location::KeyMessageRefresh => misc.key_message_refresh,
            Location::KeyPause => misc.key_pause,
            Location::KeyDemoQuit => misc.key_demo_quit,
            Location::KeySpy => misc.key_spy,
            Location::KeyMultiMsg => misc.key_multi_msg,
            Location::KeyMultiMsgPlayer(index) => misc.key_multi_msgplayer[index],
            Location::KeyWeapon1 => misc.key_weapon1,
            Location::KeyWeapon2 => misc.key_weapon2,
            Location::KeyWeapon3 => misc.key_weapon3,
            Location::KeyWeapon4 => misc.key_weapon4,
            Location::KeyWeapon5 => misc.key_weapon5,
            Location::KeyWeapon6 => misc.key_weapon6,
            Location::KeyWeapon7 => misc.key_weapon7,
            Location::KeyWeapon8 => misc.key_weapon8,
            Location::KeyPrevweapon => misc.key_prevweapon,
            Location::KeyNextweapon => misc.key_nextweapon,
            Location::KeyMapNorth => misc.key_map_north,
            Location::KeyMapSouth => misc.key_map_south,
            Location::KeyMapEast => misc.key_map_east,
            Location::KeyMapWest => misc.key_map_west,
            Location::KeyMapZoomin => misc.key_map_zoomin,
            Location::KeyMapZoomout => misc.key_map_zoomout,
            Location::KeyMapToggle => misc.key_map_toggle,
            Location::KeyMapMaxzoom => misc.key_map_maxzoom,
            Location::KeyMapFollow => misc.key_map_follow,
            Location::KeyMapGrid => misc.key_map_grid,
            Location::KeyMapMark => misc.key_map_mark,
            Location::KeyMapClearmark => misc.key_map_clearmark,
            Location::KeyMenuActivate => misc.key_menu_activate,
            Location::KeyMenuUp => misc.key_menu_up,
            Location::KeyMenuDown => misc.key_menu_down,
            Location::KeyMenuLeft => misc.key_menu_left,
            Location::KeyMenuRight => misc.key_menu_right,
            Location::KeyMenuBack => misc.key_menu_back,
            Location::KeyMenuForward => misc.key_menu_forward,
            Location::KeyMenuConfirm => misc.key_menu_confirm,
            Location::KeyMenuAbort => misc.key_menu_abort,
            Location::KeyMenuHelp => misc.key_menu_help,
            Location::KeyMenuSave => misc.key_menu_save,
            Location::KeyMenuLoad => misc.key_menu_load,
            Location::KeyMenuVolume => misc.key_menu_volume,
            Location::KeyMenuDetail => misc.key_menu_detail,
            Location::KeyMenuQsave => misc.key_menu_qsave,
            Location::KeyMenuEndgame => misc.key_menu_endgame,
            Location::KeyMenuMessages => misc.key_menu_messages,
            Location::KeyMenuQload => misc.key_menu_qload,
            Location::KeyMenuQuit => misc.key_menu_quit,
            Location::KeyMenuGamma => misc.key_menu_gamma,
            Location::KeyMenuIncscreen => misc.key_menu_incscreen,
            Location::KeyMenuDecscreen => misc.key_menu_decscreen,
            Location::KeyMenuScreenshot => misc.key_menu_screenshot,
            Location::Joybfire => misc.joyb_fire,
            Location::Joybstrafe => misc.joyb_strafe,
            Location::Joybuse => misc.joyb_use,
            Location::Joybspeed => misc.joyb_speed,
            Location::Joybstrafeleft => misc.joyb_strafeleft,
            Location::Joybstraferight => misc.joyb_straferight,
            Location::Joybjump => misc.joyb_jump,
            Location::Joybprevweapon => misc.joyb_prevweapon,
            Location::Joybnextweapon => misc.joyb_nextweapon,
            Location::Joybmenu => misc.joyb_menu,
            Location::DclickUse => misc.dclick_use,
            Location::MouseSensitivity => misc.mouse_sensitivity,
            Location::SfxVolume => misc.sfx_volume,
            Location::MusicVolume => misc.music_volume,
            Location::ShowMessages => misc.show_messages,
            Location::Screenblocks => misc.screenblocks,
            Location::Screensize => misc.screensize,
            Location::Detaillevel => misc.detail_level,
            Location::SndChannels => misc.snd_channels,
            Location::SndMusicdevice => misc.snd_musicdevice,
            Location::SndSfxdevice => misc.snd_sfxdevice,
            Location::ShowEndoom => misc.show_endoom,
            Location::VanillaSavegameLimit => misc.vanilla_savegame_limit,
            Location::VanillaDemoLimit => misc.vanilla_demo_limit,
            Location::SndSbport => misc.snd_sbport,
            Location::SndSbirq => misc.snd_sbirq,
            Location::SndSbdma => misc.snd_sbdma,
            Location::SndMport => misc.snd_mport,
            Location::SndMaxslicetimeMs => misc.snd_maxslicetime_ms,
            Location::SndSamplerate => misc.snd_samplerate,
            Location::SndCachesize => misc.snd_cachesize,
            Location::UseLibsamplerate => misc.use_libsamplerate,
            Location::UseJoystick => misc.use_joystick,
            Location::JoystickIndex => misc.joystick_index,
            Location::JoystickXAxis => misc.joystick_x_axis,
            Location::JoystickYAxis => misc.joystick_y_axis,
            Location::JoystickStrafeAxis => misc.joystick_strafe_axis,
            Location::JoystickXInvert => misc.joystick_x_invert,
            Location::JoystickYInvert => misc.joystick_y_invert,
            Location::JoystickStrafeInvert => misc.joystick_strafe_invert,
            Location::JoystickPhysicalButton(index) => misc.joystick_physical_buttons[index],
            // `snd_musiccmd` is a `char *`, `libsamplerate_scale` a `float`
            // and a chat macro a `char *`; `M_GetIntVariable` only asks for
            // `DefaultType::Int`, so these arms are never consulted.
            Location::SndMusiccmd | Location::LibsamplerateScale | Location::ChatMacro(_) => 0,
        }
    }

    /// `* (int *) def->location = value`.
    pub fn set(self, misc: &mut Misc, value: i32) {
        match self {
            Location::KeyRight => misc.key_right = value,
            Location::KeyLeft => misc.key_left = value,
            Location::KeyUp => misc.key_up = value,
            Location::KeyDown => misc.key_down = value,
            Location::KeyStrafeleft => misc.key_strafeleft = value,
            Location::KeyStraferight => misc.key_straferight = value,
            Location::KeyFire => misc.key_fire = value,
            Location::KeyUse => misc.key_use = value,
            Location::KeyStrafe => misc.key_strafe = value,
            Location::KeySpeed => misc.key_speed = value,
            Location::KeyFlyup => misc.key_flyup = value,
            Location::KeyFlydown => misc.key_flydown = value,
            Location::KeyFlycenter => misc.key_flycenter = value,
            Location::KeyLookup => misc.key_lookup = value,
            Location::KeyLookdown => misc.key_lookdown = value,
            Location::KeyLookcenter => misc.key_lookcenter = value,
            Location::KeyInvleft => misc.key_invleft = value,
            Location::KeyInvright => misc.key_invright = value,
            Location::KeyUseartifact => misc.key_useartifact = value,
            Location::KeyJump => misc.key_jump = value,
            Location::KeyArtiAll => misc.key_arti_all = value,
            Location::KeyArtiHealth => misc.key_arti_health = value,
            Location::KeyArtiPoisonbag => misc.key_arti_poisonbag = value,
            Location::KeyArtiBlastradius => misc.key_arti_blastradius = value,
            Location::KeyArtiTeleport => misc.key_arti_teleport = value,
            Location::KeyArtiTeleportother => misc.key_arti_teleportother = value,
            Location::KeyArtiEgg => misc.key_arti_egg = value,
            Location::KeyArtiInvulnerability => misc.key_arti_invulnerability = value,
            Location::KeyUsehealth => misc.key_use_health = value,
            Location::KeyInvquery => misc.key_inv_query = value,
            Location::KeyMission => misc.key_mission = value,
            Location::KeyInvpop => misc.key_inv_pop = value,
            Location::KeyInvkey => misc.key_inv_key = value,
            Location::KeyInvhome => misc.key_inv_home = value,
            Location::KeyInvend => misc.key_inv_end = value,
            Location::KeyInvuse => misc.key_inv_use = value,
            Location::KeyInvdrop => misc.key_inv_drop = value,
            Location::Mousebfire => misc.mouseb_fire = value,
            Location::Mousebstrafe => misc.mouseb_strafe = value,
            Location::Mousebforward => misc.mouseb_forward = value,
            Location::Mousebjump => misc.mouseb_jump = value,
            Location::Mousebstrafeleft => misc.mouseb_strafeleft = value,
            Location::Mousebstraferight => misc.mouseb_straferight = value,
            Location::Mousebbackward => misc.mouseb_backward = value,
            Location::Mousebuse => misc.mouseb_use = value,
            Location::Mousebprevweapon => misc.mouseb_prevweapon = value,
            Location::Mousebnextweapon => misc.mouseb_nextweapon = value,
            Location::KeyMessageRefresh => misc.key_message_refresh = value,
            Location::KeyPause => misc.key_pause = value,
            Location::KeyDemoQuit => misc.key_demo_quit = value,
            Location::KeySpy => misc.key_spy = value,
            Location::KeyMultiMsg => misc.key_multi_msg = value,
            Location::KeyMultiMsgPlayer(index) => misc.key_multi_msgplayer[index] = value,
            Location::KeyWeapon1 => misc.key_weapon1 = value,
            Location::KeyWeapon2 => misc.key_weapon2 = value,
            Location::KeyWeapon3 => misc.key_weapon3 = value,
            Location::KeyWeapon4 => misc.key_weapon4 = value,
            Location::KeyWeapon5 => misc.key_weapon5 = value,
            Location::KeyWeapon6 => misc.key_weapon6 = value,
            Location::KeyWeapon7 => misc.key_weapon7 = value,
            Location::KeyWeapon8 => misc.key_weapon8 = value,
            Location::KeyPrevweapon => misc.key_prevweapon = value,
            Location::KeyNextweapon => misc.key_nextweapon = value,
            Location::KeyMapNorth => misc.key_map_north = value,
            Location::KeyMapSouth => misc.key_map_south = value,
            Location::KeyMapEast => misc.key_map_east = value,
            Location::KeyMapWest => misc.key_map_west = value,
            Location::KeyMapZoomin => misc.key_map_zoomin = value,
            Location::KeyMapZoomout => misc.key_map_zoomout = value,
            Location::KeyMapToggle => misc.key_map_toggle = value,
            Location::KeyMapMaxzoom => misc.key_map_maxzoom = value,
            Location::KeyMapFollow => misc.key_map_follow = value,
            Location::KeyMapGrid => misc.key_map_grid = value,
            Location::KeyMapMark => misc.key_map_mark = value,
            Location::KeyMapClearmark => misc.key_map_clearmark = value,
            Location::KeyMenuActivate => misc.key_menu_activate = value,
            Location::KeyMenuUp => misc.key_menu_up = value,
            Location::KeyMenuDown => misc.key_menu_down = value,
            Location::KeyMenuLeft => misc.key_menu_left = value,
            Location::KeyMenuRight => misc.key_menu_right = value,
            Location::KeyMenuBack => misc.key_menu_back = value,
            Location::KeyMenuForward => misc.key_menu_forward = value,
            Location::KeyMenuConfirm => misc.key_menu_confirm = value,
            Location::KeyMenuAbort => misc.key_menu_abort = value,
            Location::KeyMenuHelp => misc.key_menu_help = value,
            Location::KeyMenuSave => misc.key_menu_save = value,
            Location::KeyMenuLoad => misc.key_menu_load = value,
            Location::KeyMenuVolume => misc.key_menu_volume = value,
            Location::KeyMenuDetail => misc.key_menu_detail = value,
            Location::KeyMenuQsave => misc.key_menu_qsave = value,
            Location::KeyMenuEndgame => misc.key_menu_endgame = value,
            Location::KeyMenuMessages => misc.key_menu_messages = value,
            Location::KeyMenuQload => misc.key_menu_qload = value,
            Location::KeyMenuQuit => misc.key_menu_quit = value,
            Location::KeyMenuGamma => misc.key_menu_gamma = value,
            Location::KeyMenuIncscreen => misc.key_menu_incscreen = value,
            Location::KeyMenuDecscreen => misc.key_menu_decscreen = value,
            Location::KeyMenuScreenshot => misc.key_menu_screenshot = value,
            Location::Joybfire => misc.joyb_fire = value,
            Location::Joybstrafe => misc.joyb_strafe = value,
            Location::Joybuse => misc.joyb_use = value,
            Location::Joybspeed => misc.joyb_speed = value,
            Location::Joybstrafeleft => misc.joyb_strafeleft = value,
            Location::Joybstraferight => misc.joyb_straferight = value,
            Location::Joybjump => misc.joyb_jump = value,
            Location::Joybprevweapon => misc.joyb_prevweapon = value,
            Location::Joybnextweapon => misc.joyb_nextweapon = value,
            Location::Joybmenu => misc.joyb_menu = value,
            Location::DclickUse => misc.dclick_use = value,
            Location::MouseSensitivity => misc.mouse_sensitivity = value,
            Location::SfxVolume => misc.sfx_volume = value,
            Location::MusicVolume => misc.music_volume = value,
            Location::ShowMessages => misc.show_messages = value,
            Location::Screenblocks => misc.screenblocks = value,
            Location::Screensize => misc.screensize = value,
            Location::Detaillevel => misc.detail_level = value,
            Location::SndChannels => misc.snd_channels = value,
            Location::SndMusicdevice => misc.snd_musicdevice = value,
            Location::SndSfxdevice => misc.snd_sfxdevice = value,
            Location::ShowEndoom => misc.show_endoom = value,
            Location::VanillaSavegameLimit => misc.vanilla_savegame_limit = value,
            Location::VanillaDemoLimit => misc.vanilla_demo_limit = value,
            Location::SndSbport => misc.snd_sbport = value,
            Location::SndSbirq => misc.snd_sbirq = value,
            Location::SndSbdma => misc.snd_sbdma = value,
            Location::SndMport => misc.snd_mport = value,
            Location::SndMaxslicetimeMs => misc.snd_maxslicetime_ms = value,
            Location::SndSamplerate => misc.snd_samplerate = value,
            Location::SndCachesize => misc.snd_cachesize = value,
            Location::UseLibsamplerate => misc.use_libsamplerate = value,
            Location::UseJoystick => misc.use_joystick = value,
            Location::JoystickIndex => misc.joystick_index = value,
            Location::JoystickXAxis => misc.joystick_x_axis = value,
            Location::JoystickYAxis => misc.joystick_y_axis = value,
            Location::JoystickStrafeAxis => misc.joystick_strafe_axis = value,
            Location::JoystickXInvert => misc.joystick_x_invert = value,
            Location::JoystickYInvert => misc.joystick_y_invert = value,
            Location::JoystickStrafeInvert => misc.joystick_strafe_invert = value,
            Location::JoystickPhysicalButton(index) => misc.joystick_physical_buttons[index] = value,
            // `M_SetVariable` routes `DefaultType::String` and
            // `DefaultType::Float` to their own `todo!()` arms before it
            // reaches here, so these are never taken.
            Location::SndMusiccmd
            | Location::LibsamplerateScale
            | Location::ChatMacro(_) => {}
        }
    }
}

/// `scantokey[128]` (m_config.c): DOS scan code to internal key code.
pub const SCANTOKEY: [i32; 128] = [
    0, 27, '1' as i32, '2' as i32, '3' as i32, '4' as i32, '5' as i32, '6' as i32,
    '7' as i32, '8' as i32, '9' as i32, '0' as i32, '-' as i32, '=' as i32, KEY_BACKSPACE as i32, 9,
    'q' as i32, 'w' as i32, 'e' as i32, 'r' as i32, 't' as i32, 'y' as i32, 'u' as i32, 'i' as i32,
    'o' as i32, 'p' as i32, '[' as i32, ']' as i32, 13, KEY_RCTRL as i32, 'a' as i32, 's' as i32,
    'd' as i32, 'f' as i32, 'g' as i32, 'h' as i32, 'j' as i32, 'k' as i32, 'l' as i32, ';' as i32,
    '\'' as i32, '`' as i32, KEY_RSHIFT as i32, '\\' as i32, 'z' as i32, 'x' as i32, 'c' as i32, 'v' as i32,
    'b' as i32, 'n' as i32, 'm' as i32, ',' as i32, '.' as i32, '/' as i32, KEY_RSHIFT as i32, KEYP_MULTIPLY as i32,
    KEY_RALT as i32, ' ' as i32, KEY_CAPSLOCK as i32, KEY_F1 as i32, KEY_F2 as i32, KEY_F3 as i32, KEY_F4 as i32, KEY_F5 as i32,
    KEY_F6 as i32, KEY_F7 as i32, KEY_F8 as i32, KEY_F9 as i32, KEY_F10 as i32, KEY_PAUSE as i32, KEY_SCRLCK as i32, KEY_HOME as i32,
    KEY_UPARROW as i32, KEY_PGUP as i32, KEY_MINUS as i32, KEY_LEFTARROW as i32, KEYP_5 as i32, KEY_RIGHTARROW as i32, KEYP_PLUS as i32, KEY_END as i32,
    KEY_DOWNARROW as i32, KEY_PGDN as i32, KEY_INS as i32, KEY_DEL as i32, 0, 0, 0, KEY_F11 as i32,
    KEY_F12 as i32, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, KEY_PRTSCR as i32, 0,
];

const DOOM_DEFAULTS_LIST: &[(&str, DefaultType)] = &[
    ("mouse_sensitivity", DefaultType::Int),
    ("sfx_volume", DefaultType::Int),
    ("music_volume", DefaultType::Int),
    ("show_talk", DefaultType::Int),
    ("voice_volume", DefaultType::Int),
    ("show_messages", DefaultType::Int),
    ("key_right", DefaultType::Key),
    ("key_left", DefaultType::Key),
    ("key_up", DefaultType::Key),
    ("key_down", DefaultType::Key),
    ("key_strafeleft", DefaultType::Key),
    ("key_straferight", DefaultType::Key),
    ("key_useHealth", DefaultType::Key),
    ("key_jump", DefaultType::Key),
    ("key_flyup", DefaultType::Key),
    ("key_flydown", DefaultType::Key),
    ("key_flycenter", DefaultType::Key),
    ("key_lookup", DefaultType::Key),
    ("key_lookdown", DefaultType::Key),
    ("key_lookcenter", DefaultType::Key),
    ("key_invquery", DefaultType::Key),
    ("key_mission", DefaultType::Key),
    ("key_invPop", DefaultType::Key),
    ("key_invKey", DefaultType::Key),
    ("key_invHome", DefaultType::Key),
    ("key_invEnd", DefaultType::Key),
    ("key_invleft", DefaultType::Key),
    ("key_invright", DefaultType::Key),
    ("key_invLeft", DefaultType::Key),
    ("key_invRight", DefaultType::Key),
    ("key_useartifact", DefaultType::Key),
    ("key_invUse", DefaultType::Key),
    ("key_invDrop", DefaultType::Key),
    ("key_lookUp", DefaultType::Key),
    ("key_lookDown", DefaultType::Key),
    ("key_fire", DefaultType::Key),
    ("key_use", DefaultType::Key),
    ("key_strafe", DefaultType::Key),
    ("key_speed", DefaultType::Key),
    ("use_mouse", DefaultType::Int),
    ("mouseb_fire", DefaultType::Int),
    ("mouseb_strafe", DefaultType::Int),
    ("mouseb_forward", DefaultType::Int),
    ("mouseb_jump", DefaultType::Int),
    ("use_joystick", DefaultType::Int),
    ("joyb_fire", DefaultType::Int),
    ("joyb_strafe", DefaultType::Int),
    ("joyb_use", DefaultType::Int),
    ("joyb_speed", DefaultType::Int),
    ("joyb_jump", DefaultType::Int),
    ("screenblocks", DefaultType::Int),
    ("screensize", DefaultType::Int),
    ("detaillevel", DefaultType::Int),
    ("snd_channels", DefaultType::Int),
    ("snd_musicdevice", DefaultType::Int),
    ("snd_sfxdevice", DefaultType::Int),
    ("snd_sbport", DefaultType::Int),
    ("snd_sbirq", DefaultType::Int),
    ("snd_sbdma", DefaultType::Int),
    ("snd_mport", DefaultType::Int),
    ("usegamma", DefaultType::Int),
    ("savedir", DefaultType::String),
    ("messageson", DefaultType::Int),
    ("back_flat", DefaultType::String),
    ("nickname", DefaultType::String),
    ("chatmacro0", DefaultType::String),
    ("chatmacro1", DefaultType::String),
    ("chatmacro2", DefaultType::String),
    ("chatmacro3", DefaultType::String),
    ("chatmacro4", DefaultType::String),
    ("chatmacro5", DefaultType::String),
    ("chatmacro6", DefaultType::String),
    ("chatmacro7", DefaultType::String),
    ("chatmacro8", DefaultType::String),
    ("chatmacro9", DefaultType::String),
    ("comport", DefaultType::Int),
];

const EXTRA_DEFAULTS_LIST: &[(&str, DefaultType)] = &[
    ("graphical_startup", DefaultType::Int),
    ("autoadjust_video_settings", DefaultType::Int),
    ("fullscreen", DefaultType::Int),
    ("aspect_ratio_correct", DefaultType::Int),
    ("startup_delay", DefaultType::Int),
    ("screen_width", DefaultType::Int),
    ("screen_height", DefaultType::Int),
    ("screen_bpp", DefaultType::Int),
    ("grabmouse", DefaultType::Int),
    ("novert", DefaultType::Int),
    ("mouse_acceleration", DefaultType::Float),
    ("mouse_threshold", DefaultType::Int),
    ("snd_samplerate", DefaultType::Int),
    ("snd_cachesize", DefaultType::Int),
    ("snd_maxslicetime_ms", DefaultType::Int),
    ("snd_musiccmd", DefaultType::String),
    ("opl_io_port", DefaultType::IntHex),
    ("show_endoom", DefaultType::Int),
    ("png_screenshots", DefaultType::Int),
    ("vanilla_savegame_limit", DefaultType::Int),
    ("vanilla_demo_limit", DefaultType::Int),
    ("vanilla_keyboard_mapping", DefaultType::Int),
    ("video_driver", DefaultType::String),
    ("window_position", DefaultType::String),
    ("joystick_index", DefaultType::Int),
    ("joystick_x_axis", DefaultType::Int),
    ("joystick_x_invert", DefaultType::Int),
    ("joystick_y_axis", DefaultType::Int),
    ("joystick_y_invert", DefaultType::Int),
    ("joystick_strafe_axis", DefaultType::Int),
    ("joystick_strafe_invert", DefaultType::Int),
    ("joystick_physical_button0", DefaultType::Int),
    ("joystick_physical_button1", DefaultType::Int),
    ("joystick_physical_button2", DefaultType::Int),
    ("joystick_physical_button3", DefaultType::Int),
    ("joystick_physical_button4", DefaultType::Int),
    ("joystick_physical_button5", DefaultType::Int),
    ("joystick_physical_button6", DefaultType::Int),
    ("joystick_physical_button7", DefaultType::Int),
    ("joystick_physical_button8", DefaultType::Int),
    ("joystick_physical_button9", DefaultType::Int),
    ("joyb_strafeleft", DefaultType::Int),
    ("joyb_straferight", DefaultType::Int),
    ("joyb_menu_activate", DefaultType::Int),
    ("joyb_prevweapon", DefaultType::Int),
    ("joyb_nextweapon", DefaultType::Int),
    ("mouseb_strafeleft", DefaultType::Int),
    ("mouseb_straferight", DefaultType::Int),
    ("mouseb_use", DefaultType::Int),
    ("mouseb_backward", DefaultType::Int),
    ("mouseb_prevweapon", DefaultType::Int),
    ("mouseb_nextweapon", DefaultType::Int),
    ("dclick_use", DefaultType::Int),
    ("use_libsamplerate", DefaultType::Int),
    ("libsamplerate_scale", DefaultType::Float),
    ("timidity_cfg_path", DefaultType::String),
    ("gus_patch_path", DefaultType::String),
    ("gus_ram_kb", DefaultType::Int),
    ("key_pause", DefaultType::Key),
    ("key_menu_activate", DefaultType::Key),
    ("key_menu_up", DefaultType::Key),
    ("key_menu_down", DefaultType::Key),
    ("key_menu_left", DefaultType::Key),
    ("key_menu_right", DefaultType::Key),
    ("key_menu_back", DefaultType::Key),
    ("key_menu_forward", DefaultType::Key),
    ("key_menu_confirm", DefaultType::Key),
    ("key_menu_abort", DefaultType::Key),
    ("key_menu_help", DefaultType::Key),
    ("key_menu_save", DefaultType::Key),
    ("key_menu_load", DefaultType::Key),
    ("key_menu_volume", DefaultType::Key),
    ("key_menu_detail", DefaultType::Key),
    ("key_menu_qsave", DefaultType::Key),
    ("key_menu_endgame", DefaultType::Key),
    ("key_menu_messages", DefaultType::Key),
    ("key_menu_qload", DefaultType::Key),
    ("key_menu_quit", DefaultType::Key),
    ("key_menu_gamma", DefaultType::Key),
    ("key_spy", DefaultType::Key),
    ("key_menu_incscreen", DefaultType::Key),
    ("key_menu_decscreen", DefaultType::Key),
    ("key_menu_screenshot", DefaultType::Key),
    ("key_map_toggle", DefaultType::Key),
    ("key_map_north", DefaultType::Key),
    ("key_map_south", DefaultType::Key),
    ("key_map_east", DefaultType::Key),
    ("key_map_west", DefaultType::Key),
    ("key_map_zoomin", DefaultType::Key),
    ("key_map_zoomout", DefaultType::Key),
    ("key_map_maxzoom", DefaultType::Key),
    ("key_map_follow", DefaultType::Key),
    ("key_map_grid", DefaultType::Key),
    ("key_map_mark", DefaultType::Key),
    ("key_map_clearmark", DefaultType::Key),
    ("key_weapon1", DefaultType::Key),
    ("key_weapon2", DefaultType::Key),
    ("key_weapon3", DefaultType::Key),
    ("key_weapon4", DefaultType::Key),
    ("key_weapon5", DefaultType::Key),
    ("key_weapon6", DefaultType::Key),
    ("key_weapon7", DefaultType::Key),
    ("key_weapon8", DefaultType::Key),
    ("key_prevweapon", DefaultType::Key),
    ("key_nextweapon", DefaultType::Key),
    ("key_arti_all", DefaultType::Key),
    ("key_arti_health", DefaultType::Key),
    ("key_arti_poisonbag", DefaultType::Key),
    ("key_arti_blastradius", DefaultType::Key),
    ("key_arti_teleport", DefaultType::Key),
    ("key_arti_teleportother", DefaultType::Key),
    ("key_arti_egg", DefaultType::Key),
    ("key_arti_invulnerability", DefaultType::Key),
    ("key_message_refresh", DefaultType::Key),
    ("key_demo_quit", DefaultType::Key),
    ("key_multi_msg", DefaultType::Key),
    ("key_multi_msgplayer1", DefaultType::Key),
    ("key_multi_msgplayer2", DefaultType::Key),
    ("key_multi_msgplayer3", DefaultType::Key),
    ("key_multi_msgplayer4", DefaultType::Key),
    ("key_multi_msgplayer5", DefaultType::Key),
    ("key_multi_msgplayer6", DefaultType::Key),
    ("key_multi_msgplayer7", DefaultType::Key),
    ("key_multi_msgplayer8", DefaultType::Key),
];

fn build_collection(list: &[(&str, DefaultType)]) -> DefaultCollection {
    DefaultCollection {
        defaults: list
            .iter()
            .map(|(name, var_type)| Default {
                name: (*name).to_string(),
                location: None,
                r#type: *var_type,
                untranslated: 0,
                original_translated: 0,
                bound: false,
            })
            .collect(),
        numdefaults: list.len() as i32,
        filename: String::new(),
    }
}

/// The `m_controls.c` globals plus `configdir`, the two
/// `default_collection_t`s and the default config filenames.
pub struct Misc {
    /// `configdir` (m_config.c).
    pub configdir: String,
    /// `default_main_config` (m_config.c): `NULL` in C, so empty here.
    pub default_main_config: String,
    /// `default_extra_config` (m_config.c): `NULL` in C, so empty here.
    pub default_extra_config: String,
    /// `doom_defaults` (m_config.c).
    pub doom_defaults: DefaultCollection,
    /// `extra_defaults` (m_config.c).
    pub extra_defaults: DefaultCollection,

    /// `key_right` (m_controls.c).
    pub key_right: i32,
    /// `key_left` (m_controls.c).
    pub key_left: i32,
    /// `key_up` (m_controls.c).
    pub key_up: i32,
    /// `key_down` (m_controls.c).
    pub key_down: i32,
    /// `key_strafeleft` (m_controls.c).
    pub key_strafeleft: i32,
    /// `key_straferight` (m_controls.c).
    pub key_straferight: i32,
    /// `key_fire` (m_controls.c).
    pub key_fire: i32,
    /// `key_use` (m_controls.c).
    pub key_use: i32,
    /// `key_strafe` (m_controls.c).
    pub key_strafe: i32,
    /// `key_speed` (m_controls.c).
    pub key_speed: i32,

    /// `key_flyup` (m_controls.c).
    pub key_flyup: i32,
    /// `key_flydown` (m_controls.c).
    pub key_flydown: i32,
    /// `key_flycenter` (m_controls.c).
    pub key_flycenter: i32,
    /// `key_lookup` (m_controls.c).
    pub key_lookup: i32,
    /// `key_lookdown` (m_controls.c).
    pub key_lookdown: i32,
    /// `key_lookcenter` (m_controls.c).
    pub key_lookcenter: i32,
    /// `key_invleft` (m_controls.c).
    pub key_invleft: i32,
    /// `key_invright` (m_controls.c).
    pub key_invright: i32,
    /// `key_useartifact` (m_controls.c).
    pub key_useartifact: i32,

    /// `key_jump` (m_controls.c).
    pub key_jump: i32,

    /// `key_arti_all` (m_controls.c).
    pub key_arti_all: i32,
    /// `key_arti_health` (m_controls.c).
    pub key_arti_health: i32,
    /// `key_arti_poisonbag` (m_controls.c).
    pub key_arti_poisonbag: i32,
    /// `key_arti_blastradius` (m_controls.c).
    pub key_arti_blastradius: i32,
    /// `key_arti_teleport` (m_controls.c).
    pub key_arti_teleport: i32,
    /// `key_arti_teleportother` (m_controls.c).
    pub key_arti_teleportother: i32,
    /// `key_arti_egg` (m_controls.c).
    pub key_arti_egg: i32,
    /// `key_arti_invulnerability` (m_controls.c).
    pub key_arti_invulnerability: i32,

    /// `key_usehealth` (m_controls.c).
    pub key_use_health: i32,
    /// `key_invquery` (m_controls.c).
    pub key_inv_query: i32,
    /// `key_mission` (m_controls.c).
    pub key_mission: i32,
    /// `key_invpop` (m_controls.c).
    pub key_inv_pop: i32,
    /// `key_invkey` (m_controls.c).
    pub key_inv_key: i32,
    /// `key_invhome` (m_controls.c).
    pub key_inv_home: i32,
    /// `key_invend` (m_controls.c).
    pub key_inv_end: i32,
    /// `key_invuse` (m_controls.c).
    pub key_inv_use: i32,
    /// `key_invdrop` (m_controls.c).
    pub key_inv_drop: i32,

    /// `mousebfire` (m_controls.c).
    pub mouseb_fire: i32,
    /// `mousebstrafe` (m_controls.c).
    pub mouseb_strafe: i32,
    /// `mousebforward` (m_controls.c).
    pub mouseb_forward: i32,
    /// `mousebjump` (m_controls.c).
    pub mouseb_jump: i32,
    /// `mousebstrafeleft` (m_controls.c).
    pub mouseb_strafeleft: i32,
    /// `mousebstraferight` (m_controls.c).
    pub mouseb_straferight: i32,
    /// `mousebbackward` (m_controls.c).
    pub mouseb_backward: i32,
    /// `mousebuse` (m_controls.c).
    pub mouseb_use: i32,
    /// `mousebprevweapon` (m_controls.c).
    pub mouseb_prevweapon: i32,
    /// `mousebnextweapon` (m_controls.c).
    pub mouseb_nextweapon: i32,

    /// `key_message_refresh` (m_controls.c).
    pub key_message_refresh: i32,
    /// `key_pause` (m_controls.c).
    pub key_pause: i32,
    /// `key_demo_quit` (m_controls.c).
    pub key_demo_quit: i32,
    /// `key_spy` (m_controls.c).
    pub key_spy: i32,

    /// `key_multi_msg` (m_controls.c).
    pub key_multi_msg: i32,
    /// `key_multi_msgplayer[8]` (m_controls.c).
    pub key_multi_msgplayer: [i32; 8],

    /// `key_weapon1` (m_controls.c).
    pub key_weapon1: i32,
    /// `key_weapon2` (m_controls.c).
    pub key_weapon2: i32,
    /// `key_weapon3` (m_controls.c).
    pub key_weapon3: i32,
    /// `key_weapon4` (m_controls.c).
    pub key_weapon4: i32,
    /// `key_weapon5` (m_controls.c).
    pub key_weapon5: i32,
    /// `key_weapon6` (m_controls.c).
    pub key_weapon6: i32,
    /// `key_weapon7` (m_controls.c).
    pub key_weapon7: i32,
    /// `key_weapon8` (m_controls.c).
    pub key_weapon8: i32,
    /// `key_prevweapon` (m_controls.c).
    pub key_prevweapon: i32,
    /// `key_nextweapon` (m_controls.c).
    pub key_nextweapon: i32,

    /// `key_map_north` (m_controls.c).
    pub key_map_north: i32,
    /// `key_map_south` (m_controls.c).
    pub key_map_south: i32,
    /// `key_map_east` (m_controls.c).
    pub key_map_east: i32,
    /// `key_map_west` (m_controls.c).
    pub key_map_west: i32,
    /// `key_map_zoomin` (m_controls.c).
    pub key_map_zoomin: i32,
    /// `key_map_zoomout` (m_controls.c).
    pub key_map_zoomout: i32,
    /// `key_map_toggle` (m_controls.c).
    pub key_map_toggle: i32,
    /// `key_map_maxzoom` (m_controls.c).
    pub key_map_maxzoom: i32,
    /// `key_map_follow` (m_controls.c).
    pub key_map_follow: i32,
    /// `key_map_grid` (m_controls.c).
    pub key_map_grid: i32,
    /// `key_map_mark` (m_controls.c).
    pub key_map_mark: i32,
    /// `key_map_clearmark` (m_controls.c).
    pub key_map_clearmark: i32,

    /// `key_menu_activate` (m_controls.c).
    pub key_menu_activate: i32,
    /// `key_menu_up` (m_controls.c).
    pub key_menu_up: i32,
    /// `key_menu_down` (m_controls.c).
    pub key_menu_down: i32,
    /// `key_menu_left` (m_controls.c).
    pub key_menu_left: i32,
    /// `key_menu_right` (m_controls.c).
    pub key_menu_right: i32,
    /// `key_menu_back` (m_controls.c).
    pub key_menu_back: i32,
    /// `key_menu_forward` (m_controls.c).
    pub key_menu_forward: i32,
    /// `key_menu_confirm` (m_controls.c).
    pub key_menu_confirm: i32,
    /// `key_menu_abort` (m_controls.c).
    pub key_menu_abort: i32,
    /// `key_menu_help` (m_controls.c).
    pub key_menu_help: i32,
    /// `key_menu_save` (m_controls.c).
    pub key_menu_save: i32,
    /// `key_menu_load` (m_controls.c).
    pub key_menu_load: i32,
    /// `key_menu_volume` (m_controls.c).
    pub key_menu_volume: i32,
    /// `key_menu_detail` (m_controls.c).
    pub key_menu_detail: i32,
    /// `key_menu_qsave` (m_controls.c).
    pub key_menu_qsave: i32,
    /// `key_menu_endgame` (m_controls.c).
    pub key_menu_endgame: i32,
    /// `key_menu_messages` (m_controls.c).
    pub key_menu_messages: i32,
    /// `key_menu_qload` (m_controls.c).
    pub key_menu_qload: i32,
    /// `key_menu_quit` (m_controls.c).
    pub key_menu_quit: i32,
    /// `key_menu_gamma` (m_controls.c).
    pub key_menu_gamma: i32,
    /// `key_menu_incscreen` (m_controls.c).
    pub key_menu_incscreen: i32,
    /// `key_menu_decscreen` (m_controls.c).
    pub key_menu_decscreen: i32,
    /// `key_menu_screenshot` (m_controls.c).
    pub key_menu_screenshot: i32,

    /// `joybfire` (m_controls.c).
    pub joyb_fire: i32,
    /// `joybstrafe` (m_controls.c).
    pub joyb_strafe: i32,
    /// `joybuse` (m_controls.c).
    pub joyb_use: i32,
    /// `joybspeed` (m_controls.c).
    pub joyb_speed: i32,
    /// `joybstrafeleft` (m_controls.c).
    pub joyb_strafeleft: i32,
    /// `joybstraferight` (m_controls.c).
    pub joyb_straferight: i32,
    /// `joybjump` (m_controls.c).
    pub joyb_jump: i32,
    /// `joybprevweapon` (m_controls.c).
    pub joyb_prevweapon: i32,
    /// `joybnextweapon` (m_controls.c).
    pub joyb_nextweapon: i32,
    /// `joybmenu` (m_controls.c).
    pub joyb_menu: i32,

    /// `dclick_use` (m_controls.c).
    pub dclick_use: i32,

    /// `mouseSensitivity` (m_menu.c).
    pub mouse_sensitivity: i32,
    /// `sfxVolume` (s_sound.c).
    pub sfx_volume: i32,
    /// `musicVolume` (s_sound.c).
    pub music_volume: i32,
    /// `showMessages` (m_menu.c).
    pub show_messages: i32,
    /// `screenblocks` (m_menu.c).
    pub screenblocks: i32,
    /// `screenSize` (m_menu.c): a temp, BSS.
    pub screensize: i32,
    /// `detailLevel` (m_menu.c).
    pub detail_level: i32,
    /// `snd_channels` (s_sound.c).
    pub snd_channels: i32,
    /// `snd_musicdevice` (i_sound.c), a `snddevice_t`.
    pub snd_musicdevice: i32,
    /// `snd_sfxdevice` (i_sound.c), a `snddevice_t`.
    pub snd_sfxdevice: i32,
    /// `snd_sbport` (i_sound.c).
    pub snd_sbport: i32,
    /// `snd_sbirq` (i_sound.c).
    pub snd_sbirq: i32,
    /// `snd_sbdma` (i_sound.c).
    pub snd_sbdma: i32,
    /// `snd_mport` (i_sound.c).
    pub snd_mport: i32,
    /// `snd_maxslicetime_ms` (i_sound.c).
    pub snd_maxslicetime_ms: i32,
    /// `snd_samplerate` (i_sound.c).
    pub snd_samplerate: i32,
    /// `snd_cachesize` (i_sound.c).
    pub snd_cachesize: i32,
    /// `use_libsamplerate` (i_sdlsound.c).
    pub use_libsamplerate: i32,
    /// `usejoystick` (i_joystick.c), bound as `use_joystick`.
    pub use_joystick: i32,
    /// `joystick_index` (i_joystick.c).
    pub joystick_index: i32,
    /// `joystick_x_axis` (i_joystick.c).
    pub joystick_x_axis: i32,
    /// `joystick_y_axis` (i_joystick.c).
    pub joystick_y_axis: i32,
    /// `joystick_strafe_axis` (i_joystick.c).
    pub joystick_strafe_axis: i32,
    /// `joystick_x_invert` (i_joystick.c).
    pub joystick_x_invert: i32,
    /// `joystick_y_invert` (i_joystick.c).
    pub joystick_y_invert: i32,
    /// `joystick_strafe_invert` (i_joystick.c).
    pub joystick_strafe_invert: i32,
    /// `joystick_physical_buttons[NUM_VIRTUAL_BUTTONS]` (i_joystick.c).
    pub joystick_physical_buttons: [i32; NUM_VIRTUAL_BUTTONS],
    /// `show_endoom` (d_main.c).
    pub show_endoom: i32,
    /// `vanilla_savegame_limit` (g_game.c).
    pub vanilla_savegame_limit: i32,
    /// `vanilla_demo_limit` (g_game.c).
    pub vanilla_demo_limit: i32,
    /// `chat_macros[10]` (hu_stuff.c). C holds `char *`; the port owns the
    /// text. Nothing on the title screen reads them.
    pub chat_macros: [String; 10],
}

impl std::default::Default for Misc {
    fn default() -> Self {
        Misc {
            configdir: String::new(),
            default_main_config: String::new(),
            default_extra_config: String::new(),
            doom_defaults: build_collection(&DOOM_DEFAULTS_LIST),
            extra_defaults: build_collection(&EXTRA_DEFAULTS_LIST),

            key_right: KEY_RIGHTARROW as i32,
            key_left: KEY_LEFTARROW as i32,
            key_up: KEY_UPARROW as i32,
            key_down: KEY_DOWNARROW as i32,
            key_strafeleft: KEY_STRAFE_L as i32,
            key_straferight: KEY_STRAFE_R as i32,
            key_fire: KEY_FIRE as i32,
            key_use: KEY_USE as i32,
            key_strafe: KEY_RALT as i32,
            key_speed: KEY_RSHIFT as i32,

            key_flyup: KEY_PGUP as i32,
            key_flydown: KEY_INS as i32,
            key_flycenter: KEY_HOME as i32,
            key_lookup: KEY_PGDN as i32,
            key_lookdown: KEY_DEL as i32,
            key_lookcenter: KEY_END as i32,
            key_invleft: '[' as i32,
            key_invright: ']' as i32,
            key_useartifact: KEY_ENTER as i32,

            key_jump: '/' as i32,

            key_arti_all: KEY_BACKSPACE as i32,
            key_arti_health: '\\' as i32,
            key_arti_poisonbag: '0' as i32,
            key_arti_blastradius: '9' as i32,
            key_arti_teleport: '8' as i32,
            key_arti_teleportother: '7' as i32,
            key_arti_egg: '6' as i32,
            key_arti_invulnerability: '5' as i32,

            key_use_health: 'h' as i32,
            key_inv_query: 'q' as i32,
            key_mission: 'w' as i32,
            key_inv_pop: 'z' as i32,
            key_inv_key: 'k' as i32,
            key_inv_home: KEY_HOME as i32,
            key_inv_end: KEY_END as i32,
            key_inv_use: KEY_ENTER as i32,
            key_inv_drop: KEY_BACKSPACE as i32,

            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            mouseb_jump: -1,
            mouseb_strafeleft: -1,
            mouseb_straferight: -1,
            mouseb_backward: -1,
            mouseb_use: -1,
            mouseb_prevweapon: -1,
            mouseb_nextweapon: -1,

            key_message_refresh: KEY_ENTER as i32,
            key_pause: KEY_PAUSE as i32,
            key_demo_quit: 'q' as i32,
            key_spy: KEY_F12 as i32,

            key_multi_msg: 't' as i32,
            key_multi_msgplayer: [0; 8],

            key_weapon1: '1' as i32,
            key_weapon2: '2' as i32,
            key_weapon3: '3' as i32,
            key_weapon4: '4' as i32,
            key_weapon5: '5' as i32,
            key_weapon6: '6' as i32,
            key_weapon7: '7' as i32,
            key_weapon8: '8' as i32,
            key_prevweapon: 0,
            key_nextweapon: 0,

            key_map_north: KEY_UPARROW as i32,
            key_map_south: KEY_DOWNARROW as i32,
            key_map_east: KEY_RIGHTARROW as i32,
            key_map_west: KEY_LEFTARROW as i32,
            key_map_zoomin: '=' as i32,
            key_map_zoomout: '-' as i32,
            key_map_toggle: KEY_TAB as i32,
            key_map_maxzoom: '0' as i32,
            key_map_follow: 'f' as i32,
            key_map_grid: 'g' as i32,
            key_map_mark: 'm' as i32,
            key_map_clearmark: 'c' as i32,

            key_menu_activate: KEY_ESCAPE as i32,
            key_menu_up: KEY_UPARROW as i32,
            key_menu_down: KEY_DOWNARROW as i32,
            key_menu_left: KEY_LEFTARROW as i32,
            key_menu_right: KEY_RIGHTARROW as i32,
            key_menu_back: KEY_BACKSPACE as i32,
            key_menu_forward: KEY_ENTER as i32,
            key_menu_confirm: 'y' as i32,
            key_menu_abort: 'n' as i32,
            key_menu_help: KEY_F1 as i32,
            key_menu_save: KEY_F2 as i32,
            key_menu_load: KEY_F3 as i32,
            key_menu_volume: KEY_F4 as i32,
            key_menu_detail: KEY_F5 as i32,
            key_menu_qsave: KEY_F6 as i32,
            key_menu_endgame: KEY_F7 as i32,
            key_menu_messages: KEY_F8 as i32,
            key_menu_qload: KEY_F9 as i32,
            key_menu_quit: KEY_F10 as i32,
            key_menu_gamma: KEY_F11 as i32,
            key_menu_incscreen: KEY_EQUALS as i32,
            key_menu_decscreen: KEY_MINUS as i32,
            key_menu_screenshot: 0,

            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            joyb_strafeleft: -1,
            joyb_straferight: -1,
            joyb_jump: -1,
            joyb_prevweapon: -1,
            joyb_nextweapon: -1,
            joyb_menu: -1,

            dclick_use: 1,

            mouse_sensitivity: 5,
            sfx_volume: 8,
            music_volume: 8,
            show_messages: 1,
            screenblocks: 10,
            screensize: 0,
            detail_level: 0,
            snd_channels: 8,
            snd_musicdevice: crate::s_sound::SNDDEVICE_SB,
            snd_sfxdevice: crate::s_sound::SNDDEVICE_SB,

            show_endoom: 1,
            vanilla_savegame_limit: 1,
            vanilla_demo_limit: 1,
            snd_sbport: 0,
            snd_sbirq: 0,
            snd_sbdma: 0,
            snd_mport: 0,
            snd_maxslicetime_ms: 28,
            snd_samplerate: 44100,
            snd_cachesize: 64 * 1024 * 1024,
            use_libsamplerate: 0,
            use_joystick: 0,
            joystick_index: -1,
            joystick_x_axis: 0,
            joystick_y_axis: 1,
            joystick_strafe_axis: -1,
            joystick_x_invert: 0,
            joystick_y_invert: 0,
            joystick_strafe_invert: 0,
            joystick_physical_buttons: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
            chat_macros: [
                "No".to_string(),
                "I'm ready to kick butt!".to_string(),
                "I'm OK.".to_string(),
                "I'm not looking too good!".to_string(),
                "Help!".to_string(),
                "You suck!".to_string(),
                "Next time, scumbag...".to_string(),
                "Come here!".to_string(),
                "I'll take care of it.".to_string(),
                "Yes".to_string(),
            ],
        }
    }
}

fn m_config_error(msg: String) -> ! {
    panic!("I_Error: {msg}")
}

/// `M_MakeDirectory`: `mkdir(path, 0755)`, errors ignored.
pub fn m_make_directory(path: &str) {
    let _ = std::fs::create_dir(path);
}

/// `M_FileExists`.
pub fn m_file_exists(filename: &str) -> bool {
    match File::open(filename) {
        Ok(_) => true,
        Err(err) => err.kind() == std::io::ErrorKind::IsADirectory,
    }
}

/// `M_FileLength`: the size of an open file, leaving the position where it
/// was. C returns `long` and never checks for `ftell` failing.
pub fn m_file_length(handle: &mut File) -> std::io::Result<i64> {
    let saved = handle.stream_position()?;
    handle.seek(SeekFrom::End(0))?;
    let length = handle.stream_position()?;
    handle.seek(SeekFrom::Start(saved as u64))?;
    Ok(length as i64)
}

/// `M_WriteFile`.
pub fn m_write_file(name: &str, source: &[u8]) -> bool {
    match File::create(name) {
        Ok(mut handle) => match handle.write_all(source) {
            Ok(()) => true,
            Err(_) => false,
        },
        Err(_) => false,
    }
}

/// `M_TempFile`.
pub fn m_temp_file(s: &str) -> String {
    m_string_join(&["/tmp", DIR_SEPARATOR_S, s])
}

/// `M_ReadFile`: the zone block standing in for the `byte *` out parameter,
/// and the length C returns.
pub fn m_read_file(eng: &mut Engine, name: &str) -> (u32, i32) {
    let mut handle = match File::open(name) {
        Ok(handle) => handle,
        Err(_) => m_config_error(format!("Couldn't read file {name}")),
    };

    let length = match m_file_length(&mut handle) {
        Ok(length) => length,
        Err(_) => m_config_error(format!("Couldn't read file {name}")),
    };

    let size = length.max(0) as usize;
    let block = eng.zone.z_malloc(size as u32, PU_STATIC, None);
    let data = eng.zone.block_data_mut(block);

    if handle.read_exact(&mut data[..size]).is_err() {
        m_config_error(format!("Couldn't read file {name}"));
    }

    (block, length as i32)
}

fn is_space_byte(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r')
}

fn skip_space(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && is_space_byte(bytes[i]) {
        i += 1;
    }
    i
}

fn read_sign(bytes: &[u8], i: usize) -> (usize, bool) {
    match bytes.get(i) {
        Some(b'+') => (i + 1, false),
        Some(b'-') => (i + 1, true),
        _ => (i, false),
    }
}

fn accumulate(bytes: &[u8], mut i: usize, radix: i32, negative: bool) -> Option<i32> {
    let mut value = 0i32;
    let mut digits = 0;
    while let Some(&c) = bytes.get(i) {
        let digit = match c {
            b'0'..=b'9' => (c.wrapping_sub(b'0')) as i32,
            b'a'..=b'f' if radix > 10 => (c.wrapping_sub(b'a') + 10) as i32,
            b'A'..=b'F' if radix > 10 => (c.wrapping_sub(b'A') + 10) as i32,
            _ => break,
        };
        if digit >= radix {
            break;
        }
        value = value.wrapping_mul(radix).wrapping_add(digit);
        i += 1;
        digits += 1;
    }
    if digits == 0 {
        None
    } else if negative {
        Some(value.wrapping_neg())
    } else {
        Some(value)
    }
}

/// `%x`: optional sign, then at least one hex digit. glibc wraps on
/// overflow rather than clamping, which is what `wrapping_*` does.
fn scanf_hex(bytes: &[u8]) -> Option<i32> {
    let i = skip_space(bytes, 0);
    let (i, negative) = read_sign(bytes, i);
    accumulate(bytes, i, 16, negative)
}

/// `%o`: optional sign, then at least one octal digit.
fn scanf_octal(bytes: &[u8]) -> Option<i32> {
    let i = skip_space(bytes, 0);
    let (i, negative) = read_sign(bytes, i);
    accumulate(bytes, i, 8, negative)
}

/// `%d`: glibc's `%d` is base 10 only, with no `0x` or octal prefix.
fn scanf_decimal(bytes: &[u8]) -> Option<i32> {
    let i = skip_space(bytes, 0);
    let (i, negative) = read_sign(bytes, i);
    accumulate(bytes, i, 10, negative)
}

/// `" 0x%x"` / `" 0X%x"`: a literal `0` and `x` prefix, then [`scanf_hex`],
/// which skips the whitespace glibc allows between the prefix and the digits.
fn scanf_hex_with_prefix(bytes: &[u8], prefix: char) -> Option<i32> {
    let mut i = skip_space(bytes, 0);
    if bytes.get(i) != Some(&b'0') {
        return None;
    }
    i += 1;
    if bytes.get(i) != Some(&(prefix as u8)) {
        return None;
    }
    i += 1;
    scanf_hex(&bytes[i..])
}

/// `" 0%o"`: a literal `0`, then [`scanf_octal`].
fn scanf_octal_with_zero(bytes: &[u8]) -> Option<i32> {
    let mut i = skip_space(bytes, 0);
    if bytes.get(i) != Some(&b'0') {
        return None;
    }
    i += 1;
    scanf_octal(&bytes[i..])
}

/// `%i`: auto-detected base. A leading `0` makes the rest octal; `0x` / `0X`
/// followed by a hex digit makes it hex, and glibc backtracks to the `0` and
/// yields 0 when no digit follows the prefix.
fn scanf_int_auto(bytes: &[u8]) -> Option<i32> {
    let i = skip_space(bytes, 0);
    let (i, negative) = read_sign(bytes, i);
    if bytes.get(i) == Some(&b'0') {
        if matches!(bytes.get(i.wrapping_add(1)), Some(b'x') | Some(b'X')) {
            return match accumulate(bytes, i + 2, 16, negative) {
                Some(value) => Some(value),
                None => Some(0),
            };
        }
        return accumulate(bytes, i, 8, negative);
    }
    accumulate(bytes, i, 10, negative)
}

/// `M_StrToInt`. C returns `boolean` and writes through `int *result`; here
/// the `Option` carries both halves.
pub fn m_str_to_int(s: &str) -> Option<i32> {
    let bytes = s.as_bytes();
    scanf_hex_with_prefix(bytes, 'x')
        .or_else(|| scanf_hex_with_prefix(bytes, 'X'))
        .or_else(|| scanf_octal_with_zero(bytes))
        .or_else(|| scanf_decimal(bytes))
}

/// `M_ExtractFileBase`: the base name of `path`, uppercased, truncated to
/// eight bytes. C computes `path + strlen(path) - 1` unconditionally, so an
/// empty path reads before the buffer; the early return stands in for that.
pub fn m_extract_file_base(path: &str, dest: &mut [u8; 8]) {
    dest.fill(0);

    let bytes = path.as_bytes();
    if bytes.is_empty() {
        return;
    }

    let mut start = bytes.len() - 1;
    while start > 0 && bytes[start - 1] != DIR_SEPARATOR as u8 {
        start -= 1;
    }

    let mut length = 0usize;
    let mut i = start;
    while i < bytes.len() && bytes[i] != b'.' {
        if length >= 8 {
            let filename = &path[start..];
            let shown = String::from_utf8_lossy(dest).into_owned();
            println!("Warning: Truncated '{filename}' lump name to '{shown}'.");
            break;
        }
        dest[length] = bytes[i].to_ascii_uppercase();
        length += 1;
        i += 1;
    }
}

/// `M_ForceUppercase`. C's `toupper` is locale dependent; ASCII only here.
pub fn m_force_uppercase(text: &mut String) {
    text.make_ascii_uppercase();
}

/// `M_StrCaseStr`: the byte offset of the first case-insensitive match, or
/// `None` where C returns `NULL`. An empty needle matches at offset 0, as
/// `strstr` does.
pub fn m_str_case_str(haystack: &str, needle: &str) -> Option<usize> {
    let haystack = haystack.as_bytes();
    let needle = needle.as_bytes();

    if haystack.len() < needle.len() {
        return None;
    }

    let len = haystack.len() - needle.len();
    for i in 0..=len {
        if haystack[i..i + needle.len()].eq_ignore_ascii_case(needle) {
            return Some(i);
        }
    }

    None
}

/// `M_StringDuplicate`. C errors when `strdup` fails; allocation cannot.
pub fn m_string_duplicate(orig: &str) -> String {
    orig.to_string()
}

fn cut_at_boundary(s: &str, max: usize) -> &str {
    let mut end = s.len().min(max);
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// `M_StringCopy`, i.e. `strlcpy`: returns true when nothing was truncated.
/// C copies raw bytes and can split a multi-byte character; here the cut
/// moves back to the previous character boundary instead.
pub fn m_string_copy(dest: &mut String, src: &str, dest_size: usize) -> bool {
    if dest_size < 1 {
        return false;
    }

    let max = dest_size - 1;
    dest.clear();
    dest.push_str(cut_at_boundary(src, max));

    src.len() <= max
}

/// `M_StringConcat`, i.e. `strlcat`: returns true when nothing was
/// truncated. C returns false without touching `dest` when `dest` has
/// already reached `dest_size`.
pub fn m_string_concat(dest: &mut String, src: &str, dest_size: usize) -> bool {
    let offset = dest.len().min(dest_size);
    if offset >= dest_size {
        return false;
    }

    let max = dest_size - offset - 1;
    dest.push_str(cut_at_boundary(src, max));

    src.len() <= max
}

/// `M_StringStartsWith`. C compares lengths strictly greater, so `s` equal
/// to its own prefix is false.
pub fn m_string_starts_with(s: &str, prefix: &str) -> bool {
    s.len() > prefix.len() && s.starts_with(prefix)
}

/// `M_StringEndsWith`. C compares lengths greater than or equal, so `s`
/// equal to its own suffix is true.
pub fn m_string_ends_with(s: &str, suffix: &str) -> bool {
    s.len() >= suffix.len() && s.ends_with(suffix)
}

/// `M_StringJoin`. C is variadic and NUL terminated; the slice is the Rust
/// form of that argument list, and `concat` cannot truncate.
pub fn m_string_join(parts: &[&str]) -> String {
    parts.concat()
}

/// `M_StringReplace`. An empty needle does not advance in either version,
/// so it does not terminate.
pub fn m_string_replace(haystack: &str, needle: &str, replacement: &str) -> String {
    let mut result = String::new();
    let mut rest = haystack;

    loop {
        let pos = match rest.find(needle) {
            Some(pos) => pos,
            None => break,
        };
        result.push_str(&rest[..pos]);
        result.push_str(replacement);
        rest = &rest[pos + needle.len()..];
    }

    result.push_str(rest);
    result
}

/// One [`m_snprintf`] argument: `%i` and `%d` take [`SnprintfArg::Int`],
/// `%s` takes [`SnprintfArg::Str`]. This is the Rust form of C's `va_list`.
pub enum SnprintfArg<'a> {
    Int(i32),
    Str(&'a str),
}

/// `M_vsnprintf`. C delegates the formatting to `vsnprintf` and only adds
/// the trailing NUL; the format specifiers this tree uses are `%i`, `%d`
/// and `%s`, handled here directly.
pub fn m_vsnprintf(buf: &mut [u8], s: &str, args: &[SnprintfArg<'_>]) -> i32 {
    if buf.is_empty() {
        return 0;
    }

    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut arg = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] != b'%' || i + 1 >= bytes.len() {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        i += 1;
        match bytes[i] {
            b'i' | b'd' => {
                let value = match args.get(arg) {
                    Some(SnprintfArg::Int(value)) => *value,
                    _ => 0,
                };
                arg += 1;
                out.extend_from_slice(value.to_string().as_bytes());
            }
            b's' => {
                let value = match args.get(arg) {
                    Some(SnprintfArg::Str(value)) => *value,
                    _ => "",
                };
                arg += 1;
                out.extend_from_slice(value.as_bytes());
            }
            b'%' => out.push(b'%'),
            other => {
                out.push(b'%');
                out.push(other);
            }
        }
        i += 1;
    }

    let end = out.len().min(buf.len() - 1);
    buf[..end].copy_from_slice(&out[..end]);
    buf[end] = 0;

    end as i32
}

/// `M_snprintf`.
pub fn m_snprintf(buf: &mut [u8], s: &str, args: &[SnprintfArg<'_>]) -> i32 {
    m_vsnprintf(buf, s, args)
}

fn defaults_of(misc: &Misc, collection: Collection) -> &DefaultCollection {
    match collection {
        Collection::Doom => &misc.doom_defaults,
        Collection::Extra => &misc.extra_defaults,
    }
}

fn defaults_of_mut(misc: &mut Misc, collection: Collection) -> &mut DefaultCollection {
    match collection {
        Collection::Doom => &mut misc.doom_defaults,
        Collection::Extra => &mut misc.extra_defaults,
    }
}

/// `SearchCollection`: the index of `name` in one collection.
fn search_collection(misc: &Misc, collection: Collection, name: &str) -> Option<usize> {
    let defaults = defaults_of(misc, collection);
    for i in 0..defaults.numdefaults {
        if defaults.defaults[i as usize].name == name {
            return Some(i as usize);
        }
    }
    None
}

/// `GetDefaultForName`: which collection holds `name` and at which index.
fn get_default_for_name(misc: &Misc, name: &str) -> (Collection, usize) {
    if let Some(index) = search_collection(misc, Collection::Doom, name) {
        return (Collection::Doom, index);
    }
    if let Some(index) = search_collection(misc, Collection::Extra, name) {
        return (Collection::Extra, index);
    }
    m_config_error(format!("Unknown configuration variable: '{name}'"))
}

/// `ParseIntParameter`. C leaves `parm` indeterminate when neither `sscanf`
/// converts; 0 is the value the callers observe.
fn parse_int_parameter(strparm: &str) -> i32 {
    let bytes = strparm.as_bytes();

    if bytes.first() == Some(&b'0') && bytes.get(1) == Some(&b'x') {
        return match scanf_hex(&bytes[2..]) {
            Some(value) => value,
            None => 0,
        };
    }

    match scanf_int_auto(bytes) {
        Some(value) => value,
        None => 0,
    }
}

/// `SetVariable`. The `DEFAULT_STRING` and `DEFAULT_FLOAT` arms have no
/// storage in [`Misc`], and nothing in this tree binds a variable of
/// either type.
fn set_variable(eng: &mut Engine, collection: Collection, index: usize, value: &str) {
    let (var_type, location) = {
        let def = &defaults_of(&eng.m_config, collection).defaults[index];
        (def.r#type, def.location)
    };

    match (var_type, location) {
        (DefaultType::Int, Some(location)) | (DefaultType::IntHex, Some(location)) => {
            location.set(&mut eng.m_config, parse_int_parameter(value));
        }
        (DefaultType::Key, Some(location)) => {
            let intparm = parse_int_parameter(value);
            let translated = if intparm >= 0 && intparm < 128 {
                SCANTOKEY[intparm as usize]
            } else {
                0
            };

            let def = &mut defaults_of_mut(&mut eng.m_config, collection).defaults[index];
            def.untranslated = intparm;
            def.original_translated = translated;

            location.set(&mut eng.m_config, translated);
        }
        (DefaultType::String, _) => todo!(),
        (DefaultType::Float, _) => todo!(),
        (_, None) => {}
    }
}

/// `M_BindVariable`.
pub fn m_bind_variable(eng: &mut Engine, name: &str, location: Location) {
    let (collection, index) = get_default_for_name(&eng.m_config, name);

    let def = &mut defaults_of_mut(&mut eng.m_config, collection).defaults[index];
    def.location = Some(location);
    def.bound = true;
}

/// `M_SetVariable`.
pub fn m_set_variable(eng: &mut Engine, name: &str, value: &str) -> bool {
    let (collection, index) = get_default_for_name(&eng.m_config, name);

    let bound = defaults_of(&eng.m_config, collection).defaults[index].bound;
    if !bound {
        return false;
    }

    set_variable(eng, collection, index, value);

    true
}

/// `M_GetIntVariable`.
pub fn m_get_int_variable(eng: &mut Engine, name: &str) -> i32 {
    let (collection, index) = get_default_for_name(&eng.m_config, name);

    let (var_type, location) = {
        let def = &defaults_of(&eng.m_config, collection).defaults[index];
        (def.r#type, def.location)
    };

    match (var_type, location) {
        (DefaultType::Int, Some(location)) | (DefaultType::IntHex, Some(location)) => {
            location.get(&eng.m_config)
        }
        _ => 0,
    }
}

/// `M_GetStrVariable`. A bound string variable has no storage in [`Misc`],
/// so the found case is a `todo!()`.
pub fn m_get_str_variable<'a>(eng: &'a mut Engine, name: &str) -> Option<&'a str> {
    let (collection, index) = get_default_for_name(&eng.m_config, name);

    let (var_type, location) = {
        let def = &defaults_of(&eng.m_config, collection).defaults[index];
        (def.r#type, def.location)
    };

    match (var_type, location) {
        (DefaultType::String, Some(_)) => todo!(),
        _ => None,
    }
}

/// `M_GetFloatVariable`. A bound float variable has no storage in [`Misc`],
/// so the found case is a `todo!()`.
pub fn m_get_float_variable(eng: &mut Engine, name: &str) -> f32 {
    let (collection, index) = get_default_for_name(&eng.m_config, name);

    let (var_type, location) = {
        let def = &defaults_of(&eng.m_config, collection).defaults[index];
        (def.r#type, def.location)
    };

    match (var_type, location) {
        (DefaultType::Float, Some(_)) => todo!(),
        _ => 0.0,
    }
}

fn get_default_config_dir() -> String {
    ".".to_string()
}

/// `M_SetConfigDir`.
pub fn m_set_config_dir(eng: &mut Engine, dir: Option<&str>) {
    match dir {
        Some(dir) => eng.m_config.configdir = dir.to_string(),
        None => eng.m_config.configdir = get_default_config_dir(),
    }

    if !eng.m_config.configdir.is_empty() {
        println!("Using {} for configuration and saves", eng.m_config.configdir);
    }

    m_make_directory(&eng.m_config.configdir);
}

/// `M_SetConfigFilenames`.
pub fn m_set_config_filenames(eng: &mut Engine, main_config: &str, extra_config: &str) {
    eng.m_config.default_main_config = main_config.to_string();
    eng.m_config.default_extra_config = extra_config.to_string();
}

fn save_default_collection(_eng: &mut Engine, _collection: Collection) {}

/// `M_SaveDefaults`.
pub fn m_save_defaults(eng: &mut Engine) {
    save_default_collection(eng, Collection::Doom);
    save_default_collection(eng, Collection::Extra);
}

/// `M_SaveDefaultsAlternate`.
pub fn m_save_defaults_alternate(eng: &mut Engine, main: &str, extra: &str) {
    let orig_main =
        std::mem::replace(&mut eng.m_config.doom_defaults.filename, main.to_string());
    let orig_extra =
        std::mem::replace(&mut eng.m_config.extra_defaults.filename, extra.to_string());

    m_save_defaults(eng);

    eng.m_config.doom_defaults.filename = orig_main;
    eng.m_config.extra_defaults.filename = orig_extra;
}

fn load_default_collection(_eng: &mut Engine, _collection: Collection) {}

/// `M_LoadDefaults`.
pub fn m_load_defaults(eng: &mut Engine) {
    let i = eng.m_argv.m_check_parm_with_args("-config", 1);

    if i != 0 {
        let filename = match eng.m_argv.myargv.get((i + 1) as usize) {
            Some(arg) => arg.clone(),
            None => String::new(),
        };
        eng.m_config.doom_defaults.filename = filename;
        println!("\tdefault file: {}", eng.m_config.doom_defaults.filename);
    } else {
        let joined = m_string_join(&[
            eng.m_config.configdir.as_str(),
            eng.m_config.default_main_config.as_str(),
        ]);
        eng.m_config.doom_defaults.filename = joined;
    }

    println!("saving config in {}", eng.m_config.doom_defaults.filename);

    let i = eng.m_argv.m_check_parm_with_args("-extraconfig", 1);

    if i != 0 {
        let filename = match eng.m_argv.myargv.get((i + 1) as usize) {
            Some(arg) => arg.clone(),
            None => String::new(),
        };
        eng.m_config.extra_defaults.filename = filename;
        println!(
            "        extra configuration file: {}",
            eng.m_config.extra_defaults.filename
        );
    } else {
        let joined = m_string_join(&[
            eng.m_config.configdir.as_str(),
            eng.m_config.default_extra_config.as_str(),
        ]);
        eng.m_config.extra_defaults.filename = joined;
    }

    load_default_collection(eng, Collection::Doom);
    load_default_collection(eng, Collection::Extra);
}

/// `M_GetSaveGameDir`. The `#if ORIGCODE` branch that nests the directory
/// under the iwad name is not compiled.
pub fn m_get_save_game_dir(eng: &mut Engine, _iwadname: &str) -> String {
    if eng.m_config.configdir.is_empty() {
        return String::new();
    }

    let savegamedir = m_string_join(&[
        eng.m_config.configdir.as_str(),
        DIR_SEPARATOR_S,
        ".savegame/",
    ]);

    m_make_directory(&savegamedir);

    println!("Using {savegamedir} for savegames");

    savegamedir
}

/// `M_BindBaseControls`.
pub fn m_bind_base_controls(eng: &mut Engine) {
    m_bind_variable(eng, "key_right", Location::KeyRight);
    m_bind_variable(eng, "key_left", Location::KeyLeft);
    m_bind_variable(eng, "key_up", Location::KeyUp);
    m_bind_variable(eng, "key_down", Location::KeyDown);
    m_bind_variable(eng, "key_strafeleft", Location::KeyStrafeleft);
    m_bind_variable(eng, "key_straferight", Location::KeyStraferight);
    m_bind_variable(eng, "key_fire", Location::KeyFire);
    m_bind_variable(eng, "key_use", Location::KeyUse);
    m_bind_variable(eng, "key_strafe", Location::KeyStrafe);
    m_bind_variable(eng, "key_speed", Location::KeySpeed);

    m_bind_variable(eng, "mouseb_fire", Location::Mousebfire);
    m_bind_variable(eng, "mouseb_strafe", Location::Mousebstrafe);
    m_bind_variable(eng, "mouseb_forward", Location::Mousebforward);

    m_bind_variable(eng, "joyb_fire", Location::Joybfire);
    m_bind_variable(eng, "joyb_strafe", Location::Joybstrafe);
    m_bind_variable(eng, "joyb_use", Location::Joybuse);
    m_bind_variable(eng, "joyb_speed", Location::Joybspeed);

    m_bind_variable(eng, "joyb_menu_activate", Location::Joybmenu);

    m_bind_variable(eng, "joyb_strafeleft", Location::Joybstrafeleft);
    m_bind_variable(eng, "joyb_straferight", Location::Joybstraferight);
    m_bind_variable(eng, "mouseb_strafeleft", Location::Mousebstrafeleft);
    m_bind_variable(eng, "mouseb_straferight", Location::Mousebstraferight);
    m_bind_variable(eng, "mouseb_use", Location::Mousebuse);
    m_bind_variable(eng, "mouseb_backward", Location::Mousebbackward);
    m_bind_variable(eng, "dclick_use", Location::DclickUse);
    m_bind_variable(eng, "key_pause", Location::KeyPause);
    m_bind_variable(eng, "key_message_refresh", Location::KeyMessageRefresh);
}

/// `M_BindHereticControls`.
pub fn m_bind_heretic_controls(eng: &mut Engine) {
    m_bind_variable(eng, "key_flyup", Location::KeyFlyup);
    m_bind_variable(eng, "key_flydown", Location::KeyFlydown);
    m_bind_variable(eng, "key_flycenter", Location::KeyFlycenter);

    m_bind_variable(eng, "key_lookup", Location::KeyLookup);
    m_bind_variable(eng, "key_lookdown", Location::KeyLookdown);
    m_bind_variable(eng, "key_lookcenter", Location::KeyLookcenter);

    m_bind_variable(eng, "key_invleft", Location::KeyInvleft);
    m_bind_variable(eng, "key_invright", Location::KeyInvright);
    m_bind_variable(eng, "key_useartifact", Location::KeyUseartifact);
}

/// `M_BindHexenControls`.
pub fn m_bind_hexen_controls(eng: &mut Engine) {
    m_bind_variable(eng, "key_jump", Location::KeyJump);
    m_bind_variable(eng, "mouseb_jump", Location::Mousebjump);
    m_bind_variable(eng, "joyb_jump", Location::Joybjump);

    m_bind_variable(eng, "key_arti_all", Location::KeyArtiAll);
    m_bind_variable(eng, "key_arti_health", Location::KeyArtiHealth);
    m_bind_variable(eng, "key_arti_poisonbag", Location::KeyArtiPoisonbag);
    m_bind_variable(eng, "key_arti_blastradius", Location::KeyArtiBlastradius);
    m_bind_variable(eng, "key_arti_teleport", Location::KeyArtiTeleport);
    m_bind_variable(eng, "key_arti_teleportother", Location::KeyArtiTeleportother);
    m_bind_variable(eng, "key_arti_egg", Location::KeyArtiEgg);
    m_bind_variable(eng, "key_arti_invulnerability", Location::KeyArtiInvulnerability);
}

/// `M_BindStrifeControls`.
pub fn m_bind_strife_controls(eng: &mut Engine) {
    eng.m_config.key_message_refresh = '/' as i32;

    eng.m_config.key_jump = 'a' as i32;
    eng.m_config.key_lookup = KEY_PGUP as i32;
    eng.m_config.key_lookdown = KEY_PGDN as i32;
    eng.m_config.key_invleft = KEY_INS as i32;
    eng.m_config.key_invright = KEY_DEL as i32;

    m_bind_variable(eng, "key_jump", Location::KeyJump);
    m_bind_variable(eng, "key_lookUp", Location::KeyLookup);
    m_bind_variable(eng, "key_lookDown", Location::KeyLookdown);
    m_bind_variable(eng, "key_invLeft", Location::KeyInvleft);
    m_bind_variable(eng, "key_invRight", Location::KeyInvright);

    m_bind_variable(eng, "key_useHealth", Location::KeyUsehealth);
    m_bind_variable(eng, "key_invquery", Location::KeyInvquery);
    m_bind_variable(eng, "key_mission", Location::KeyMission);
    m_bind_variable(eng, "key_invPop", Location::KeyInvpop);
    m_bind_variable(eng, "key_invKey", Location::KeyInvkey);
    m_bind_variable(eng, "key_invHome", Location::KeyInvhome);
    m_bind_variable(eng, "key_invEnd", Location::KeyInvend);
    m_bind_variable(eng, "key_invUse", Location::KeyInvuse);
    m_bind_variable(eng, "key_invDrop", Location::KeyInvdrop);

    m_bind_variable(eng, "mouseb_jump", Location::Mousebjump);
    m_bind_variable(eng, "joyb_jump", Location::Joybjump);
}

/// `M_BindWeaponControls`.
pub fn m_bind_weapon_controls(eng: &mut Engine) {
    m_bind_variable(eng, "key_weapon1", Location::KeyWeapon1);
    m_bind_variable(eng, "key_weapon2", Location::KeyWeapon2);
    m_bind_variable(eng, "key_weapon3", Location::KeyWeapon3);
    m_bind_variable(eng, "key_weapon4", Location::KeyWeapon4);
    m_bind_variable(eng, "key_weapon5", Location::KeyWeapon5);
    m_bind_variable(eng, "key_weapon6", Location::KeyWeapon6);
    m_bind_variable(eng, "key_weapon7", Location::KeyWeapon7);
    m_bind_variable(eng, "key_weapon8", Location::KeyWeapon8);

    m_bind_variable(eng, "key_prevweapon", Location::KeyPrevweapon);
    m_bind_variable(eng, "key_nextweapon", Location::KeyNextweapon);

    m_bind_variable(eng, "joyb_prevweapon", Location::Joybprevweapon);
    m_bind_variable(eng, "joyb_nextweapon", Location::Joybnextweapon);

    m_bind_variable(eng, "mouseb_prevweapon", Location::Mousebprevweapon);
    m_bind_variable(eng, "mouseb_nextweapon", Location::Mousebnextweapon);
}

/// `M_BindMapControls`.
pub fn m_bind_map_controls(eng: &mut Engine) {
    m_bind_variable(eng, "key_map_north", Location::KeyMapNorth);
    m_bind_variable(eng, "key_map_south", Location::KeyMapSouth);
    m_bind_variable(eng, "key_map_east", Location::KeyMapEast);
    m_bind_variable(eng, "key_map_west", Location::KeyMapWest);
    m_bind_variable(eng, "key_map_zoomin", Location::KeyMapZoomin);
    m_bind_variable(eng, "key_map_zoomout", Location::KeyMapZoomout);
    m_bind_variable(eng, "key_map_toggle", Location::KeyMapToggle);
    m_bind_variable(eng, "key_map_maxzoom", Location::KeyMapMaxzoom);
    m_bind_variable(eng, "key_map_follow", Location::KeyMapFollow);
    m_bind_variable(eng, "key_map_grid", Location::KeyMapGrid);
    m_bind_variable(eng, "key_map_mark", Location::KeyMapMark);
    m_bind_variable(eng, "key_map_clearmark", Location::KeyMapClearmark);
}

/// `M_BindMenuControls`.
pub fn m_bind_menu_controls(eng: &mut Engine) {
    m_bind_variable(eng, "key_menu_activate", Location::KeyMenuActivate);
    m_bind_variable(eng, "key_menu_up", Location::KeyMenuUp);
    m_bind_variable(eng, "key_menu_down", Location::KeyMenuDown);
    m_bind_variable(eng, "key_menu_left", Location::KeyMenuLeft);
    m_bind_variable(eng, "key_menu_right", Location::KeyMenuRight);
    m_bind_variable(eng, "key_menu_back", Location::KeyMenuBack);
    m_bind_variable(eng, "key_menu_forward", Location::KeyMenuForward);
    m_bind_variable(eng, "key_menu_confirm", Location::KeyMenuConfirm);
    m_bind_variable(eng, "key_menu_abort", Location::KeyMenuAbort);

    m_bind_variable(eng, "key_menu_help", Location::KeyMenuHelp);
    m_bind_variable(eng, "key_menu_save", Location::KeyMenuSave);
    m_bind_variable(eng, "key_menu_load", Location::KeyMenuLoad);
    m_bind_variable(eng, "key_menu_volume", Location::KeyMenuVolume);
    m_bind_variable(eng, "key_menu_detail", Location::KeyMenuDetail);
    m_bind_variable(eng, "key_menu_qsave", Location::KeyMenuQsave);
    m_bind_variable(eng, "key_menu_endgame", Location::KeyMenuEndgame);
    m_bind_variable(eng, "key_menu_messages", Location::KeyMenuMessages);
    m_bind_variable(eng, "key_menu_qload", Location::KeyMenuQload);
    m_bind_variable(eng, "key_menu_quit", Location::KeyMenuQuit);
    m_bind_variable(eng, "key_menu_gamma", Location::KeyMenuGamma);

    m_bind_variable(eng, "key_menu_incscreen", Location::KeyMenuIncscreen);
    m_bind_variable(eng, "key_menu_decscreen", Location::KeyMenuDecscreen);
    m_bind_variable(eng, "key_menu_screenshot", Location::KeyMenuScreenshot);
    m_bind_variable(eng, "key_demo_quit", Location::KeyDemoQuit);
    m_bind_variable(eng, "key_spy", Location::KeySpy);
}

/// `M_BindChatControls`.
pub fn m_bind_chat_controls(eng: &mut Engine, num_players: u32) {
    m_bind_variable(eng, "key_multi_msg", Location::KeyMultiMsg);

    let mut i = 0u32;
    while i < num_players {
        let mut name = [0u8; 32];
        let written = m_snprintf(
            &mut name,
            "key_multi_msgplayer%i",
            &[SnprintfArg::Int(i.wrapping_add(1) as i32)],
        );
        let name = String::from_utf8_lossy(&name[..written.max(0) as usize]).into_owned();
        m_bind_variable(eng, &name, Location::KeyMultiMsgPlayer(i as usize));
        i = i.wrapping_add(1);
    }
}

/// `M_ApplyPlatformDefaults`: no-op.
pub fn m_apply_platform_defaults() {}