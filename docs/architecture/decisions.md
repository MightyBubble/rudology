# Early Decisions

## ECS: `bevy_ecs`

Chosen because it is production-proven, standalone, and idiomatic for Rust gameplay code. We want mature scheduling and query ergonomics now, not an ECS research project.

## Renderer and Native Host: `wgpu` + `winit`

Chosen because Rudology wants web-capable rendering as a first-class long-term architecture concern, not a later rewrite. `rudology_render` stays backend-neutral, while `rudology_host_wgpu` owns only the native shell and GPU upload path.

## Mod Runtime: `wasmtime`

Chosen because sandboxed components are a better long-term fit than native plugin ABI churn. The goal is data-first or component-first mods, not tight binary coupling with the host.

## What We Are Explicitly Deferring

- browser host wiring on day one
- editor-first workflow
- hot native plugin ABI
- reflection-heavy runtime authoring model
