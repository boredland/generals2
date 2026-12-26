# Patched upstream code

- `bevy_pbr/`: `bevy_pbr` 0.20.0 from crates.io (MIT or Apache-2.0), used in place of it
  (`[patch.crates-io]` in `Cargo.toml`). Changed only in `src/render/mesh.rs`, at the comments that begin
  with "Half Past Zero"; `bevy_pbr.patch` is the difference. Left out: the blue noise texture (its feature is off) and a
  picture. Upstream makes the bind groups of every loaded mesh anew each frame. On WebGL 2 each mesh has its
  own, so that took about 12 ms of every frame, whatever was on screen. Here they are kept until a buffer of
  theirs changes. 0.20.1 still has the same code. With a new Bevy: apply the patch to its `bevy_pbr`, or drop
  all this if `prepare_mesh_bind_groups` no longer starts over each frame.
- `GeneralsGameCode/`: for building the reference in `vendor/` (`scripts/build-generalsgamecode.sh`).
