---
name: crate-optimizer
description: Optimize Rust projects for blazing-fast build times, minimal binary size, and maximum runtime performance. Use this skill whenever the user mentions "optimization", "build speed", "binary size", "Cargo.toml tweaking", or wants to make their Rust code "blazing fast" or "elite".
---

# Crate Optimizer

A specialized skill for transforming standard Rust projects into hyper-optimized, production-ready binaries.

## 1. Research Phase (Dependency Profiling)
- Analyze `Cargo.toml` for bloated dependencies.
- Look for features that can be disabled (e.g., `default-features = false`).
- Identify opportunities for `lto`, `codegen-units`, and `opt-level` tweaking.

## 2. Drafting Phase (The Elite Profile)
Apply the "Sovereign Profile" to `Cargo.toml`:
```toml
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true
```
- Suggest replacements for heavy crates (e.g., `rustls` instead of `native-tls`).

## 3. Evaluation Phase (Compilation Benchmarks)
- Run `cargo check` to ensure changes don't break the build.
- Use `cargo build --release` and measure the compilation time and resulting binary size.
- Ensure the TUI responsiveness (60 FPS) is not negatively impacted by aggressive optimizations.

## 4. Refine Phase
- If the binary is still too large, suggest using `upx` or `cargo-bloat` to further analyze the output.
- Revert any optimizations that cause unacceptable build time regressions unless runtime performance is the absolute priority.
