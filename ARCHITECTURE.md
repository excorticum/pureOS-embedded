# Architecture – pureOS-embedded

## Design Goals

1. **Minimal trusted computing base** – only the Rust kernel + capability broker are trusted.
2. **Type-system enforced isolation** – capabilities are unforgeable types.
3. **Deterministic memory behavior** – bump allocator, no free, no fragmentation.
4. **Measured boot** – every boot produces a verifiable attestation report.
5. **Network least privilege** – every outbound packet is filtered by CIDR before transmission.

## Layered View

### 1. Boot Path
- `asm/boot.s` : CLI, stack setup, BSS zeroing, jump to `kmain`
- Identity mapping of the first 2 MiB with NX on non-code pages
- Bump allocator initialized over a fixed 16 MiB region

### 2. Capability Broker
The only component allowed to grant access to resources.

```rust
pub fn request_socket(&self, dest_ip: u32, dest_port: u16)
    -> Result<SocketHandle, BrokerError>
```

`SocketHandle` has a private constructor. The type system makes it impossible to obtain a handle without going through the broker.

### 3. Attestation
At boot the kernel measures:
- Image hash (SHA-256)
- Initial page table hash
- Manifest hash

These three values are signed with an Ed25519 key and published. The client must verify the report before establishing any session.

### 4. Network Path
Every transmission request goes through the broker → NetFilterTable (CIDR) → virtio-net driver.

### 5. Host VMM
Runs on the host (std). Responsibilities:
- Create KVM microVM
- Inject kernel image + signed manifest
- Relay CDP / serial console
- Enforce cgroup + capability dropping before launching Chromium

## Memory Model

- Single address space
- Identity mapping (VA == PA) for simplicity and auditability
- NX bit set on all non-code pages
- No dynamic page allocation after init

## Future Directions

- Real TPM 2.0 backend behind `AttestationBackend` trait
- Full virtio ring implementation
- ARM64 / RISC-V ports
- Headful mode with a minimal framebuffer compositor
