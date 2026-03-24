# Rudology Architecture Overview

Rudology is intentionally split into strict layers:

1. `rudology_core`
   Owns simulation state, scheduling, base components, and the tick loop.

2. `rudology_gameplay`
   Adds domain systems such as health, effects, orders, and triggers without owning the engine shell.

3. `rudology_render`
   Converts ECS state into backend-neutral draw commands.

4. `rudology_host_*`
   Owns the event loop, surface lifecycle, swapchain management, and input collection on a concrete platform.

5. `rudology_modding`
   Hosts sandboxed mods through WIT-defined interfaces and Wasmtime.

## Why This Split

The main lesson borrowed from Ludots is not a specific implementation. It is the boundary discipline:

- core owns simulation truth
- hosts adapt platforms
- mods extend behavior without taking over the runtime contract

The main lesson we are deliberately not copying is host-language assembly loading. Rudology will not use a native Rust dynamic library mod story as its default extension path.

## Initial Runtime Flow

1. Build a `SimulationApp`
2. Register optional gameplay systems
3. Spawn entities into the ECS world
4. Tick simulation
5. Extract a `SceneSnapshot`
6. Let a host-specific renderer upload the snapshot to the GPU and present it

## Planned Evolution

- replace variable delta stepping with fixed-timestep pacing
- introduce config-driven entity spawning
- add an order queue and effect pipeline
- expose host services to mods through WIT
- support headless replay tests alongside visual hosts
