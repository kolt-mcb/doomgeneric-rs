//! WAD file reading (w_wad.c, w_file.c, w_file_stdc.c): the lump directory,
//! the name hash table and the lump cache.
//!
//! C keeps `lumpinfo`, `numlumps` and `lumphash` as file globals and hands
//! out `void *` into the zone for a cached lump. Here the directory is a
//! `Vec<LumpInfo>` and a cached lump is a `Zone` block index standing in for
//! that pointer. `lumpinfo[i].cache` becomes `LumpInfo::cache_slot`, a zone
//! *user slot*: the zone writes the block index into it when the lump is
//! cached and zeroes it when the lump is purged, so testing
//! `zone.user_slot(slot) != 0` behaves exactly like C's `cache != NULL` —
//! which is what makes an evicted lump get reloaded instead of reused stale.
//!
//! The stdc file backend never memory-maps (`wad.mapped` stays NULL), so
//! every cached lump goes through the zone, as in C.

use crate::engine::Engine;

use std::fs;
use std::io;

use crate::z_zone::{Zone, PU_CACHE, PU_STATIC};

/// `lumpinfo_t.cache == NULL`: the lump is not cached.
const NO_SLOT: u32 = u32::MAX;
/// `lumpinfo_t.next == NULL`, and an empty `lumphash` entry.
const NO_NEXT: u32 = u32::MAX;

fn wad_error(msg: String) -> ! {
    panic!("I_Error: {msg}")
}

/// One directory entry: where a lump lives and its (up to 8 byte) name.
#[derive(Clone)]
pub struct LumpInfo {
    /// Index into `Wads::files`.
    pub file: usize,
    pub position: i32,
    pub size: i32,
    pub name: [u8; 8],
    /// `lumpinfo_t.cache`: a zone user slot, or `NO_SLOT` while uncached.
    pub cache_slot: u32,
    /// `lumpinfo_t.next`: the next lump in this hash bucket, or `NO_NEXT`.
    pub next: u32,
}

impl LumpInfo {
    /// The name as C sees it: bytes up to the first NUL.
    pub fn name_bytes(&self) -> &[u8] {
        let n = self.name.iter().position(|&c| c == 0).unwrap_or(8);
        &self.name[..n]
    }
}

/// `W_LumpNameHash`: djb2, modded to strings of at most 8 characters.
pub fn lump_name_hash(name: &[u8]) -> u32 {
    let mut result: u32 = 5381;
    for &c in name.iter().take(8) {
        if c == 0 {
            break;
        }
        let upper = if c.is_ascii_lowercase() { c.to_ascii_uppercase() } else { c };
        result = ((result << 5) ^ result) ^ upper as u32;
    }
    result
}

/// All loaded files and their lumps in load order (`lumpinfo`, `numlumps`).
#[derive(Default)]
pub struct Wads {
    files: Vec<Vec<u8>>,
    pub lumps: Vec<LumpInfo>,
    /// `lumphash`: a zone block of `numlumps` 8 byte bucket heads, or `None`
    /// before `generate_hash_table`. Only its size matters to the zone, so
    /// the 4 byte lump indices it really holds are stored in 8 byte slots.
    lumphash: Option<u32>,
}

fn le32(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

impl Wads {
    pub fn new() -> Self {
        Self::default()
    }

    /// `numlumps`.
    pub fn num_lumps(&self) -> usize {
        self.lumps.len()
    }

    /// `W_AddFile`: a `.wad` file adds its directory; any other file is one lump
    /// named after the file's base name.
    pub fn add_file(&mut self, zone: &mut Zone, path: &str) -> io::Result<()> {
        let data = fs::read(path)?;
        let file = self.files.len();
        let is_wad = path.len() >= 3 && path.as_bytes()[path.len() - 3..].eq_ignore_ascii_case(b"wad");

        // C Z_Mallocs the `filelump_t` directory in the zone, fills it, then
        // Z_Frees it; reproduce both so the zone's free list evolves as it
        // does in C.
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, format!("{path}: {m}"));
        let dir_len: u32;
        let mut entries: Vec<[u8; 16]> = Vec::new();
        if !is_wad {
            dir_len = 16;
            let mut name = [0u8; 8];
            let base = path.rsplit('/').next().unwrap_or(path);
            let base = base.split('.').next().unwrap_or(base);
            for (d, s) in name.iter_mut().zip(base.bytes()) {
                *d = s.to_ascii_uppercase();
            }
            let mut e = [0u8; 16];
            e[8..].copy_from_slice(&name);
            entries.push(e);
        } else {
            if data.len() < 12 {
                return Err(bad("too short for a WAD header"));
            }
            if &data[0..4] != b"IWAD" && &data[0..4] != b"PWAD" {
                return Err(bad("doesn't have IWAD or PWAD id"));
            }
            let numlumps = le32(&data, 4);
            let infotableofs = le32(&data, 8);
            if numlumps < 0 || infotableofs < 0 {
                return Err(bad("bad directory"));
            }
            let (n, ofs) = (numlumps as usize, infotableofs as usize);
            if ofs.checked_add(n * 16).is_none_or(|end| end > data.len()) {
                return Err(bad("directory runs past the end of the file"));
            }
            dir_len = (n as u32).wrapping_mul(16);
            for i in 0..n {
                let e = ofs + i * 16;
                let mut name = [0u8; 8];
                name.copy_from_slice(&data[e + 8..e + 16]);
                // strncpy: nothing after the first NUL.
                if let Some(z) = name.iter().position(|&c| c == 0) {
                    name[z..].fill(0);
                }
                let mut entry = [0u8; 16];
                entry[..4].copy_from_slice(&le32(&data, e).to_le_bytes());
                entry[4..8].copy_from_slice(&le32(&data, e + 4).to_le_bytes());
                entry[8..].copy_from_slice(&name);
                entries.push(entry);
            }
        }

        // C reads the directory table into the zone (`W_Read(..., fileinfo,
        // length)`) and copies from there; keep the bytes there too.
        let dir = zone.z_malloc(dir_len, PU_STATIC, None);
        let mut flat = Vec::with_capacity(entries.len() * 16);
        for e in &entries {
            flat.extend_from_slice(e);
        }
        zone.write_block_data(dir, &flat);
        for e in &entries {
            let mut name = [0u8; 8];
            name.copy_from_slice(&e[8..]);
            let position = i32::from_le_bytes([e[0], e[1], e[2], e[3]]);
            let size = i32::from_le_bytes([e[4], e[5], e[6], e[7]]);
            self.lumps.push(LumpInfo {
                file,
                position,
                size,
                name,
                cache_slot: NO_SLOT,
                next: NO_NEXT,
            });
        }
        self.files.push(data);
        zone.z_free(dir);

        if let Some(h) = self.lumphash {
            self.lumphash = None;
            zone.z_free(h);
        }
        Ok(())
    }

    /// `W_GenerateHashTable`: bucket each lump by name hash, hooking each at
    /// the head of its bucket, so a chain runs from the highest lump number
    /// down — the same order the linear search scans in.
    pub fn generate_hash_table(&mut self, zone: &mut Zone) {
        if let Some(h) = self.lumphash {
            self.lumphash = None;
            zone.z_free(h);
        }
        let n = self.lumps.len();
        if n == 0 {
            return;
        }
        // Z_Malloc(sizeof(lumpinfo_t *) * numlumps, PU_STATIC, NULL), then
        // memset to all-NULL; an empty bucket is NO_NEXT here.
        let bytes = n * 8;
        let block = zone.z_malloc((n as u32).wrapping_mul(8), PU_STATIC, None);
        zone.write_block_data(block, &vec![0xffu8; bytes]);
        self.lumphash = Some(block);
        for i in 0..n {
            let h = (lump_name_hash(&self.lumps[i].name) as usize) % n;
            let head = zone.read_u32(block, h * 8);
            zone.write_u32(block, h * 8, i as u32);
            self.lumps[i].next = head;
        }
    }

    /// `W_CheckNumForName`: the last lump whose name matches `name`
    /// (first 8 characters, ignoring case), or -1.
    pub fn check_num_for_name(&self, zone: &Zone, name: &[u8]) -> i32 {
        let want: Vec<u8> = name.iter().take(8).take_while(|&&c| c != 0).copied().collect();
        if let Some(block) = self.lumphash {
            let n = self.lumps.len();
            let mut p = zone.read_u32(block, (lump_name_hash(&want) as usize % n) * 8);
            while p != NO_NEXT {
                if self.lumps[p as usize].name_bytes().eq_ignore_ascii_case(&want) {
                    return p as i32;
                }
                p = self.lumps[p as usize].next;
            }
            return -1;
        }
        // No hash table yet: scan backwards so patch lumps take precedence.
        for (i, l) in self.lumps.iter().enumerate().rev() {
            if l.name_bytes().eq_ignore_ascii_case(&want) {
                return i as i32;
            }
        }
        -1
    }

    /// `W_GetNumForName`: `check_num_for_name`, or `I_Error` if absent.
    pub fn get_num_for_name(&self, zone: &Zone, name: &[u8]) -> i32 {
        let i = self.check_num_for_name(zone, name);
        if i < 0 {
            let shown: Vec<u8> = name.iter().take_while(|&&c| c != 0).copied().collect();
            wad_error(format!("W_GetNumForName: {} not found!", String::from_utf8_lossy(&shown)));
        }
        i
    }

    /// `W_LumpLength`.
    pub fn lump_length(&self, lump: usize) -> i32 {
        self.lumps[lump].size
    }

    /// `W_ReadLump`: the lump's bytes. Errors if the file is too short.
    pub fn read_lump(&self, lump: usize) -> io::Result<&[u8]> {
        let l = &self.lumps[lump];
        let file = &self.files[l.file];
        let (pos, size) = (l.position.max(0) as usize, l.size.max(0) as usize);
        pos.checked_add(size)
            .and_then(|end| file.get(pos..end))
            .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, format!("W_ReadLump: short read on lump {lump}")))
    }

    /// `W_CacheLumpNum`: the lump's data in the zone, loaded if it is not
    /// there already. Returns the zone block index standing in for C's
    /// `void *`; read it with `Zone::block_data`.
    pub fn cache_lump_num(&mut self, zone: &mut Zone, lumpnum: usize, tag: i32) -> u32 {
        if lumpnum >= self.lumps.len() {
            wad_error(format!("W_CacheLumpNum: {lumpnum} >= numlumps"));
        }
        let slot = self.lumps[lumpnum].cache_slot;
        if slot != NO_SLOT {
            let cached = zone.user_slot(slot);
            if cached != 0 {
                // Already cached, so just switch the zone tag.
                zone.z_change_tag(cached, tag);
                return cached;
            }
        }
        let len = self.lumps[lumpnum].size;
        if len < 0 {
            wad_error(format!("W_LumpLength: {len} < 0 on lump {lumpnum}"));
        }
        let slot = if slot == NO_SLOT { zone.alloc_user_slot() } else { slot };
        let block = zone.z_malloc(len.max(0) as u32, tag, Some(slot));
        self.lumps[lumpnum].cache_slot = slot;
        // W_ReadLump into the block just allocated.
        let data = self
            .read_lump(lumpnum)
            .unwrap_or_else(|e| wad_error(format!("W_ReadLump: {e}")));
        zone.write_block_data(block, data);
        block
    }

    /// `W_CacheLumpName`.
    pub fn cache_lump_name(&mut self, zone: &mut Zone, name: &[u8], tag: i32) -> u32 {
        let n = self.get_num_for_name(zone, name) as usize;
        self.cache_lump_num(zone, n, tag)
    }

    /// `W_ReleaseLumpNum`: hand a cached lump back to the cache. C calls
    /// `Z_ChangeTag` unconditionally; skipping an uncached lump only avoids
    /// dereferencing a NULL pointer that C would trip over anyway.
    pub fn release_lump_num(&mut self, zone: &mut Zone, lumpnum: usize) {
        if lumpnum >= self.lumps.len() {
            wad_error(format!("W_ReleaseLumpNum: {lumpnum} >= numlumps"));
        }
        let slot = self.lumps[lumpnum].cache_slot;
        if slot != NO_SLOT {
            let cached = zone.user_slot(slot);
            if cached != 0 {
                zone.z_change_tag(cached, PU_CACHE);
            }
        }
    }

    /// `W_ReleaseLumpName`.
    pub fn release_lump_name(&mut self, zone: &mut Zone, name: &[u8]) {
        let n = self.get_num_for_name(zone, name) as usize;
        self.release_lump_num(zone, n);
    }
}
/// `W_Init` (w_wad.c): reset the WAD list. Nothing to do because a fresh
/// `Wads` already starts empty and unhashed.
pub fn w_init(_eng: &mut Engine) {}

/// `unique_lumps` (w_wad.c): one lump that only ever appears in a given
/// mission's IWAD.
const UNIQUE_LUMPS: [(crate::d_iwad::GameMission, &[u8]); 4] = [
    (crate::d_iwad::GameMission::Doom, b"POSSA1"),
    (crate::d_iwad::GameMission::Heretic, b"IMPXA1"),
    (crate::d_iwad::GameMission::Hexen, b"ETTNA1"),
    (crate::d_iwad::GameMission::Strife, b"AGRDA1"),
];

/// `W_CheckCorrectIWAD` (w_wad.c): refuse an IWAD whose marker lumps belong
/// to a different mission.
pub fn w_check_correct_iwad(eng: &mut Engine, mission: crate::d_iwad::GameMission) {
    for (other, lumpname) in UNIQUE_LUMPS {
        if mission == other {
            continue;
        }

        if eng.wads.check_num_for_name(&eng.zone, lumpname) >= 0 {
            eng.i_error(&format!(
                "\nYou are trying to use a {} IWAD file with the {}{} binary.\n\
                 This isn't going to work.\nYou probably want to use the {}{} binary.",
                crate::d_iwad::d_suggest_game_name(other, crate::d_iwad::GameMode::Indetermined),
                crate::d_mode::PROGRAM_PREFIX,
                crate::d_mode::d_game_mission_string(mission),
                crate::d_mode::PROGRAM_PREFIX,
                crate::d_mode::d_game_mission_string(other),
            ));
        }
    }
}
