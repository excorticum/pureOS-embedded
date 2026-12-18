# Security Model – pureOS-embedded

## Threat Model

We assume:
- The host hypervisor (KVM) is trusted
- The build pipeline that produces the signed image is trusted
- Chromium itself is untrusted and may be fully compromised

We defend against:
- Memory corruption inside the kernel (Rust ownership + no_std + limited unsafe)
- Unauthorized network access
- Privilege escalation from Chromium to the host
- Supply-chain attacks on the running image (attestation)

## Core Invariants

1. **No capability by default**  
   The granted_capabilities bitmap starts empty unless explicitly set in the signed manifest.

2. **Type-system enforcement**  
   Resource handles (`SocketHandle`, future `FrameBufferHandle`, etc.) have private constructors. It is a compile-time error to construct them outside the broker.

3. **Constant-time verification**  
   Hash comparisons never short-circuit.

4. **W^X and NX**  
   Code pages are the only executable pages. Data and heap are non-executable.

5. **Chromium containment**  
   - Dropped Linux capabilities
   - `PR_SET_NO_NEW_PRIVS`
   - Strict cgroup (memory + CPU)
   - CDP traffic authenticated with a per-session key

## Attestation Flow

1. Kernel measures image + page table + manifest at boot.
2. Signs the report with the embedded Ed25519 private key (provisioned at build time).
3. Publishes the report over the serial / virtio-console.
4. Client verifies the signature against the known public key and checks the hashes.

If any check fails, the client aborts the session.

## Known Limitations (Prototype)

- SHA-256 and Ed25519 are currently stubbed (to be replaced by `sha2` + `ed25519-dalek` no_std).
- Virtio ring is simplified.
- Chromium binary is not yet injected; the launch path is a stub.

These are implementation details, not design flaws. The architecture is ready for production hardening.
