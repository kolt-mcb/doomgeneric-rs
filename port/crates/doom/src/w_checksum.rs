//! SHA-1 and the WAD directory checksum (sha1.c, w_checksum.c).

use crate::engine::Engine;
use crate::w_wad::LumpInfo;

/// `sha1_context_s` (sha1.h).
#[derive(Clone)]
pub struct Sha1 {
    /// `h0` .. `h4`.
    pub h: [u32; 5],
    /// `nblocks`.
    pub nblocks: u64,
    /// `buf`: the partial 64-byte block.
    pub buf: [u8; 64],
    /// `count`: how much of `buf` is filled.
    pub count: u32,
}

/// The SHA-1 initial hash values.
const H0: [u32; 5] = [
    0x67452301,
    0xefcdab89,
    0x98badcfe,
    0x10325476,
    0xc3d2e1f0,
];

/// `SHA1_Init`.
pub fn sha1_init() -> Sha1 {
    Sha1 { h: H0, nblocks: 0, buf: [0u8; 64], count: 0 }
}

/// The SHA-1 round constants and the per-round function selector.
fn round(k: u32) -> (u32, fn(u32, u32, u32) -> u32) {
    fn choice(b: u32, c: u32, d: u32) -> u32 {
        (b & c) | ((!b) & d)
    }

    fn parity(b: u32, c: u32, d: u32) -> u32 {
        b ^ c ^ d
    }

    fn majority(b: u32, c: u32, d: u32) -> u32 {
        (b & c) | (b & d) | (c & d)
    }

    match k {
        0..=19 => (0x5a827999, choice),
        20..=39 => (0x6ed9eba1, parity),
        40..=59 => (0x8f1bbcdc, majority),
        _ => (0xca62c1d6, parity),
    }
}

/// `SHA1_Transform`: fold one 64-byte block into the hash state.
fn sha1_transform(h: &mut [u32; 5], block: &[u8; 64]) {
    let mut w = [0u32; 80];

    for i in 0..16 {
        w[i] = u32::from_be_bytes([
            block[i * 4],
            block[i * 4 + 1],
            block[i * 4 + 2],
            block[i * 4 + 3],
        ]);
    }

    for i in 16..80 {
        w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
    }

    let [mut a, mut b, mut c, mut d, mut e] = *h;

    for i in 0..80 {
        let (k, f) = round(i as u32);

        let tmp = a
            .rotate_left(5)
            .wrapping_add(f(b, c, d))
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(w[i]);

        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = tmp;
    }

    h[0] = h[0].wrapping_add(a);
    h[1] = h[1].wrapping_add(b);
    h[2] = h[2].wrapping_add(c);
    h[3] = h[3].wrapping_add(d);
    h[4] = h[4].wrapping_add(e);
}

/// `SHA1_Update`.
pub fn sha1_update(ctx: &mut Sha1, data: &[u8]) {
    for &byte in data {
        ctx.buf[ctx.count as usize] = byte;
        ctx.count += 1;

        if ctx.count == 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&ctx.buf);
            sha1_transform(&mut ctx.h, &block);
            ctx.nblocks += 1;
            ctx.count = 0;
        }
    }
}

/// `SHA1_UpdateInt32`: the value in big-endian order.
pub fn sha1_update_int32(ctx: &mut Sha1, val: u32) {
    let buf = val.to_be_bytes();
    sha1_update(ctx, &buf);
}

/// `SHA1_UpdateString`: the string and its terminating NUL.
pub fn sha1_update_string(ctx: &mut Sha1, s: &str) {
    let mut data = s.as_bytes().to_vec();
    data.push(0);
    sha1_update(ctx, &data);
}

/// `SHA1_Final`.
pub fn sha1_final(ctx: &mut Sha1) -> [u8; 20] {
    let bit_len = ctx.nblocks.wrapping_mul(512).wrapping_add((ctx.count as u64) * 8);

    // Pad with 0x80 then zeros, then the 64-bit big-endian length.
    let mut pad = vec![0u8; 1];
    pad[0] = 0x80;

    let remaining = if ctx.count < 56 { 56 - ctx.count as usize } else { 120 - ctx.count as usize };
    pad.extend(std::iter::repeat(0u8).take(remaining));
    pad.extend(bit_len.to_be_bytes());

    sha1_update(ctx, &pad);

    let mut digest = [0u8; 20];
    for i in 0..5 {
        digest[i * 4..i * 4 + 4].copy_from_slice(&ctx.h[i].to_be_bytes());
    }

    digest
}

/// `ChecksumAddLump`.
fn checksum_add_lump(ctx: &mut Sha1, lump: &LumpInfo) {
    let name = String::from_utf8_lossy(lump.name_bytes()).into_owned();

    sha1_update_string(ctx, &name);
    sha1_update_int32(ctx, lump.file as u32);
    sha1_update_int32(ctx, lump.position as u32);
    sha1_update_int32(ctx, lump.size as u32);
}

/// `W_Checksum` (w_checksum.c): a SHA-1 over the whole WAD directory.
///
/// C's `GetFileNumber(lump->wad_file)` walks `open_wadfiles` and appends an
/// entry for a file it has not seen before, so the number is the index of the
/// WAD the lump was loaded from — which is `lumpinfo.file` here.
pub fn w_checksum(eng: &Engine) -> [u8; 20] {
    let mut ctx = sha1_init();

    for lump in eng.wads.lumps.iter() {
        checksum_add_lump(&mut ctx, lump);
    }

    sha1_final(&mut ctx)
}