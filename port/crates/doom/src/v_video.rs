//! Screen drawing (v_video.c). Patches live in the zone as WAD lumps, so
//! every `patch_t *` here is a zone block index.

use crate::engine::{Engine, SCREENHEIGHT, SCREENWIDTH};
use crate::{m_bbox, patch};

/// `V_MarkRect`.
pub fn v_mark_rect(eng: &mut Engine, x: i32, y: i32, width: i32, height: i32) {
    // If we are temporarily using an alternate screen, do not affect the
    // update box.
    if eng.dest_screen == eng.video_buffer {
        m_bbox::m_add_to_box(&mut eng.dirtybox, x, y);
        m_bbox::m_add_to_box(
            &mut eng.dirtybox,
            x.wrapping_add(width - 1),
            y.wrapping_add(height - 1),
        );
    }
}

/// `V_DrawPatch`.
pub fn v_draw_patch(eng: &mut Engine, x: i32, y: i32, block: u32) {
    let (w, h, top_offset, left_offset) = {
        let d = eng.zone.block_data(block);
        (
            patch::width(d),
            patch::height(d),
            patch::top_offset(d),
            patch::left_offset(d),
        )
    };
    let x = x.wrapping_sub(left_offset);
    let y = y.wrapping_sub(top_offset);

    if x < 0
        || x.wrapping_add(w) > SCREENWIDTH as i32
        || y < 0
        || y.wrapping_add(h) > SCREENHEIGHT as i32
    {
        eng.i_error(&format!(
            "Bad V_DrawPatch x={x} y={y} patch.width={w} patch.height={h} topoffset={top_offset} leftoffset={left_offset}"
        ));
    }

    v_mark_rect(eng, x, y, w, h);

    // C walks the patch in place while writing to the screen; copying the
    // patch out keeps the zone borrow checker happy at no real cost.
    let data = eng.zone.block_data(block).to_vec();
    let screen = eng.zone.block_data_mut(eng.dest_screen);

    let mut desttop = y as usize * SCREENWIDTH + x as usize;
    for col in 0..w as usize {
        let mut at = patch::column_offset(&data, col as i32) as usize;
        // Step through the posts in the column.
        while data[at] != 0xff {
            let column = patch::column_at(&data, at);
            let mut dest = desttop + column.topdelta as usize * SCREENWIDTH;
            for &b in column.data {
                screen[dest] = b;
                dest += SCREENWIDTH;
            }
            at = column.next;
        }
        desttop += 1;
    }
}

/// `V_DrawPatchDirect`.
pub fn v_draw_patch_direct(eng: &mut Engine, x: i32, y: i32, block: u32) {
    v_draw_patch(eng, x, y, block);
}

/// `V_CopyRect`.
pub fn v_copy_rect(
    eng: &mut Engine,
    srcx: i32,
    srcy: i32,
    source: u32,
    width: i32,
    height: i32,
    destx: i32,
    desty: i32,
) {
    if srcx < 0
        || srcx.wrapping_add(width) > SCREENWIDTH as i32
        || srcy < 0
        || srcy.wrapping_add(height) > SCREENHEIGHT as i32
        || destx < 0
        || destx.wrapping_add(width) > SCREENWIDTH as i32
        || desty < 0
        || desty.wrapping_add(height) > SCREENHEIGHT as i32
    {
        eng.i_error("Bad V_CopyRect");
    }

    v_mark_rect(eng, destx, desty, width, height);

    let data = eng.zone.block_data(source).to_vec();
    let screen = eng.zone.block_data_mut(eng.dest_screen);
    for row in 0..height as usize {
        let s = (srcy as usize + row) * SCREENWIDTH + srcx as usize;
        let d = (desty as usize + row) * SCREENWIDTH + destx as usize;
        screen[d..d + width as usize].copy_from_slice(&data[s..s + width as usize]);
    }
}

/// `V_RestoreBuffer` (v_video.c): put `dest_screen` back on the real one.
pub fn v_restore_buffer(eng: &mut Engine) {
    eng.dest_screen = eng.video_buffer;
}

/// `V_Init` (v_video.c): a no-op since the separate status bar screen was
/// removed.
pub fn v_init(_eng: &mut Engine) {}

/// `V_UseBuffer` (v_video.c): redirect drawing at `block` instead of
/// `I_VideoBuffer` until `V_RestoreBuffer` runs.
pub fn v_use_buffer(eng: &mut Engine, block: u32) {
    eng.dest_screen = block;
}

/// `V_DrawMouseSpeedBox` (v_video.c): the widget `-testcontrols` draws in the
/// corner to show the current mouse speed. Only reached when `testcontrols`
/// is set, which the title screen cases never do.
pub fn v_draw_mouse_speed_box(eng: &mut Engine, speed: i32) {
    let _ = (eng, speed);
    todo!("V_DrawMouseSpeedBox")
}
