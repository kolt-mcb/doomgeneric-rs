//! The frame buffer and the palette (i_video.c, i_input.c).

use crate::d_event::{EvType, Event};
use crate::engine::{Engine, SCREENHEIGHT, SCREENWIDTH};
use crate::tables::GAMMATABLE;

/// `I_InitGraphics`: the 640x400 rgba8888 frame buffer doomgeneric
/// defaults to, the 2x scaler, and `I_VideoBuffer`.
pub fn i_init_graphics(eng: &mut Engine) {
    eng.bits_per_pixel = 32;
    eng.blue_offset = 0;
    eng.green_offset = 8;
    eng.red_offset = 16;

    let mut scaling = (crate::RESX / SCREENWIDTH) as i32;
    let yscaling = (crate::RESY / SCREENHEIGHT) as i32;
    if yscaling < scaling {
        scaling = yscaling;
    }
    eng.fb_scaling = scaling;

    eng.video_buffer = eng
        .zone
        .z_malloc((SCREENWIDTH * SCREENHEIGHT) as u32, crate::z_zone::PU_STATIC, None);
    eng.dest_screen = eng.video_buffer;
    eng.screenvisible = true;
}

/// `I_SetPalette`: run the palette through the gamma table into `colors`.
pub fn i_set_palette(eng: &mut Engine, palette: &[u8]) {
    let gamma = &GAMMATABLE[eng.usegamma as usize];
    for (i, c) in eng.colors.iter_mut().enumerate() {
        c.r = gamma[palette[i * 3] as usize];
        c.g = gamma[palette[i * 3 + 1] as usize];
        c.b = gamma[palette[i * 3 + 2] as usize];
    }
}

/// `I_SetWindowTitle`.
pub fn i_set_window_title(eng: &mut Engine, title: &str) {
    eng.platform.set_window_title(title);
}

/// `I_FinishUpdate`: scale the 320x200 screen into the frame buffer and
/// hand it to the machine.
pub fn i_finish_update(eng: &mut Engine) {
    let scaling = eng.fb_scaling;
    let bpp_bytes = (eng.bits_per_pixel / 8).max(1) as usize;
    let xres = crate::RESX as i32;
    let yres = crate::RESY as i32;
    let sw = SCREENWIDTH as i32;
    let sh = SCREENHEIGHT as i32;

    let x_offset = ((xres - sw * scaling) * bpp_bytes as i32) / 2;
    let y_offset = ((yres - sh * scaling) * bpp_bytes as i32) / 2;
    let x_offset_end = (xres - sw * scaling) * bpp_bytes as i32 - x_offset;
    let _ = y_offset;

    let x_offset_px = (x_offset / bpp_bytes as i32) as usize;
    let x_offset_end_px = (x_offset_end / bpp_bytes as i32) as usize;

    let screen = eng.zone.block_data(eng.video_buffer);
    let colors = &eng.colors;
    let out = &mut eng.frame_pixels;
    out.iter_mut().for_each(|p| *p = 0);

    let mut line_out = 0usize;
    let mut line_in = 0usize;
    for _y in 0..sh {
        for _i in 0..scaling {
            line_out += x_offset_px;
            for j in 0..sw as usize {
                let c = colors[screen[line_in + j] as usize];
                let pix = (c.r as u32) << eng.red_offset
                    | (c.g as u32) << eng.green_offset
                    | (c.b as u32) << eng.blue_offset;
                for k in 0..scaling as usize {
                    out[line_out + j * scaling as usize + k] = pix;
                }
            }
            line_out += sw as usize * scaling as usize + x_offset_end_px;
        }
        line_in += sw as usize;
    }

    eng.platform.draw_frame(out);
}

/// `I_StartFrame`: empty in doomgeneric.
pub fn i_start_frame(_eng: &mut Engine) {}

/// A `grabmouse_callback_t`.
pub type GrabMouseCallback = fn(&mut Engine) -> bool;

/// `I_GraphicsCheckCommandLine`: empty in doomgeneric.
pub fn i_graphics_check_command_line(_eng: &mut Engine) {}

/// `I_SetGrabMouseCallback`: the callback is stored but doomgeneric's
/// renderer never asks for it, so nothing is done with it.
pub fn i_set_grab_mouse_callback(_eng: &mut Engine, _func: GrabMouseCallback) {}

/// `I_EnableLoadingDisk`: empty in doomgeneric.
pub fn i_enable_loading_disk(_eng: &mut Engine) {}

/// `I_BindVideoVariables`: empty in doomgeneric.
pub fn i_bind_video_variables(_eng: &mut Engine) {}

/// `I_UpdateNoBlit`: empty in doomgeneric.
pub fn i_update_no_blit(_eng: &mut Engine) {}

/// `I_StartTic`.
pub fn i_start_tic(eng: &mut Engine) {
    i_get_event(eng);
}

/// `I_InitInput`: empty in doomgeneric.
pub fn i_init_input(_eng: &mut Engine) {}

/// `I_GetEvent`: drain the machine's key queue into the engine's event
/// queue, stopping after the first key release.
pub fn i_get_event(eng: &mut Engine) {
    while let Some((pressed, key)) = eng.platform.get_key() {
        update_shift_status(eng, pressed, key);

        if pressed {
            let data1 = translate_key(key);
            let data2 = get_typed_char(eng, key);
            if data1 != 0 {
                eng.events.post_event(Event {
                    type_: EvType::KeyDown,
                    data1: data1 as i32,
                    data2: data2 as i32,
                    data3: 0,
                    data4: 0,
                });
            }
        } else {
            let data1 = translate_key(key);
            if data1 != 0 {
                eng.events.post_event(Event {
                    type_: EvType::KeyUp,
                    data1: data1 as i32,
                    data2: 0,
                    data3: 0,
                    data4: 0,
                });
            }
            break;
        }
    }
}

/// `TranslateKey`: doomgeneric passes the key code through unchanged.
fn translate_key(key: u8) -> u8 {
    key
}

/// `GetTypedChar`.
fn get_typed_char(eng: &mut Engine, key: u8) -> u8 {
    let key = translate_key(key);
    if eng.shiftdown > 0 {
        shiftxform(key)
    } else {
        key
    }
}

/// `UpdateShiftStatus`.
fn update_shift_status(eng: &mut Engine, pressed: bool, key: u8) {
    let change = if pressed { 1 } else { -1 };
    if key == crate::doomkeys::KEY_RSHIFT {
        eng.shiftdown += change;
    }
}

/// `shiftxform`, reduced to the range it is indexed over.
fn shiftxform(key: u8) -> u8 {
    const SHIFTXFORM: [u8; 128] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, b' ', b'!', b'"', b'#', b'$', b'%', b'&', 34, b'(', b')', b'*',
        b'+', b'<', b'_', b'>', b'?', b')', b'!', b'@', b'#', b'$', b'%', b'^', b'&', b'*', b'(',
        b':', b':', b'<', b'+', b'>', b'?', b'@', b'A', b'B', b'C', b'D', b'E', b'F', b'G',
        b'H', b'I', b'J', b'K', b'L', b'M', b'N', b'O', b'P', b'Q', b'R', b'S', b'T', b'U', b'V',
        b'W', b'X', b'Y', b'Z', b'[', b'!', b']', b'"', b'_', b'\'', b'A', b'B', b'C', b'D', b'E',
        b'F', b'G', b'H', b'I', b'J', b'K', b'L', b'M', b'N', b'O', b'P', b'Q', b'R', b'S', b'T',
        b'U', b'V', b'W', b'X', b'Y', b'Z', b'{', b'|', b'}', b'~', 127,
    ];
    if (key as usize) < SHIFTXFORM.len() {
        SHIFTXFORM[key as usize]
    } else {
        0
    }
}
