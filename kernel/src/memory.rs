//! Bump allocator – aucune libération, comportement déterministe

use core::alloc::{GlobalAlloc, Layout};
use core::ptr;
use core::sync::atomic::{AtomicU64, Ordering};

const HEAP_START: u64 = 0x200000;
const HEAP_SIZE: u64 = 0x1000000; // 16 MiB

struct BumpAllocator {
    offset: AtomicU64,
}

unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size() as u64;
        let align = layout.align() as u64;

        let current = self.offset.load(Ordering::Relaxed);
        let aligned = (current + align - 1) & !(align - 1);
        let new_offset = aligned + size;

        if new_offset > HEAP_SIZE {
            return ptr::null_mut();
        }

        match self.offset.compare_exchange_weak(
            current,
            new_offset,
            Ordering::AcqRel,
            Ordering::Relaxed,
        ) {
            Ok(_) => (HEAP_START + aligned) as *mut u8,
            Err(_) => self.alloc(layout), // retry
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = self.alloc(layout);
        if !p.is_null() {
            ptr::write_bytes(p, 0, layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Intentionnellement vide – bump allocator
    }
}

#[global_allocator]
static HEAP: BumpAllocator = BumpAllocator {
    offset: AtomicU64::new(0),
};

pub fn init() {
    // Rien à faire – le bump est prêt
}

#[alloc_error_handler]
fn alloc_error(_layout: Layout) -> ! {
    panic!("out of memory");
}
