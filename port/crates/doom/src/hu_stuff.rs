//! `hu_stuff.c`.

use crate::engine::Engine;
use crate::z_zone::PU_STATIC;

/// `HU_FONTSTART` (hu_stuff.h): `'!'`.
pub const HU_FONT_START: u8 = b'!';
/// `HU_FONTEND` (hu_stuff.h): `'_'`.
pub const HU_FONT_END: u8 = b'_';
/// `HU_FONTSIZE` (hu_stuff.h).
pub const HU_FONTSIZE: usize = (HU_FONT_END - HU_FONT_START + 1) as usize;
/// The height of a font glyph; the font is an 8 pixel tall block.
pub const HU_FONT_HEIGHT: i32 = 8;

/// `HUSTR_KEYGREEN` (d_englsh.h). `D_BindVariables` installs these as the
/// default `key_multi_msgplayer[0..4]` for the four player messages.
pub const HUSTR_KEYGREEN: i32 = b'g' as i32;
/// `HUSTR_KEYINDIGO` (d_englsh.h).
pub const HUSTR_KEYINDIGO: i32 = b'i' as i32;
/// `HUSTR_KEYBROWN` (d_englsh.h).
pub const HUSTR_KEYBROWN: i32 = b'b' as i32;
/// `HUSTR_KEYRED` (d_englsh.h).
pub const HUSTR_KEYRED: i32 = b'r' as i32;

#[derive(Default, Clone)]
pub struct HeadsUp {
    /// `huFont[HU_FONTSIZE]`.
    pub hu_font: Vec<u32>,
    /// `chatMsg[128]` / `charIndex[128]` / `chatCount` (hu_stuff.c statics).
    pub chat_msg: Vec<u8>,
    pub chat_index: Vec<i32>,
    pub chat_count: i32,
}

/// `HU_Init`: cache the heads-up font.
pub fn hu_init(eng: &mut Engine) {
    let mut hu_font = vec![0u32; HU_FONTSIZE];

    for (i, slot) in hu_font.iter_mut().enumerate() {
        let name = format!("STCFN{:03}", HU_FONT_START as i32 + i as i32);
        *slot = eng
            .wads
            .cache_lump_name(&mut eng.zone, name.as_bytes(), PU_STATIC);
    }

    eng.hu_stuff.hu_font = hu_font;
}
/// `HU_Ticker`: nothing but the chat char queue bookkeeping until a level
/// starts, and the title screen never reaches `GS_LEVEL`.
pub fn hu_ticker(_eng: &mut Engine) {
    todo!("HU_Ticker")
}

/// `HU_Drawer`: draws the `w_message`, `w_chat` and `w_title` text widgets.
/// Only reached from `D_Display`'s `GS_LEVEL` arm, which the title screen
/// never takes.
pub fn hu_drawer(eng: &mut Engine) {
    let _ = eng;
    todo!("HU_Drawer")
}

/// `HU_Erase`: erases the same three text widgets.
pub fn hu_erase(eng: &mut Engine) {
    let _ = eng;
    todo!("HU_Erase")
}

/// `HU_dequeueChatChar`: pop the next character off the chat message queue.
/// The queue is empty until `HU_restart` fills it, so this always returns 0
/// on the title screen; the counters are still kept faithful.
pub fn hu_dequeue_chat_char(eng: &mut Engine) -> i32 {
    let hu = &mut eng.hu_stuff;

    if hu.chat_count == 0 {
        return 0;
    }

    hu.chat_count -= 1;
    let idx = hu.chat_index[hu.chat_count as usize] as usize;
    let c = *hu.chat_msg.get(idx).unwrap_or(&0) as i32;

    if hu.chat_count > 0 {
        let a = (hu.chat_count - 1) as usize;
        let b = hu.chat_count as usize;
        let v = hu.chat_index[b];
        hu.chat_index[a] = v;
    }

    c
}
