//! Zone memory allocation (z_zone.c).
//!
//! C keeps every block as a `memblock_t` header inline in one contiguous
//! buffer and hands out `void *` into it; the `user` field is a `void **`
//! that the zone writes the new address into (and clears on free) so the
//! owner — e.g. `lumpinfo[i].cache` — can tell when its block was purged.
//! Safe Rust cannot hold those raw pointers, so a block is identified by its
//! index in `blocks` and the `user` write-back goes through a side table of
//! `user_slots`: an allocation stores the block index there and free zeroes
//! it.  Block-list walking, the rover, splitting, coalescing and the capacity
//! accounting (`HEADER_SIZE`/`MEMZONE_OVERHEAD` mimic `sizeof(memblock_t)` /
//! `sizeof(memzone_t)`) follow the C exactly, so purges and the
//! "failed on allocation" error happen at the same points.

/// `ZONEID`: every live block carries it; freeing one without it is an error.
const ZONEID: u32 = 0x1d4a11;
/// `MEM_ALIGN`, i.e. `sizeof(void *)` on the target.
const MEM_ALIGN: u32 = 8;
/// `sizeof(memblock_t)` on x86-64: size/user/tag/id/next/prev with padding.
const HEADER_SIZE: u32 = 40;
/// `sizeof(memzone_t)`: the sentinel header before the first block.
const MEMZONE_OVERHEAD: u32 = 56;
/// `MINFRAGMENT`: leftover at or below this is absorbed, not split off.
const MINFRAGMENT: u32 = 64;
/// `DEFAULT_RAM` MiB; `I_ZoneBase` allocates this much (no `-mb` in the cases).
pub const ZONE_SIZE: u32 = 6 * 1024 * 1024;

/// `PU_STATIC` — static for the whole execution.
pub const PU_STATIC: i32 = 1;
/// `PU_SOUND` — static while playing.
pub const PU_SOUND: i32 = 2;
/// `PU_MUSIC` — static while playing.
pub const PU_MUSIC: i32 = 3;
/// `PU_FREE` — a free block.
pub const PU_FREE: i32 = 4;
/// `PU_LEVEL` — static until the level is exited.
pub const PU_LEVEL: i32 = 5;
/// `PU_LEVSPEC` — a special thinker in a level.
pub const PU_LEVSPEC: i32 = 6;
/// `PU_PURGELEVEL` — tags at or above this may be purged for space.
pub const PU_PURGELEVEL: i32 = 7;
/// `PU_CACHE` — purgable cache.
pub const PU_CACHE: i32 = 8;
/// `PU_NUM_TAGS` — number of distinct tag types.
pub const PU_NUM_TAGS: i32 = 9;

/// A `memblock_t.user` of `NULL`.
const NO_USER: u32 = u32::MAX;
/// The block-list sentinel sits at index 0; a live block is never index 0.
const BLOCKLIST: u32 = 0;

struct MemBlock {
    /// The block's payload; empty while free (C leaves stale bytes here).
    data: Vec<u8>,
    /// `size`, including `HEADER_SIZE`, for capacity accounting.
    size: u32,
    /// Index into `Zone::user_slots`, or `NO_USER`.
    user_slot: u32,
    /// `tag`.
    tag: i32,
    /// `id`; `ZONEID` once allocated.
    id: u32,
    /// `next` block index, or `BLOCKLIST`.
    next: u32,
    /// `prev` block index, or `BLOCKLIST`.
    prev: u32,
}

/// `mainzone`: the one zone, plus the owner-pointer side table.
#[derive(Default)]
pub struct Zone {
    blocks: Vec<MemBlock>,
    user_slots: Vec<u32>,
    rover: u32,
    size: u32,
}

fn zone_error(msg: String) -> ! {
    panic!("I_Error: {msg}")
}

impl Zone {
    /// `Z_Init`: one free block spanning the zone after the sentinel header.
    pub fn z_init(&mut self) {
        self.size = ZONE_SIZE;
        self.blocks.clear();
        self.user_slots.clear();
        // blocks[0]: the block-list sentinel.
        self.blocks.push(MemBlock {
            data: Vec::new(),
            size: 0,
            user_slot: NO_USER,
            tag: PU_STATIC,
            id: 0,
            next: 1,
            prev: 1,
        });
        // blocks[1]: the single free block.
        self.blocks.push(MemBlock {
            data: Vec::new(),
            size: ZONE_SIZE - MEMZONE_OVERHEAD,
            user_slot: NO_USER,
            tag: PU_FREE,
            id: 0,
            next: BLOCKLIST,
            prev: BLOCKLIST,
        });
        self.rover = 1;
    }

    /// Allocate a fresh owner-pointer slot; returns its index.
    pub fn alloc_user_slot(&mut self) -> u32 {
        self.user_slots.push(0);
        (self.user_slots.len() - 1) as u32
    }

    /// `Z_Malloc`: the block index handed back stands in for C's `void *`.
    /// `user` is an owner-pointer slot to write the result into.
    pub fn z_malloc(&mut self, size: u32, tag: i32, user: Option<u32>) -> u32 {
        let size = (size.wrapping_add(MEM_ALIGN - 1) & !(MEM_ALIGN - 1)) + HEADER_SIZE;

        let mut base = self.rover;
        if self.blocks[self.blocks[base as usize].prev as usize].tag == PU_FREE {
            base = self.blocks[base as usize].prev;
        }
        let mut rover = base;
        let start = self.blocks[base as usize].prev;

        loop {
            if rover == start {
                zone_error(format!("Z_Malloc: failed on allocation of {size} bytes"));
            }
            let rover_tag = self.blocks[rover as usize].tag;
            if rover_tag != PU_FREE {
                if rover_tag < PU_PURGELEVEL {
                    // A non-purgable block: move base and rover past it.
                    base = self.blocks[rover as usize].next;
                    rover = base;
                } else {
                    // Purgable: free it, then re-anchor base and rover.
                    base = self.blocks[base as usize].prev;
                    self.z_free(rover);
                    base = self.blocks[base as usize].next;
                    rover = self.blocks[base as usize].next;
                }
            } else {
                rover = self.blocks[rover as usize].next;
            }
            let b = &self.blocks[base as usize];
            if b.tag == PU_FREE && b.size >= size {
                break;
            }
        }

        // Split off a free fragment when the leftover is worth keeping.
        let extra = self.blocks[base as usize].size - size;
        if extra > MINFRAGMENT {
            let newblock = self.blocks.len() as u32;
            self.blocks.push(MemBlock {
                data: Vec::new(),
                size: extra,
                user_slot: NO_USER,
                tag: PU_FREE,
                id: 0,
                next: BLOCKLIST,
                prev: BLOCKLIST,
            });
            let bn = self.blocks[base as usize].next;
            self.blocks[newblock as usize].prev = base;
            self.blocks[newblock as usize].next = bn;
            self.blocks[bn as usize].prev = newblock;
            self.blocks[base as usize].next = newblock;
            self.blocks[base as usize].size = size;
        }

        let user_slot = user.unwrap_or(NO_USER);
        if user_slot == NO_USER && tag >= PU_PURGELEVEL {
            zone_error("Z_Malloc: an owner is required for purgable blocks".to_string());
        }
        self.blocks[base as usize].user_slot = user_slot;
        self.blocks[base as usize].tag = tag;
        self.blocks[base as usize].data = vec![0; (size - HEADER_SIZE) as usize];
        self.blocks[base as usize].id = ZONEID;

        let result = base;
        if user_slot != NO_USER {
            self.user_slots[user_slot as usize] = result;
        }
        self.rover = self.blocks[base as usize].next;
        result
    }

    /// `Z_Free`: `ptr` is the block index C would have derived as
    /// `(byte *)ptr - sizeof(memblock_t)`.
    pub fn z_free(&mut self, ptr: u32) {
        let mut block = ptr;
        if self.blocks[block as usize].id != ZONEID {
            zone_error("Z_Free: freed a pointer without ZONEID".to_string());
        }
        let user_slot = self.blocks[block as usize].user_slot;
        if self.blocks[block as usize].tag != PU_FREE && user_slot != NO_USER {
            self.user_slots[user_slot as usize] = 0;
        }
        self.blocks[block as usize].tag = PU_FREE;
        self.blocks[block as usize].user_slot = NO_USER;
        self.blocks[block as usize].id = 0;
        self.blocks[block as usize].data.clear();

        let other = self.blocks[block as usize].prev;
        if self.blocks[other as usize].tag == PU_FREE {
            self.blocks[other as usize].size += self.blocks[block as usize].size;
            let bn = self.blocks[block as usize].next;
            self.blocks[other as usize].next = bn;
            self.blocks[bn as usize].prev = other;
            if block == self.rover {
                self.rover = other;
            }
            block = other;
        }
        let next = self.blocks[block as usize].next;
        if self.blocks[next as usize].tag == PU_FREE {
            self.blocks[block as usize].size += self.blocks[next as usize].size;
            let nn = self.blocks[next as usize].next;
            self.blocks[block as usize].next = nn;
            self.blocks[nn as usize].prev = block;
            if next == self.rover {
                self.rover = block;
            }
        }
    }

    /// `Z_FreeTags`: free every block whose tag is in `[low, high]`.
    pub fn z_free_tags(&mut self, low: i32, high: i32) {
        let mut block = self.blocks[BLOCKLIST as usize].next;
        while block != BLOCKLIST {
            let next = self.blocks[block as usize].next;
            let tag = self.blocks[block as usize].tag;
            if tag != PU_FREE && tag >= low && tag <= high {
                self.z_free(block);
            }
            block = next;
        }
    }

    /// `Z_ChangeTag`: `ptr` is a block index.
    pub fn z_change_tag(&mut self, ptr: u32, tag: i32) {
        if self.blocks[ptr as usize].id != ZONEID {
            zone_error("Z_ChangeTag: block without a ZONEID!".to_string());
        }
        if tag >= PU_PURGELEVEL && self.blocks[ptr as usize].user_slot == NO_USER {
            zone_error("Z_ChangeTag: an owner is required for purgable blocks".to_string());
        }
        self.blocks[ptr as usize].tag = tag;
    }

    /// `Z_ChangeUser`: repoint a block's owner slot.
    pub fn z_change_user(&mut self, ptr: u32, user: u32) {
        if self.blocks[ptr as usize].id != ZONEID {
            zone_error("Z_ChangeUser: Tried to change user for invalid block!".to_string());
        }
        self.blocks[ptr as usize].user_slot = user;
        self.user_slots[user as usize] = ptr;
    }

    /// `Z_FreeMemory`: total bytes in free or purgable blocks.
    pub fn z_free_memory(&self) -> u32 {
        let mut free = 0u32;
        let mut block = self.blocks[BLOCKLIST as usize].next;
        while block != BLOCKLIST {
            let b = &self.blocks[block as usize];
            if b.tag == PU_FREE || b.tag >= PU_PURGELEVEL {
                free += b.size;
            }
            block = b.next;
        }
        free
    }

    /// `Z_ZoneSize`.
    pub fn z_zone_size(&self) -> u32 {
        self.size
    }

    /// The block index currently stored in an owner-pointer slot (0 = none).
    pub fn user_slot(&self, slot: u32) -> u32 {
        self.user_slots[slot as usize]
    }

    /// Read a block's payload.
    pub fn block_data(&self, block: u32) -> &[u8] {
        &self.blocks[block as usize].data
    }

    /// Write a block's payload (truncated to the block's capacity).
    pub fn write_block_data(&mut self, block: u32, data: &[u8]) {
        let b = &mut self.blocks[block as usize];
        let n = data.len().min(b.data.len());
        b.data[..n].copy_from_slice(&data[..n]);
    }

    /// A `u32` at byte offset `at` within a block's payload, little-endian.
    pub fn read_u32(&self, block: u32, at: usize) -> u32 {
        let d = self.block_data(block);
        u32::from_le_bytes([d[at], d[at + 1], d[at + 2], d[at + 3]])
    }

    /// Store a `u32` at byte offset `at` within a block's payload.
    pub fn write_u32(&mut self, block: u32, at: usize, v: u32) {
        let b = &mut self.blocks[block as usize];
        b.data[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
}
impl Zone {
    /// Mutable access to a block's payload.
    pub fn block_data_mut(&mut self, block: u32) -> &mut [u8] {
        &mut self.blocks[block as usize].data
    }
}
