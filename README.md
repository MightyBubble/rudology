# Rudology

Rudology is a Rust-native gameplay framework inspired by Ludots, but rebuilt from first principles around Rust-friendly boundaries.

## Design Goals

- Keep simulation, gameplay, rendering, and platform hosts cleanly separated.
- Start with a headless-friendly deterministic core instead of a giant editor-first stack.
- Use a proven ECS instead of inventing one on day one.
- Treat mods as sandboxed products, not host-language DLLs.

## Selected Stack

- ECS: `bevy_ecs`
- Renderer and native host: `wgpu` + `winit`
- Mod runtime: `wasmtime` with the Component Model

These choices are intentional:

- `bevy_ecs` gives us a mature standalone ECS without pulling in the whole Bevy engine.
- `wgpu` keeps the renderer aligned with a web-capable long-term architecture instead of a prototype-only host.
- `winit` gives Rudology a proper application shell that can later branch into native and browser-specific frontends.
- `wasmtime` gives us a credible long-term path for safe sandboxed mods instead of tying the engine to native dynamic libraries.

## Workspace Layout

- `crates/rudology_core`: simulation app, world state, tick loop, base components
- `crates/rudology_gameplay`: minimal GAS and large-scale RTS combat systems
- `crates/rudology_render`: render snapshot extraction from ECS state
- `crates/rudology_host_wgpu`: `wgpu`/`winit` native host and renderer
- `crates/rudology_modding`: Wasmtime-backed mod runtime shell
- `apps/rudology_sandbox`: a 10k-unit minimal GAS RTS battle sandbox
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
- fixed-step-ready gameplay domain boundary
- minimal GAS with auto-attacks and queued effects
- large-scale RTS snapshot extraction
- `wgpu` native rendering host
- Wasmtime-based mod runtime shell

The next milestone is browser host support, config-driven scenario loading, and a first real WASM combat mod.
