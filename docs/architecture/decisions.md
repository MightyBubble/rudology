# Early Decisions

## ECS: `bevy_ecs`

Chosen because it is production-proven, standalone, and idiomatic for Rust gameplay code. We want mature scheduling and query ergonomics now, not an ECS research project.

## Renderer Host: `macroquad`

Chosen for the first host because it minimizes setup cost while still giving us desktop and web pathways. Rudology keeps rendering backend-neutral by routing through `rudology_render`, so this is a bootstrap choice, not a permanent lock-in.

## Mod Runtime: `wasmtime`

Chosen because sandboxed components are a better long-term fit than native plugin ABI churn. The goal is data-first or component-first mods, not tight binary coupling with the host.

## What We Are Explicitly Deferring

- custom renderer on top of raw `wgpu`
- editor-first workflow
- hot native plugin ABI
- reflection-heavy runtime authoring model
