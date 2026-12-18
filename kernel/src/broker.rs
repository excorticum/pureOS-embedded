//! Capability broker – le cœur de la sécurité

use common::{
    BrokerError, CapabilityToken, InstanceManifest,
    CAP_NETWORK, CAP_FRAMEBUF, CAP_STORAGE, CAP_SERIAL,
};
use core::cell::UnsafeCell;

/// Handle opaque – non constructible hors du broker
pub struct SocketHandle {
    dest_ip: u32,
    dest_port: u16,
}

impl SocketHandle {
    fn new(dest_ip: u32, dest_port: u16) -> Self {
        Self { dest_ip, dest_port }
    }
}

struct NetFilterTable {
    allowed: [u32; 64],
    masks: [u32; 64],
    count: u8,
}

pub struct Broker {
    granted: u64,
    net_table: UnsafeCell<NetFilterTable>,
}

impl Broker {
    pub fn new(manifest: &InstanceManifest) -> Self {
        let mut table = NetFilterTable {
            allowed: [0; 64],
            masks: [0; 64],
            count: 0,
        };
        parse_cidrs(&manifest.allowed_destinations, &mut table);

        Self {
            granted: manifest.granted_capabilities,
            net_table: UnsafeCell::new(table),
        }
    }

    /// Seule porte d’entrée pour une socket sortante
    pub fn request_socket(&self, dest_ip: u32, dest_port: u16)
        -> Result<SocketHandle, BrokerError>
    {
        if self.granted & CAP_NETWORK == 0 {
            return Err(BrokerError::CapabilityDenied);
        }

        let table = unsafe { &*self.net_table.get() };
        if !table.contains(dest_ip) {
            return Err(BrokerError::DestinationBlocked);
        }

        Ok(SocketHandle::new(dest_ip, dest_port))
    }

    /// Lancement de Chromium – ne retourne jamais
    pub fn launch_chromium(&self) -> ! {
        // Dans le prototype : on simule le lancement
        // En production : execve du binaire Chromium scellé
        loop {
            core::hint::spin_loop();
        }
    }
}

impl NetFilterTable {
    fn contains(&self, ip: u32) -> bool {
        for i in 0..self.count as usize {
            if (ip & self.masks[i]) == self.allowed[i] {
                return true;
            }
        }
        false
    }
}

fn parse_cidrs(raw: &[u8; 256], table: &mut NetFilterTable) {
    // Parsing simplifié pour le prototype
    // Format : 4 octets IP + 1 octet prefix → répété
    let mut offset = 0;
    while offset + 5 <= 256 && table.count < 64 {
        let ip = u32::from_be_bytes([
            raw[offset],
            raw[offset + 1],
            raw[offset + 2],
            raw[offset + 3],
        ]);
        let prefix = raw[offset + 4] as u32;
        let mask = if prefix == 0 {
            0
        } else {
            !0u32 << (32 - prefix)
        };
        table.allowed[table.count as usize] = ip & mask;
        table.masks[table.count as usize] = mask;
        table.count += 1;
        offset += 5;
    }
}
