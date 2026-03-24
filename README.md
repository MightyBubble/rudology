# Rudology

Rudology is a Rust-native gameplay framework inspired by Ludots, but rebuilt from first principles around Rust-friendly boundaries.

## Design Goals

- Keep simulation, gameplay, rendering, and platform hosts cleanly separated.
- Start with a headless-friendly deterministic core instead of a giant editor-first stack.
- Use a proven ECS instead of inventing one on day one.
- Treat mods as sandboxed products, not host-language DLLs.

## Selected Stack

- ECS: `bevy_ecs`
- First renderer host: `macroquad`
- Mod runtime: `wasmtime` with the Component Model

These choices are intentional:

- `bevy_ecs` gives us a mature standalone ECS without pulling in the whole Bevy engine.
- `macroquad` gets a cross-platform visual host running fast, with a much smaller bootstrap burden than a custom `wgpu` renderer.
- `wasmtime` gives us a credible long-term path for safe sandboxed mods instead of tying the engine to native dynamic libraries.

## Workspace Layout

- `crates/rudology_core`: simulation app, world state, tick loop, base components
- `crates/rudology_gameplay`: starter gameplay systems such as health and damage queues
- `crates/rudology_render`: render snapshot extraction from ECS state
- `crates/rudology_host_macroquad`: first desktop rendering host
- `crates/rudology_modding`: Wasmtime-backed mod runtime shell
- `apps/rudology_sandbox`: minimal playable sandbox that proves the stack composes
- `docs/architecture/`: architecture notes and early decisions
- `wit/`: WIT contracts for sandboxed mods

## Quick Start

```powershell
cargo check
cargo run -p rudology_sandbox
```

## Current Scope

This repository currently establishes the architectural baseline and a compile-ready vertical slice:

- ECS simulation loop
- starter gameplay extension point
- render snapshot extraction
- macroquad host
- Wasmtime-based mod runtime shell

The next milestone is a true fixed-step scheduler, serializable config pipeline, and a first real WASM mod.
