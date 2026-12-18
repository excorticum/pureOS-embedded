//! Measured boot + attestation Ed25519

use common::{BrokerError, InstanceManifest};
use core::ptr;

/// Rapport d’attestation
#[repr(C)]
pub struct AttestationReport {
    pub image_hash: [u8; 32],
    pub page_table_hash: [u8; 32],
    pub manifest_hash: [u8; 32],
    pub signature: [u8; 64],
}

/// Clé publique Ed25519 embarquée (exemple – à remplacer en production)
static PUBLIC_KEY: [u8; 32] = [
    0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00,
    0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00,
];

pub fn verify_manifest_hash(manifest: &InstanceManifest) -> bool {
    let computed = sha256_simple(manifest);
    constant_time_eq(&computed, &manifest.manifest_hash)
}

pub fn measure_and_sign(manifest: &InstanceManifest) -> AttestationReport {
    let image_hash = [0u8; 32]; // À remplacer par le vrai hash de l’image
    let page_table_hash = [0u8; 32];
    let manifest_hash = sha256_simple(manifest);

    // Signature (stub – en production utiliser ed25519-dalek ou équivalent no_std)
    let signature = [0u8; 64];

    AttestationReport {
        image_hash,
        page_table_hash,
        manifest_hash,
        signature,
    }
}

pub fn publish_report(report: &AttestationReport) {
    // Écriture sur la console série / virtio-console
    // (implémentation omise pour la clarté)
    let _ = report;
}

fn sha256_simple<T>(data: &T) -> [u8; 32] {
    // Stub – remplacer par une implémentation SHA-256 no_std
    [0u8; 32]
}

fn constant_time_eq(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut acc = 0u8;
    for i in 0..32 {
        acc |= a[i] ^ b[i];
    }
    acc == 0
}
