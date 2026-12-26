# 0002 — Parse Rust boundaries and validate Cargo dependency identity

## Decision

Keep one app and one core crate. Use a core integration test with Syn to parse production Rust in the core and app infrastructure. Validate imports, aliases, re-exports, relative/qualified paths, paths inside macro arguments, and module source paths (including nested `cfg_attr` branches). Treat invalid Rust as a failure. Keep compiler checks as the primary validity gate.

Use `cargo metadata` for the dependency allowlist, including actual package names, dependency kinds, aliases, and target conditions. The runtime allowlist is unchanged. Syn 3.0.10 and proc-macro2 1.0.107 are explicitly allowed as test-only dependencies; both were already present in the workspace lockfile. They do not enter the Android/desktop release dependency graph through the core.

## Reason

Text matching can miss aliases or whitespace and can reject harmless comments/strings. Reading only one TOML section can miss renamed, target-specific, or build dependencies. Parsed checks cover these common regression paths without splitting the product into more crates.

## Limits

The checker does not perform Rust type inference or expand arbitrary macros. It checks paths visible in their token trees and rejects hidden `include!` source. Compiler checks and the reviewed dependency allowlist remain necessary. The integration test reads repository sources; domain/runtime code still has no filesystem adapter or wall-clock access.
