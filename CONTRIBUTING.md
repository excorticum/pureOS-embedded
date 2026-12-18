# Contributing to pureOS-embedded

Thank you for your interest in improving this project.

## Principles

- Security first – every change must be evaluated against the threat model in SECURITY.md
- Minimal trusted computing base
- Prefer compile-time guarantees over runtime checks when possible
- Keep the critical path (`kernel/`) `no_std` and allocation-free after init

## Development Workflow

1. Fork the repository
2. Create a feature branch from `main`
3. Make focused, well-documented changes
4. Ensure the code still builds with `cargo build --release -p kernel`
5. Open a pull request with a clear description of the security/performance impact

## Code Style

- Follow standard Rust idioms
- Document every `unsafe` block with a safety comment
- Prefer explicit error types over panics in the kernel path
- Keep functions small and single-responsibility

## Security

If you discover a security issue, please do **not** open a public issue.
Contact the maintainer privately.
