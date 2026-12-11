//! Graphic patches (patches.h, v_video.c): reading a patch out of its
//! zone block. A patch is a WAD lump, so these helpers only read bytes.

/// The patch header is four shorts followed by the column table.
pub const HEADER_SIZE: usize = 8;

/// Read a little-endian `short` at `at`.
pub fn short_at(data: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([data[at], data[at + 1]])
}

/// Read a little-endian `unsigned` at `at`.
pub fn long_at(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

/// `patch->width`.
pub fn width(data: &[u8]) -> i32 {
    short_at(data, 0) as i32
}

/// `patch->height`.
pub fn height(data: &[u8]) -> i32 {
    short_at(data, 2) as i32
}

/// `patch->leftoffset`.
pub fn left_offset(data: &[u8]) -> i32 {
    short_at(data, 4) as i32
}

/// `patch->topoffset`.
pub fn top_offset(data: &[u8]) -> i32 {
    short_at(data, 6) as i32
}

/// `patch->columnofs[col]`: where column `col`'s post list starts.
pub fn column_offset(data: &[u8], col: i32) -> u32 {
    long_at(data, HEADER_SIZE + 4 * col as usize)
}

/// One post of a column: `topdelta`, `length`, then `length` pixels.
pub struct Column<'a> {
    pub topdelta: u8,
    pub length: u8,
    pub data: &'a [u8],
    /// Where the next post starts.
    pub next: usize,
}

/// The post at byte offset `at` within the patch.
pub fn column_at(data: &[u8], at: usize) -> Column<'_> {
    let topdelta = data[at];
    let length = data[at + 1];
    Column {
        topdelta,
        length,
        data: &data[at + 3..at + 3 + length as usize],
        next: at + 3 + length as usize + 1,
    }
}
