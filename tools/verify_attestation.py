#!/usr/bin/env python3
"""
verify_attestation.py – Verify a pureOS-embedded attestation report.

Usage:
    python tools/verify_attestation.py report.bin [public_key.pem]

This is a prototype verifier. In production it will use real Ed25519
verification against the published public key.
"""

import sys
import struct
import hashlib
from pathlib import Path

REPORT_SIZE = 32 + 32 + 32 + 64  # image + page_table + manifest + signature

def load_report(path: Path) -> bytes:
    data = path.read_bytes()
    if len(data) < REPORT_SIZE:
        raise ValueError(f"Report too short: {len(data)} bytes (expected >= {REPORT_SIZE})")
    return data[:REPORT_SIZE]

def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(1)

    report_path = Path(sys.argv[1])
    if not report_path.exists():
        print(f"Error: {report_path} not found")
        sys.exit(1)

    report = load_report(report_path)

    image_hash     = report[0:32]
    page_table_hash = report[32:64]
    manifest_hash  = report[64:96]
    signature      = report[96:160]

    print("=== pureOS-embedded Attestation Report ===")
    print(f"Image hash      : {image_hash.hex()}")
    print(f"Page table hash : {page_table_hash.hex()}")
    print(f"Manifest hash   : {manifest_hash.hex()}")
    print(f"Signature       : {signature.hex()[:32]}...")
    print()

    # Placeholder verification
    print("[!] Cryptographic verification is currently stubbed.")
    print("[!] Replace with real Ed25519 verification against the release public key.")
    print()
    print("Report structure is valid.")

if __name__ == "__main__":
    main()
