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

use common::InstanceManifest;
use multiboot2::Multiboot2Info;

/// Point d’entrée principal
///
/// `multiboot_info` is either:
/// - a valid pointer to a Multiboot2 information structure (when loaded by GRUB)
/// - null (when loaded by QEMU -kernel or other simple loaders)
#[no_mangle]
pub unsafe extern "C" fn kmain(multiboot_info: *const Multiboot2Info) -> ! {
    // For the current prototype we still use a static / injected manifest.
    // In a later stage the Multiboot2 module tags will carry the real signed manifest.
    let manifest_ptr = core::ptr::null::<InstanceManifest>(); // placeholder

    // Fallback: if we have no real manifest yet, we create a minimal one in BSS
    // so that the rest of the boot path can continue.
    static mut FALLBACK_MANIFEST: InstanceManifest = InstanceManifest {
        instance_id: [0u8; 16],
        allowed_destinations: [0u8; 256],
        granted_capabilities: 0,
        manifest_hash: [0u8; 32],
    };

    let manifest = if manifest_ptr.is_null() {
        &FALLBACK_MANIFEST
    } else {
        &*manifest_ptr
    };

    // Optional: extract framebuffer information for future graphical output
    let _fb = multiboot2::find_framebuffer(multiboot_info);

    // Verify manifest hash (currently a no-op with the fallback)
    if !attest::verify_manifest_hash(manifest) {
        // In production we would halt. For the prototype we continue.
    }

    // Core initialization
    memory::init();
    paging::init_identity_map();
    paging::enable();

    // Capability broker
    let broker = broker::Broker::new(manifest);

    // Measured boot / attestation
    let report = attest::measure_and_sign(manifest);
    attest::publish_report(&report);

    // Launch Chromium (stub)
    broker.launch_chromium();
}
