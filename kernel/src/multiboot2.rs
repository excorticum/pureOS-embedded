//! Multiboot2 information parsing (minimal, safe subset)

/// Multiboot2 magic value passed in EAX
pub const MULTIBOOT2_MAGIC: u32 = 0x36d76289;

/// Fixed header of the Multiboot2 information structure
#[repr(C)]
pub struct Multiboot2Info {
    pub total_size: u32,
    pub reserved: u32,
    // Tags follow...
}

/// Generic tag header
#[repr(C)]
pub struct TagHeader {
    pub typ: u32,
    pub size: u32,
}

/// Known tag types we care about
pub mod tag_type {
    pub const END: u32 = 0;
    pub const CMDLINE: u32 = 1;
    pub const BOOT_LOADER_NAME: u32 = 2;
    pub const MODULE: u32 = 3;
    pub const MEMORY_MAP: u32 = 6;
    pub const FRAMEBUFFER: u32 = 8;
}

/// Very small helper to iterate tags safely
pub struct TagIterator {
    current: *const u8,
    end: *const u8,
}

impl TagIterator {
    /// # Safety
    /// `info` must point to a valid Multiboot2 information structure
    pub unsafe fn new(info: *const Multiboot2Info) -> Self {
        let total_size = (*info).total_size as usize;
        let start = (info as *const u8).add(8); // skip fixed header
        let end = (info as *const u8).add(total_size);

        Self {
            current: start,
            end,
        }
    }
}

impl Iterator for TagIterator {
    type Item = *const TagHeader;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current >= self.end {
            return None;
        }

        let header = self.current as *const TagHeader;
        let size = unsafe { (*header).size as usize };

        // Tags are 8-byte aligned
        let aligned_size = (size + 7) & !7;

        if aligned_size == 0 {
            return None;
        }

        let next = unsafe { self.current.add(aligned_size) };
        self.current = next;

        // End tag has type 0 and size 8
        if unsafe { (*header).typ } == tag_type::END {
            return None;
        }

        Some(header)
    }
}

/// Raw framebuffer information extracted from the Multiboot2 tag
#[derive(Debug, Clone, Copy)]
pub struct RawFramebuffer {
    pub addr: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
}

/// Try to extract framebuffer information if present
pub unsafe fn find_framebuffer(info: *const Multiboot2Info) -> Option<RawFramebuffer> {
    if info.is_null() {
        return None;
    }

    for tag in TagIterator::new(info) {
        let header = &*tag;
        if header.typ == tag_type::FRAMEBUFFER && header.size >= 32 {
            // Multiboot2 Framebuffer tag layout (partial):
            // u32 type, u32 size
            // u64 framebuffer_addr
            // u32 pitch
            // u32 width
            // u32 height
            // u8  bpp
            // u8  type (1 = RGB, etc.)
            // ... color info

            let base = tag as *const u8;

            let addr = core::ptr::read_unaligned(base.add(8) as *const u64);
            let pitch = core::ptr::read_unaligned(base.add(16) as *const u32);
            let width = core::ptr::read_unaligned(base.add(20) as *const u32);
            let height = core::ptr::read_unaligned(base.add(24) as *const u32);
            let bpp = *base.add(28);

            return Some(RawFramebuffer {
                addr,
                pitch,
                width,
                height,
                bpp,
            });
        }
    }

    None
}
