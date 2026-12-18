//! Chromium integration & hand-off
//!
//! This module prepares the environment for launching Chromium as the single
//! process of the unikernel. It identity-maps the Multiboot2 module containing
//! the Chromium binary and jumps to its entry point.

use crate::framebuffer::Framebuffer;
use crate::multiboot2::{self, Multiboot2Info};
use crate::paging;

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

            let start = core::ptr::read_unaligned(base.add(8) as *const u32) as u64;
            let end = core::ptr::read_unaligned(base.add(12) as *const u32) as u64;

            let cmdline_ptr = base.add(16);
            let cmdline = if *cmdline_ptr != 0 {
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

/// Hand-off structure passed to Chromium
#[repr(C)]
pub struct ChromiumHandoff {
    pub magic: u64,
    pub fb_addr: u64,
    pub fb_width: u32,
    pub fb_height: u32,
    pub fb_pitch: u32,
    pub fb_bpp: u8,
    pub _padding: [u8; 3],
    pub entry_point: u64,
    pub binary_size: u64,
}

pub const HANDOFF_MAGIC: u64 = 0x505552454f530001; // "PUREOS" + version

/// Well-known physical address where the hand-off structure is placed
/// so that Chromium can locate it reliably.
pub const HANDOFF_ADDR: u64 = 0x10000;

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

/// Place the hand-off structure at the well-known address
pub unsafe fn publish_handoff(handoff: &ChromiumHandoff) {
    let dst = HANDOFF_ADDR as *mut ChromiumHandoff;
    core::ptr::write_volatile(dst, *handoff);
}

/// Identity-map the Chromium module and jump to its entry point.
///
/// # Safety
/// - The module range must be valid physical memory.
/// - The binary must be prepared to run in this environment
///   (or we are in prototype/stub mode).
pub unsafe fn launch(handoff: &ChromiumHandoff) -> ! {
    // Visual feedback
    if let Some(fb) = crate::framebuffer::get() {
        fb.draw_string(20, 60, b"CHROMIUM", 0x00ffaa00);
    }

    // Publish the hand-off structure at a known address
    publish_handoff(handoff);

    if handoff.entry_point != 0 && handoff.binary_size > 0 {
        // Identity-map the module pages as executable
        let start = handoff.entry_point;
        let end = start + handoff.binary_size;
        paging::map_identity_range(start, end, true);

        // Jump to the entry point.
        // We pass the hand-off address in RDI (System V ABI first argument).
        let entry = handoff.entry_point;
        let handoff_addr = HANDOFF_ADDR;

        core::arch::asm!(
            "mov rdi, {handoff}",
            "jmp {entry}",
            handoff = in(reg) handoff_addr,
            entry = in(reg) entry,
            options(noreturn)
        );
    }

    // No valid module – fall back to halt loop (prototype behaviour)
    if let Some(fb) = crate::framebuffer::get() {
        fb.draw_string(20, 80, b"NO MOD", 0x00ff4444);
    }

    loop {
        core::arch::asm!("hlt", options(nomem, nostack));
    }
}
