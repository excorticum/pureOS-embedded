//! Page tables 4 niveaux – identité mapping, NX par défaut

use core::arch::asm;

const PAGE_SIZE: u64 = 4096;
const PRESENT: u64 = 1;
const WRITABLE: u64 = 1 << 1;
const NO_EXECUTE: u64 = 1u64 << 63;

#[repr(C, align(4096))]
struct PageTable {
    entries: [u64; 512],
}

static mut PML4: PageTable = PageTable { entries: [0; 512] };
static mut PDPT: PageTable = PageTable { entries: [0; 512] };
static mut PD: PageTable = PageTable { entries: [0; 512] };

/// Mapping identité des 2 premiers Mo (code + données + heap initial)
pub unsafe fn init_identity_map() {
    // PML4[0] → PDPT
    PML4.entries[0] = (PDPT.entries.as_ptr() as u64) | PRESENT | WRITABLE;
    // PDPT[0] → PD
    PDPT.entries[0] = (PD.entries.as_ptr() as u64) | PRESENT | WRITABLE;

    // 512 entrées de 4 Ko = 2 Mo
    for i in 0..512u64 {
        let pa = i * PAGE_SIZE;
        // Code kernel : exécutable
        // Reste : NX
        let flags = if pa < 0x200000 {
            PRESENT | WRITABLE
        } else {
            PRESENT | WRITABLE | NO_EXECUTE
        };
        PD.entries[i as usize] = pa | flags;
    }
}

pub unsafe fn enable() {
    let pml4_phys = PML4.entries.as_ptr() as u64;

    asm!(
        "mov cr3, {0}",
        in(reg) pml4_phys,
        options(nostack, preserves_flags)
    );

    // Active PAE + PGE
    let mut cr4: u64;
    asm!("mov {0}, cr4", out(reg) cr4, options(nostack, preserves_flags));
    cr4 |= (1 << 5) | (1 << 7); // PAE | PGE
    asm!("mov cr4, {0}", in(reg) cr4, options(nostack, preserves_flags));

    // Active paging
    let mut cr0: u64;
    asm!("mov {0}, cr0", out(reg) cr0, options(nostack, preserves_flags));
    cr0 |= 1 << 31; // PG
    asm!("mov cr0, {0}", in(reg) cr0, options(nostack, preserves_flags));
}
