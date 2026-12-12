//! `m_menu.c`.

use crate::d_event::Event;
use crate::engine::Engine;

#[derive(Default, Clone)]
pub struct Menu {
    /// `skullAnimCounter` (m_menu.c).
    pub skull_anim_counter: i32,
    /// `whichSkull` (m_menu.c).
    pub which_skull: i32,
    /// `currentMenu` (m_menu.c).
    pub current_menu: i32,
    /// `itemOn` (m_menu.c).
    pub item_on: i32,
    /// `messageLastMenuActive` (m_menu.c).
    pub message_last_menu_active: bool,
    /// `quickSaveSlot` (m_menu.c): -1 in BSS.
    pub quick_save_slot: i32,
    /// `messageString` (m_menu.c).
    pub message_string: String,
}

/// `M_Init`.
pub fn m_init(eng: &mut Engine) {
    eng.m_menu.current_menu = crate::m_menu::MAIN_DEF;
    eng.menuactive = false;
    eng.m_menu.item_on = 0;
    eng.m_menu.which_skull = 0;
    eng.m_menu.skull_anim_counter = 10;
    eng.message_to_print = 0;
    eng.m_menu.message_string = String::new();
    eng.m_menu.message_last_menu_active = eng.menuactive;
    eng.m_menu.quick_save_slot = -1;
}

/// `MAIN_DEF`, the index of the main menu definition in `MainMenu[]`.
pub const MAIN_DEF: i32 = 0;

/// `M_Drawer`.
pub fn m_drawer(eng: &mut Engine) {
    eng.inhelpscreens = false;

    if eng.message_to_print != 0 {
        let mut x: i32;
        let message = eng.m_menu.message_string.clone();
        let mut y: i32 =
            (crate::engine::SCREENHEIGHT as i32) / 2 - m_string_height(&message) / 2;

        let mut start = 0usize;
        while start < message.len() {
            let found_newline = if let Some(i) = message[start..].find('\n') {
                let mut string = message[start..start + i].to_string();
                string.push('\0');
                start += i + 1;
                true
            } else {
                let rest = &message[start..];
                let mut string = rest.to_string();
                string.push('\0');
                start += string.len();
                false
            };
            let _ = found_newline;

            x = (crate::engine::SCREENWIDTH as i32) / 2 - m_string_width(&message) / 2;
            let _ = &x;
            m_write_text(eng, x, y, &message);
            y += crate::hu_stuff::HU_FONT_HEIGHT;
        }

        return;
    }

    if !eng.menuactive {
        return;
    }

    todo!("M_Drawer menu drawing");
}

/// `M_StringHeight`.
pub fn m_string_height(s: &str) -> i32 {
    8 * (1 + s.chars().filter(|&c| c == '\n').count()) as i32
}

/// `M_StringWidth`.
pub fn m_string_width(s: &str) -> i32 {
    s.len() as i32 * 8
}

/// `M_WriteText`.
pub fn m_write_text(_eng: &mut Engine, _x: i32, _y: i32, _s: &str) {
    todo!("M_WriteText")
}

/// `M_ClearMenus`.
pub fn m_clear_menus(eng: &mut Engine) {
    eng.menuactive = false;
}

/// `M_Ticker`.
pub fn m_ticker(eng: &mut Engine) {
    eng.m_menu.skull_anim_counter -= 1;
    if eng.m_menu.skull_anim_counter <= 0 {
        eng.m_menu.which_skull ^= 1;
        eng.m_menu.skull_anim_counter = 8;
    }
}

/// `M_Responder`.
pub fn m_responder(_eng: &mut Engine, _ev: &Event) -> bool {
    todo!("M_Responder")
}
