# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo run
cargo check
cargo check --target wasm32-unknown-unknown
trunk serve --port 8083
```

There are no automated tests yet.

## Bevy 0.18 Notes

This project targets **Bevy 0.18** specifically.

- Use `.single()` / `.single_mut()` and handle the `Result`
- Use `Mesh3d(...)` + `MeshMaterial3d(...)` instead of legacy bundle types
- Spawn 3D entities with component tuples, not `PbrBundle`
- Use `Camera3d` instead of `Camera3dBundle`
- Use `time.delta_secs()`
- For WASM/WebGL2 camera setup, keep `CameraRenderGraph::new(Core3d)` and `Msaa::Off`
- Keep directional light shadows disabled on wasm

