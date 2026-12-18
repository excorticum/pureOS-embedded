#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

use core::fmt;

/// Token de capability (payload 32 octets + signature Ed25519 64 octets)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapabilityToken {
    pub payload: [u8; 32],
    pub signature: [u8; 64],
}

/// Manifeste d’instance
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceManifest {
    pub instance_id: [u8; 16],
    pub allowed_destinations: [u8; 256], // CIDR compactés
    pub granted_capabilities: u64,       // bitmap
    pub manifest_hash: [u8; 32],
}

/// Erreurs typées (chemin chaud)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrokerError {
    TokenInvalid,
    CapabilityDenied,
    DestinationBlocked,
    AttestationFailed,
    OutOfMemory,
}

impl fmt::Display for BrokerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TokenInvalid => write!(f, "token invalid"),
            Self::CapabilityDenied => write!(f, "capability denied"),
            Self::DestinationBlocked => write!(f, "destination blocked"),
            Self::AttestationFailed => write!(f, "attestation failed"),
            Self::OutOfMemory => write!(f, "out of memory"),
        }
    }
}

// Bits de capability
pub const CAP_NETWORK: u64 = 1 << 0;
pub const CAP_FRAMEBUF: u64 = 1 << 1;
pub const CAP_STORAGE: u64 = 1 << 2;
pub const CAP_SERIAL: u64 = 1 << 3;
