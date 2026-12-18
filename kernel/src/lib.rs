#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![deny(unsafe_op_in_unsafe_fn)]

mod memory;
mod paging;
mod broker;
mod virtio_net;
mod attest;
mod panic;
mod multiboot2;
mod framebuffer;
mod chromium;

use common::InstanceManifest;
use multiboot2::Multiboot2Info;

/// Point d’entrée principal
#[no_mangle]
pub unsafe extern "C" fn kmain(multiboot_info: *const Multiboot2Info) -> ! {
    // 1. Framebuffer as early as possible
    framebuffer::init_from_multiboot(multiboot_info);

    // 2. Fallback manifest (will later come from a Multiboot2 module or signed section)
    static mut FALLBACK_MANIFEST: InstanceManifest = InstanceManifest {
        instance_id: [0u8; 16],
        allowed_destinations: [0u8; 256],
        granted_capabilities: 0,
        manifest_hash: [0u8; 32],
    };
    let manifest = &FALLBACK_MANIFEST;

    // 3. Core initialization
    memory::init();
    paging::init_identity_map();
    paging::enable();

    // 4. Capability broker
    let broker = broker::Broker::new(manifest);

    // 5. Measured boot / attestation
    let report = attest::measure_and_sign(manifest);
    attest::publish_report(&report);

    // 6. Status on screen
    if let Some(fb) = framebuffer::get() {
        fb.draw_string(20, 40, b"OK", 0x0000ff88);
    }

    // 7. Look for a Chromium module and prepare hand-off
    let module = chromium::find_chromium_module(multiboot_info);
    let handoff = chromium::prepare_handoff(framebuffer::get(), module);

    // 8. Launch (currently a stub that shows "CHROMIUM" and halts)
    chromium::launch(&handoff);
}
