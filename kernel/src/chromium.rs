//! Chromium integration & hand-off
//!
//! This module prepares the environment for launching Chromium as the single
//! process of the unikernel. In the current prototype the actual binary is
//! still a stub. The design is ready for a real Multiboot2 module containing
//! a sealed Chromium binary.

use crate::framebuffer::Framebuffer;
use crate::multiboot2::{self, Multiboot2Info};

/// Information about a loaded Multiboot2 module (used for Chromium)
#[derive(Debug, Clone, Copy)]
pub struct ModuleInfo {
    pub start: u64,
    pub end: u64,
    pub cmdline: Option<&'static str>,
}

impl ModuleInfo {
    pub fn size(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }
}

/// Try to find the first Multiboot2 module (expected to be Chromium)
pub unsafe fn find_chromium_module(info: *const Multiboot2Info) -> Option<ModuleInfo> {
    if info.is_null() {
        return None;
    }

    for tag in multiboot2::TagIterator::new(info) {
        let header = &*tag;
        if header.typ == multiboot2::tag_type::MODULE && header.size >= 16 {
            let base = tag as *const u8;

            // Multiboot2 Module tag layout:
            // u32 type, u32 size
            // u32 mod_start
            // u32 mod_end
            // char cmdline[]  (null-terminated)

            let start = core::ptr::read_unaligned(base.add(8) as *const u32) as u64;
            let end = core::ptr::read_unaligned(base.add(12) as *const u32) as u64;

            // cmdline starts at offset 16
            let cmdline_ptr = base.add(16);
            let cmdline = if *cmdline_ptr != 0 {
                // Very simple C-string to &str conversion (assumes valid UTF-8)
                let mut len = 0;
                while *cmdline_ptr.add(len) != 0 && len < 256 {
                    len += 1;
                }
                let slice = core::slice::from_raw_parts(cmdline_ptr, len);
                core::str::from_utf8(slice).ok()
            } else {
                None
            };

            return Some(ModuleInfo {
                start,
                end,
                cmdline,
            });
        }
    }

    None
}

/// Hand-off structure that would be passed to Chromium
/// (in a real implementation this would be placed in a known memory location
/// or passed via registers / a well-defined ABI)
#[repr(C)]
pub struct ChromiumHandoff {
    /// Magic for validation
    pub magic: u64,
    /// Framebuffer physical address
    pub fb_addr: u64,
    pub fb_width: u32,
    pub fb_height: u32,
    pub fb_pitch: u32,
    pub fb_bpp: u8,
    pub _padding: [u8; 3],
    /// Entry point of the Chromium binary (if loaded as module)
    pub entry_point: u64,
    /// Size of the Chromium binary
    pub binary_size: u64,
}

pub const HANDOFF_MAGIC: u64 = 0x505552454f530001; // "PUREOS" + version

/// Prepare the hand-off structure
pub fn prepare_handoff(
    fb: Option<&Framebuffer>,
    module: Option<ModuleInfo>,
) -> ChromiumHandoff {
    let mut handoff = ChromiumHandoff {
        magic: HANDOFF_MAGIC,
        fb_addr: 0,
        fb_width: 0,
        fb_height: 0,
        fb_pitch: 0,
        fb_bpp: 0,
        _padding: [0; 3],
        entry_point: 0,
        binary_size: 0,
    };

    if let Some(fb) = fb {
        handoff.fb_addr = fb.addr as u64;
        handoff.fb_width = fb.width;
        handoff.fb_height = fb.height;
        handoff.fb_pitch = fb.pitch;
        handoff.fb_bpp = fb.bpp;
    }

    if let Some(m) = module {
        handoff.entry_point = m.start;
        handoff.binary_size = m.size();
    }

    handoff
}

/// Launch Chromium (current implementation is a controlled stub)
///
/// In a full implementation this would:
/// 1. Identity-map the Chromium binary pages
/// 2. Set up a minimal execution environment
/// 3. Jump to the Chromium entry point with the hand-off information
pub unsafe fn launch(handoff: &ChromiumHandoff) -> ! {
    // Visual feedback if we have a framebuffer
    if handoff.fb_addr != 0 {
        if let Some(fb) = crate::framebuffer::get() {
            fb.draw_string(20, 60, b"CHROMIUM", 0x00ffaa00);
        }
    }

    // Prototype behaviour: we have no real Chromium binary yet.
    // We simply enter a low-power halt loop.
    // When a real binary is present, the code below would be replaced by a jump.

    if handoff.entry_point != 0 && handoff.binary_size > 0 {
        // Future: jump to entry_point
        // For now we still fall through to the halt loop.
    }

    loop {
        core::arch::asm!("hlt", options(nomem, nostack));
    }
}
