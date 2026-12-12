//! Screen and patches: v_video.c + the i_video.c framebuffer path.
//!
//! The title screen is a raw indexed blit: `V_DrawPatch` copies post bytes
//! straight into `I_VideoBuffer` (320x200 palette indices), and
//! `I_FinishUpdate` converts through `colors[]` (the gamma-corrected
//! PLAYPAL) into the 640x400 `DG_ScreenBuffer` with plain 2x nearest
//! scaling (`fb_scaling`). No colormap, no translation, no scaler lib.
//!
//! Post walking matches doomgeneric exactly (`v_video.c:183,192`):
//! `source = column + 3`, next post at `column + length + 4`. That is the
//! reference behaviour and therefore the spec; doomref renders with it.

use crate::Platform;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

/// `i_video.h` framebuffer geometry, as `I_InitGraphics` sets it for the
/// default `rgba8888` mode.
#[derive(Clone, Copy)]
pub struct FbInfo {
    pub xres: u32,
    pub yres: u32,
    pub bits_per_pixel: u32,
    pub red_offset: u32,
    pub green_offset: u32,
    pub blue_offset: u32,
}

impl Default for FbInfo {
    fn default() -> Self {
        Self { xres: 640, yres: 400, bits_per_pixel: 32, red_offset: 16, green_offset: 8, blue_offset: 0 }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// `tables.c` `gammatable[5][256]`, copied from the reference. Row 0 is not a
/// plain identity: index 0 maps to 1, and 127/128 both map to 128.
pub const GAMMATABLE: [[u8; 256]; 5] = [
    [
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
        17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32,
        33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48,
        49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64,
        65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80,
        81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96,
        97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112,
        113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128,
        128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
        144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
        160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
        176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191,
        192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207,
        208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223,
        224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
        240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
    ],
    [
        2, 4, 5, 7, 8, 10, 11, 12, 14, 15, 16, 18, 19, 20, 21, 23,
        24, 25, 26, 27, 29, 30, 31, 32, 33, 34, 36, 37, 38, 39, 40, 41,
        42, 44, 45, 46, 47, 48, 49, 50, 51, 52, 54, 55, 56, 57, 58, 59,
        60, 61, 62, 63, 64, 65, 66, 67, 69, 70, 71, 72, 73, 74, 75, 76,
        77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92,
        93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108,
        109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124,
        125, 126, 127, 128, 129, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139,
        140, 141, 142, 143, 144, 145, 146, 147, 148, 148, 149, 150, 151, 152, 153, 154,
        155, 156, 157, 158, 159, 160, 161, 162, 163, 163, 164, 165, 166, 167, 168, 169,
        170, 171, 172, 173, 174, 175, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184,
        185, 186, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 196, 197, 198,
        199, 200, 201, 202, 203, 204, 205, 205, 206, 207, 208, 209, 210, 211, 212, 213,
        214, 214, 215, 216, 217, 218, 219, 220, 221, 222, 222, 223, 224, 225, 226, 227,
        228, 229, 230, 230, 231, 232, 233, 234, 235, 236, 237, 237, 238, 239, 240, 241,
        242, 243, 244, 245, 245, 246, 247, 248, 249, 250, 251, 252, 252, 253, 254, 255,
    ],
    [
        4, 7, 9, 11, 13, 15, 17, 19, 21, 22, 24, 26, 27, 29, 30, 32,
        33, 35, 36, 38, 39, 40, 42, 43, 45, 46, 47, 48, 50, 51, 52, 54,
        55, 56, 57, 59, 60, 61, 62, 63, 65, 66, 67, 68, 69, 70, 72, 73,
        74, 75, 76, 77, 78, 79, 80, 82, 83, 84, 85, 86, 87, 88, 89, 90,
        91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107,
        108, 109, 110, 111, 112, 113, 114, 114, 115, 116, 117, 118, 119, 120, 121, 122,
        123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 133, 134, 135, 136, 137,
        138, 139, 140, 141, 142, 143, 144, 144, 145, 146, 147, 148, 149, 150, 151, 152,
        153, 153, 154, 155, 156, 157, 158, 159, 160, 160, 161, 162, 163, 164, 165, 166,
        166, 167, 168, 169, 170, 171, 172, 172, 173, 174, 175, 176, 177, 178, 178, 179,
        180, 181, 182, 183, 183, 184, 185, 186, 187, 188, 188, 189, 190, 191, 192, 193,
        193, 194, 195, 196, 197, 197, 198, 199, 200, 201, 201, 202, 203, 204, 205, 206,
        206, 207, 208, 209, 210, 210, 211, 212, 213, 213, 214, 215, 216, 217, 217, 218,
        219, 220, 221, 221, 222, 223, 224, 224, 225, 226, 227, 228, 228, 229, 230, 231,
        231, 232, 233, 234, 235, 235, 236, 237, 238, 238, 239, 240, 241, 241, 242, 243,
        244, 244, 245, 246, 247, 247, 248, 249, 250, 251, 251, 252, 253, 254, 254, 255,
    ],
    [
        8, 12, 16, 19, 22, 24, 27, 29, 31, 34, 36, 38, 40, 41, 43, 45,
        47, 49, 50, 52, 53, 55, 57, 58, 60, 61, 63, 64, 65, 67, 68, 70,
        71, 72, 74, 75, 76, 77, 79, 80, 81, 82, 84, 85, 86, 87, 88, 90,
        91, 92, 93, 94, 95, 96, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107,
        108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123,
        124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 135, 136, 137, 138,
        139, 140, 141, 142, 143, 143, 144, 145, 146, 147, 148, 149, 150, 150, 151, 152,
        153, 154, 155, 155, 156, 157, 158, 159, 160, 160, 161, 162, 163, 164, 165, 165,
        166, 167, 168, 169, 169, 170, 171, 172, 173, 173, 174, 175, 176, 176, 177, 178,
        179, 180, 180, 181, 182, 183, 183, 184, 185, 186, 186, 187, 188, 189, 189, 190,
        191, 192, 192, 193, 194, 195, 195, 196, 197, 197, 198, 199, 200, 200, 201, 202,
        202, 203, 204, 205, 205, 206, 207, 207, 208, 209, 210, 210, 211, 212, 212, 213,
        214, 214, 215, 216, 216, 217, 218, 219, 219, 220, 221, 221, 222, 223, 223, 224,
        225, 225, 226, 227, 227, 228, 229, 229, 230, 231, 231, 232, 233, 233, 234, 235,
        235, 236, 237, 237, 238, 238, 239, 240, 240, 241, 242, 242, 243, 244, 244, 245,
        246, 246, 247, 247, 248, 249, 249, 250, 251, 251, 252, 253, 253, 254, 254, 255,
    ],
    [
        16, 23, 28, 32, 36, 39, 42, 45, 48, 50, 53, 55, 57, 60, 62, 64,
        66, 68, 69, 71, 73, 75, 76, 78, 80, 81, 83, 84, 86, 87, 89, 90,
        92, 93, 94, 96, 97, 98, 100, 101, 102, 103, 105, 106, 107, 108, 109, 110,
        112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 128,
        128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
        143, 144, 145, 146, 147, 148, 149, 150, 150, 151, 152, 153, 154, 155, 155, 156,
        157, 158, 159, 159, 160, 161, 162, 163, 163, 164, 165, 166, 166, 167, 168, 169,
        169, 170, 171, 172, 172, 173, 174, 175, 175, 176, 177, 177, 178, 179, 180, 180,
        181, 182, 182, 183, 184, 184, 185, 186, 187, 187, 188, 189, 189, 190, 191, 191,
        192, 193, 193, 194, 195, 195, 196, 196, 197, 198, 198, 199, 200, 200, 201, 202,
        202, 203, 203, 204, 205, 205, 206, 207, 207, 208, 208, 209, 210, 210, 211, 211,
        212, 213, 213, 214, 214, 215, 216, 216, 217, 217, 218, 219, 219, 220, 220, 221,
        221, 222, 223, 223, 224, 224, 225, 225, 226, 227, 227, 228, 228, 229, 229, 230,
        230, 231, 232, 232, 233, 233, 234, 234, 235, 235, 236, 236, 237, 237, 238, 239,
        239, 240, 240, 241, 241, 242, 242, 243, 243, 244, 244, 245, 245, 246, 246, 247,
        247, 248, 248, 249, 249, 250, 250, 251, 251, 252, 252, 253, 254, 254, 255, 255,
    ],
];

/// `gammatable[0]` (the default `usegamma` 0).
pub const GAMMATABLE0: [u8; 256] = GAMMATABLE[0];

/// Everything the video side owns: `I_VideoBuffer`, `colors[]`, `s_Fb`,
/// `fb_scaling`, `screenvisible`.
#[derive(Default)]
pub struct Video {
    /// `I_VideoBuffer`: SCREENWIDTH*SCREENHEIGHT palette indices.
    pub screen: Vec<u8>,
    /// `colors[256]`, filled by `I_SetPalette`.
    pub colors: Vec<Color>,
    /// `s_Fb`.
    pub fb: FbInfo,
    /// `fb_scaling` (i_video.c:76, set by I_InitGraphics).
    pub fb_scaling: u32,
    /// `screenvisible`.
    pub screenvisible: bool,
}

impl Video {
    pub fn new() -> Self {
        Self {
            screen: vec![0u8; SCREENWIDTH * SCREENHEIGHT],
            colors: vec![Color::default(); 256],
            fb: FbInfo::default(),
            fb_scaling: 1,
            screenvisible: false,
        }
    }

    /// `I_InitGraphics` (i_video.c): rgba8888 framebuffer, auto scale,
    /// allocate the drawing buffer, make the screen visible. The `-gfxmode`
    /// and `-scaling` params are not exercised by the title cases; the port
    /// honours `-scaling` only.
    pub fn init_graphics(&mut self, argv: &[String]) {
        self.fb = FbInfo::default();
        // -scaling <n>
        let scale_i = crate::argv::check_parm_with_args(argv, "-scaling", 1);
        if scale_i > 0 {
            self.fb_scaling = argv[scale_i + 1].parse().unwrap_or(1);
        } else {
            // (The parens matter: `x as u32 < y` parses `<` as generic args.)
            self.fb_scaling = self.fb.xres / (SCREENWIDTH as u32);
            if (self.fb.yres / (SCREENHEIGHT as u32)) < self.fb_scaling {
                self.fb_scaling = self.fb.yres / (SCREENHEIGHT as u32);
            }
        }
        self.screen = vec![0u8; SCREENWIDTH * SCREENHEIGHT];
        self.screenvisible = true;
        // I_InitInput is empty in doomgeneric.
    }

    /// `I_SetPalette`: colors[i] = gammatable[usegamma][PLAYPAL[i*3..]].
    pub fn set_palette(&mut self, palette: &[u8], usegamma: i32) {
        let gt = &GAMMATABLE[usegamma.clamp(0, 4) as usize];
        for i in 0..256 {
            let at = i * 3;
            self.colors[i] = Color {
                r: gt[palette.get(at).copied().unwrap_or(0) as usize],
                g: gt[palette.get(at + 1).copied().unwrap_or(0) as usize],
                b: gt[palette.get(at + 2).copied().unwrap_or(0) as usize],
            };
        }
    }

    /// `I_FinishUpdate`: 2x nearest-neighbour convert-and-scale into the
    /// platform frame buffer, then `DG_DrawFrame`.
    pub fn finish_update(&mut self, plat: &mut dyn Platform) {
        let scale = self.fb_scaling as usize;
        let out_w = SCREENWIDTH * scale;
        let mut frame: Vec<u32> = Vec::with_capacity(crate::RESX * crate::RESY);
        // y_offset/x_offset are 0 for the default geometry.
        for y in 0..SCREENHEIGHT {
            let row = &self.screen[y * SCREENWIDTH..(y + 1) * SCREENWIDTH];
            for _ in 0..scale {
                // cmap_to_fb over one row: each index -> `scale` pixels.
                for &idx in row {
                    let c = self.colors[idx as usize];
                    let pix = (c.r as u32) << self.fb.red_offset
                        | (c.g as u32) << self.fb.green_offset
                        | (c.b as u32) << self.fb.blue_offset;
                    for _ in 0..scale {
                        frame.push(pix);
                    }
                }
            }
        }
        // The harness hashes DG_ScreenBuffer as RESX*RESY u32; anything the
        // engine did not draw stays whatever was there (zero at boot).
        frame.resize(crate::RESX * crate::RESY, 0);
        plat.draw_frame(&frame);
    }

    /// `V_DrawPatch` (v_video.c:139): raw post blit into `self.screen`.
    ///
    /// `patch` is the cached lump bytes. doomgeneric's RANGECHECK is not
    /// compiled in, so there is no bounds error; writes go through checked
    /// indexing and a patch that ran off-screen would panic instead of
    /// corrupting memory (it cannot happen for well-formed patches).
    pub fn draw_patch(&mut self, x0: i32, y0: i32, patch: &[u8]) {
        let short = |at: usize| i16::from_le_bytes([patch[at], patch[at + 1]]) as i32;
        let long = |at: usize| i32::from_le_bytes([patch[at], patch[at + 1], patch[at + 2], patch[at + 3]]);
        let width = short(0);
        let height = short(2);
        let leftoffset = short(4);
        let topoffset = short(6);
        let mut x = x0 - leftoffset;
        let mut y = y0 - topoffset;
        // V_MarkRect is a no-op in doomgeneric's headless build.
        let _ = (width, height);
        let w = width as usize;
        let mut col = 0usize;
        let mut desttop = (y as usize) * SCREENWIDTH + (x as usize);
        while col < w {
            let coff = long(8 + col * 4) as usize;
            let mut p = coff;
            // step through the posts in the column
            while Wads::byte(patch, p) != 0xff {
                let topdelta = Wads::byte(patch, p) as usize;
                let length = Wads::byte(patch, p + 1) as usize;
                let mut source = p + 3;
                let mut dest = desttop + topdelta * SCREENWIDTH;
                let mut count = length;
                while count > 0 {
                    self.screen[dest] = Wads::byte(patch, source);
                    source += 1;
                    dest += SCREENWIDTH;
                    count -= 1;
                }
                p += length + 4;
            }
            col += 1;
            x += 1;
            desttop += 1;
        }
    }
}

/// Tiny helper so `draw_patch` can read patch bytes with the wrap contract
/// (0 past the end) without borrowing the Wads.
mod Wads {
    pub fn byte(data: &[u8], i: usize) -> u8 {
        data.get(i).copied().unwrap_or(0)
    }
}