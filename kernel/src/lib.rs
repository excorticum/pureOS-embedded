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

use common::{InstanceManifest, BrokerError};

/// Point d’entrée principal après le bootstrap assembly
#[no_mangle]
pub unsafe extern "C" fn kmain(manifest_ptr: *const InstanceManifest) -> ! {
    // Lecture du manifeste (injecté par le VMM)
    let manifest = core::ptr::read(manifest_ptr);

    // Vérification du hash du manifeste (temps constant)
    if !attest::verify_manifest_hash(&manifest) {
        panic::halt();
    }

    // Initialisation mémoire et paging
    memory::init();
    paging::init_identity_map();
    paging::enable();

    // Initialisation du broker de capabilities
    let broker = broker::Broker::new(&manifest);

    // Mesure d’attestation
    let report = attest::measure_and_sign(&manifest);
    attest::publish_report(&report);

    // Lancement de Chromium (ne retourne jamais)
    broker.launch_chromium();
}
