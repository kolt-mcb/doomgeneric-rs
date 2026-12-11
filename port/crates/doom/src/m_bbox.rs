//! Bounding boxes (m_bbox.c).

/// `BOXTOP`.
pub const BOXTOP: usize = 0;
/// `BOXBOTTOM`.
pub const BOXBOTTOM: usize = 1;
/// `BOXLEFT`.
pub const BOXLEFT: usize = 2;
/// `BOXRIGHT`.
pub const BOXRIGHT: usize = 3;

/// `M_ClearBox`.
pub fn m_clear_box(box_: &mut [i32; 4]) {
    box_[BOXTOP] = i32::MIN;
    box_[BOXRIGHT] = i32::MIN;
    box_[BOXBOTTOM] = i32::MAX;
    box_[BOXLEFT] = i32::MAX;
}

/// `M_AddToBox`.
pub fn m_add_to_box(box_: &mut [i32; 4], x: i32, y: i32) {
    if x < box_[BOXLEFT] {
        box_[BOXLEFT] = x;
    } else if x > box_[BOXRIGHT] {
        box_[BOXRIGHT] = x;
    }
    if y < box_[BOXBOTTOM] {
        box_[BOXBOTTOM] = y;
    } else if y > box_[BOXTOP] {
        box_[BOXTOP] = y;
    }
}
