//! `hu_lib.c` / `hu_stuff.c`: the heads-up font and text-line drawing.
//!
//! Scope: what the menus need and what is observable in the pixels:
//! `HU_Init`'s font loading (`STCFN033`..`STCFN095`, `HU_FONTSTART` ..
//! `HU_FONTEND`) and the text line widget (`HUlib_initTextLine`,
//! `clearTextLine`, `addCharToTextLine`, `delCharFromTextLine`,
//! `drawTextLine`). `HUlib_eraseTextLine` (needs `viewwindow*` and
//! `R_VideoErase`) and the scrolling/input widgets belong to the HUD and
//! renderer tasks and are not ported here.

use crate::video::{Video, SCREENWIDTH};
use crate::w_wad::{Wads, PU_STATIC};

/// `HU_FONTSTART` (hu_stuff.h): `'!'`.
pub const HU_FONTSTART: u8 = b'!';
/// `HU_FONTEND`: `'_'`.
pub const HU_FONTEND: u8 = b'_';
/// `HU_FONTSIZE`.
pub const HU_FONTSIZE: usize = (HU_FONTEND - HU_FONTSTART + 1) as usize;
/// `HU_MAXLINELENGTH` (hu_lib.h).
pub const HU_MAXLINELENGTH: usize = 80;

/// `hu_font[HU_FONTSIZE]`: the font's patches (lump bytes, as cached).
#[derive(Clone, Default)]
pub struct HuFont {
    pub patches: Vec<Vec<u8>>,
}

impl HuFont {
    /// `HU_Init`: `W_CacheLumpName("STCFN%.3d")` for each character code.
    pub fn load(wads: &mut Wads) -> HuFont {
        let mut patches = Vec::with_capacity(HU_FONTSIZE);
        let mut j = HU_FONTSTART as u32;
        for _ in 0..HU_FONTSIZE {
            let name = format!("STCFN{:03}", j);
            j += 1;
            let lump = wads.cache_lump_name(name.as_bytes(), PU_STATIC);
            patches.push(wads.lump_data(lump).to_vec());
        }
        HuFont { patches }
    }

    /// `SHORT(hu_font[i]->width)`.
    pub fn width(&self, index: usize) -> i32 {
        patch_width(&self.patches[index])
    }
}

/// `patch->width` (first little-endian short of a patch lump).
pub fn patch_width(patch: &[u8]) -> i32 {
    i16::from_le_bytes([patch[0], patch[1]]) as i32
}

/// `hu_textline_t`.
#[derive(Clone)]
pub struct HuTextLine {
    /// Left-justified position of the line.
    pub x: i32,
    pub y: i32,
    /// `sc`: start character of the font.
    pub sc: u8,
    /// `l[HU_MAXLINELENGTH+1]`: the line of text (only `len` bytes are live).
    pub l: Vec<u8>,
    /// `needsupdate` (a `boolean` set to `true` or the int 4 in the C).
    pub needsupdate: i32,
}

impl HuTextLine {
    /// `HUlib_initTextLine`.
    pub fn new(x: i32, y: i32, sc: u8) -> Self {
        let mut t = HuTextLine { x, y, sc, l: Vec::new(), needsupdate: 0 };
        t.clear();
        t
    }

    /// `HUlib_clearTextLine`.
    pub fn clear(&mut self) {
        self.l.clear();
        self.needsupdate = 1;
    }

    /// `HUlib_addCharToTextLine`.
    pub fn add_char(&mut self, ch: u8) -> bool {
        if self.l.len() == HU_MAXLINELENGTH {
            false
        } else {
            self.l.push(ch);
            self.needsupdate = 4;
            true
        }
    }

    /// `HUlib_delCharFromTextLine`.
    pub fn del_char(&mut self) -> bool {
        if self.l.is_empty() {
            false
        } else {
            self.l.pop();
            self.needsupdate = 4;
            true
        }
    }

    /// `HUlib_drawTextLine`: draw with `V_DrawPatchDirect`, stopping at the
    /// right edge, and optionally the `_` cursor after the text.
    pub fn draw(&self, font: &HuFont, video: &mut Video, drawcursor: bool) {
        let screenw = SCREENWIDTH as i32;
        let mut x = self.x;
        for &raw in &self.l {
            // toupper() in the C locale
            let c = raw.to_ascii_uppercase();
            if c != b' ' && c >= self.sc && c <= b'_' {
                let idx = (c - self.sc) as usize;
                let w = font.width(idx);
                if x + w > screenw {
                    break;
                }
                video.draw_patch(x, self.y, &font.patches[idx]);
                x += w;
            } else {
                x += 4;
                if x >= screenw {
                    break;
                }
            }
        }
        if drawcursor {
            let idx = (b'_' - self.sc) as usize;
            if x + font.width(idx) <= screenw {
                video.draw_patch(x, self.y, &font.patches[idx]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2-wide, 2-tall patch whose posts paint `v` (offsets 0).
    fn patch(w: i16, v: u8) -> Vec<u8> {
        let mut p = Vec::new();
        p.extend_from_slice(&w.to_le_bytes());
        p.extend_from_slice(&2i16.to_le_bytes());
        p.extend_from_slice(&0i16.to_le_bytes());
        p.extend_from_slice(&0i16.to_le_bytes());
        let cols_at = 8 + 4 * w as usize;
        for c in 0..w as usize {
            p.extend_from_slice(&((cols_at + c * 7) as i32).to_le_bytes());
        }
        for _ in 0..w {
            // one post (topdelta, length, pad, data.., pad) then the 0xff end
            p.extend_from_slice(&[0, 2, 0, v, v, 0, 0xff]);
        }
        p
    }

    fn font() -> HuFont {
        // every glyph 3 wide, painting its index+1
        HuFont { patches: (0..HU_FONTSIZE).map(|i| patch(3, i as u8 + 1)).collect() }
    }

    #[test]
    fn add_del_and_limits() {
        let mut t = HuTextLine::new(0, 0, HU_FONTSTART);
        assert_eq!(t.needsupdate, 1);
        assert!(!t.del_char());
        for _ in 0..HU_MAXLINELENGTH {
            assert!(t.add_char(b'a'));
        }
        assert!(!t.add_char(b'a'));
        assert_eq!(t.needsupdate, 4);
        assert!(t.del_char());
        assert_eq!(t.l.len(), HU_MAXLINELENGTH - 1);
        t.clear();
        assert!(t.l.is_empty());
    }

    #[test]
    fn draw_advances_by_width_and_space_by_four() {
        let f = font();
        let mut v = Video::new();
        let mut t = HuTextLine::new(10, 5, HU_FONTSTART);
        for &c in b"a b" {
            t.add_char(c);
        }
        t.draw(&f, &mut v, false);
        let row = 5 * SCREENWIDTH;
        // 'A' is index 'A'-'!' = 32 -> value 33, drawn at x 10..13
        assert_eq!(v.screen[row + 10], 33);
        assert_eq!(v.screen[row + 12], 33);
        // space advances 4: 'B' (value 34) starts at 13 + 4 = 17
        assert_eq!(v.screen[row + 13], 0);
        assert_eq!(v.screen[row + 17], 34);
        assert_eq!(v.screen[row + 20], 0);
    }

    #[test]
    fn clips_at_right_edge_and_draws_cursor() {
        let f = font();
        let mut v = Video::new();
        let mut t = HuTextLine::new(SCREENWIDTH as i32 - 4, 0, HU_FONTSTART);
        t.add_char(b'A');
        t.add_char(b'A');
        t.draw(&f, &mut v, true);
        // first A fits (x+3 <= 320), second would end at 323 > 320: break;
        // the cursor then needs x(=319+... ) + 3 <= 320 which fails
        assert_eq!(v.screen[SCREENWIDTH - 4], 33);
        let mut v2 = Video::new();
        let mut t2 = HuTextLine::new(0, 0, HU_FONTSTART);
        t2.add_char(b'a');
        t2.draw(&f, &mut v2, true);
        // cursor '_' is index 62 -> value 63, at x = 3
        assert_eq!(v2.screen[3], 63);
    }
}
