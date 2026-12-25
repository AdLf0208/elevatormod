# Working on this Horizon native mod

> **Build/test is hosted only:** use `ports/tools/gh-slice.sh` (`test/github-actions-<mod>`);
> the workflow runs fmt/clippy/test, package x2 + check/fits + e2e and uploads `hmod-package-<runid>`;
> `mirror` deploys the `.hmod`. Do not run local cargo/build/test/e2e; see `../_shared/github-actions-pipeline.md`.

This is a **flat SDK package** (mod API 0.2): `horizon-mod.toml` + `Cargo.toml` + `src/lib.rs`
(`impl mod_api::Hooks`) + `src/runtime.rs` (the pure rules and their tests) + `assets/` + `data/`.
Horizon retired the `.hnmod` container in the mod-API merge (#16941), so there is no
`compatibility.json`, `mixins/<id>/`, `horizon-mixin.toml`, plan/injection schema or
`rust-toolchain.toml` here, and none of them should be recreated. The retired tree is at
`../_shared/evidence/elevatorid/retired-hnmod-0.1.0/`.

Rules that bite:

- **`src/runtime.rs` is byte-identical** to the retired bundle's file and must stay so; the port's
  new logic belongs in `src/support.rs` (glue) or in a new pure module, never in `runtime.rs`.

- **the hosted fmt check runs without touching `.horizon/sdk`.horizon/sdk`.

- **Nothing is published without the maintainer** (ARCHITECTURE.md §8); the port is local-only.
