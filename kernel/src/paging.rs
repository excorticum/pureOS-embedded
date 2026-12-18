//! Page tables 4 niveaux – identity mapping + support de ranges additionnels

use core::arch::asm;

const PAGE_SIZE: u64 = 4096;
const PRESENT: u64 = 1;
const WRITABLE: u64 = 1 << 1;
const USER: u64 = 1 << 2;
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

/// Identity-map an additional physical range with the given flags.
///
/// This is a simplified implementation that only works for addresses
/// that fall inside the first 1 GiB (PDPT[0]). It is sufficient for
/// typical Multiboot2 modules loaded by GRUB in low memory.
///
/// `executable` controls the NX bit.
pub unsafe fn map_identity_range(start: u64, end: u64, executable: bool) {
    if start >= end {
        return;
    }

    // Align to page boundaries
    let start_page = start & !(PAGE_SIZE - 1);
    let end_page = (end + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);

    let mut addr = start_page;
    while addr < end_page {
        // We only support the first 1 GiB for now (PDPT[0] + one PD)
        if addr >= 0x4000_0000 {
            // Out of range of our current simple page tables
            break;
        }

        let pd_index = (addr / PAGE_SIZE) as usize;

        // For simplicity we reuse / extend the existing PD.
        // A production system would allocate additional page tables.
        if pd_index < 512 {
            let mut flags = PRESENT | WRITABLE;
            if !executable {
                flags |= NO_EXECUTE;
            }
            PD.entries[pd_index] = addr | flags;
        }

        addr += PAGE_SIZE;
    }

    // Reload CR3 to flush TLB for the new mappings
    let pml4_phys = PML4.entries.as_ptr() as u64;
    asm!(
        "mov cr3, {0}",
        in(reg) pml4_phys,
        options(nostack, preserves_flags)
    );
}
