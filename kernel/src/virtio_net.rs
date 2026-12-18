//! Driver virtio-net minimal et sûr

use common::BrokerError;
use core::ptr;

const VIRTIO_MAGIC: u32 = 0x74726976; // "virt"
const DEVICE_NET: u32 = 1;

#[repr(C)]
struct VirtioMmio {
    magic: u32,
    version: u32,
    device_id: u32,
    vendor_id: u32,
    // ... registres simplifiés pour le prototype
}

pub struct VirtioNet {
    base: *mut VirtioMmio,
}

impl VirtioNet {
    /// # Safety
    /// `base` doit pointer sur une région MMIO valide
    pub unsafe fn init(base: u64) -> Result<Self, BrokerError> {
        let regs = base as *mut VirtioMmio;

        if (*regs).magic != VIRTIO_MAGIC || (*regs).device_id != DEVICE_NET {
            return Err(BrokerError::AttestationFailed);
        }

        // Négociation de features minimale
        // (dans un vrai driver on lit device_features et on écrit driver_features)

        Ok(Self { base: regs })
    }

    pub fn transmit(&mut self, _buf: &[u8]) -> Result<(), BrokerError> {
        // Filtrage déjà effectué par le broker avant l’appel
        // Implémentation du ring virtio omise pour la clarté du prototype
        Ok(())
    }
}
