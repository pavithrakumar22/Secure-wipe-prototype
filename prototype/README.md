# Secure Wipe Prototype (Folder-Level)

This prototype provides three wipe modes implemented as separate Rust binaries in a workspace:

1. CLEAN – Basic deletion using `remove_dir_all`.
2. PURGE – Single-pass random overwrite of file contents then delete.
3. DESTROY – Multi-pass (random, zeros, 0xAA), rename, delete, plus light metadata disturbance.

## Build
```
cargo build --workspace --manifest-path prototype/Cargo.toml
```

## Usage
Run each binary with a target folder path (MAKE SURE IT IS A TEST DIRECTORY!).
```
# Clean
cargo run --manifest-path prototype/Cargo.toml -p clean -- <folder>

# Purge
cargo run --manifest-path prototype/Cargo.toml -p purge -- <folder>

# Destroy
cargo run --manifest-path prototype/Cargo.toml -p destroy -- <folder>
```

Each tool will refuse to proceed if the path does not exist.

## Notes & Next Steps
- Each crate is self-contained with its own `os_detect.rs` so any single folder can be distributed independently.
- This is NOT yet compliant with full NIST SP 800-88 for special media or SSD internals.
- Future: add verification hash logs, signed certificate generation, handling of special areas (HPA/DCO), and offline bootable packaging.
