# The crates

Every crate of geotiles, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first.
`scripts/check_crates.py` (the `crates` gate) checks every manifest against the table and
the diagram below, so neither can drift from the code. The layers and why they exist are in
[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) §1 and §14; how they map onto this
repository, its §0.

The crates sit in `crates/`, each in the folder of its name.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph l0 [Frontends: binaries]
        geotiles[geotiles]
    end
    subgraph l1 [Domain and use cases]
        geotiles_core[geotiles-core]
    end

    geotiles --> geotiles_core
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `geotiles-core` |  | `tracing-subscriber` | `image`, `jxl-encoder`, `tiff`, `wgpu` |
| `geotiles` | `geotiles-core` |  | `clap`, `toml`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: a live test
  driving a compositor or a bus). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  command line, a file format or a backend. Each may appear only in the crates that list
  it; every other library (`serde`, `thiserror`, `tracing` ...) is free to use by the rules
  of ARCHITECTURE.md §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `crossterm`, `dirs`, `image`, `jxl-encoder`, `ratatui`, `serde_json`, `tiff`, `toml`, `tracing-subscriber`, `wgpu`
  <!-- restricted:end -->
  geotiles adds the libraries of its formats (`tiff` in, `image` and `jxl-encoder` out)
  and its GPU API (`wgpu`).
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Crate | Layer | Owns | Never |
| ----- | ----- | ---- | ----- |
| `geotiles-core` | Domain and use cases | The tile grids (EPSG:4326, EPSG:3857), georeferencing, the plan (which tiles, from which sub-pixel source windows, in row batches), resampling (CPU; GPU with `gpu`), band layouts, encoding (PNG, JPEG, WebP, AVIF, JPEG XL, each a feature), and the driver (`generate`) over its ports: `RasterSource` (GeoTIFF with `geotiff`), `TileGrid`, `Resampler`, `TileSink` (a tile directory) | the command line, config files, logging setup |
| `geotiles` | Frontend | The binary: cli, config, settings, logger, the run (GeoTIFF in, a tile directory out), the TileMapResource XML | tiling, resampling or encoding logic |

**Headless first**: everything the project does runs without a UI (the core and the use
cases), so the command line, tests and any tool share it, and every frontend shows the same
behaviour.
