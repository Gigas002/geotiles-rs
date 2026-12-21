# geotiles-core

geotiles's library: cut web-map tiles (XYZ or TMS, EPSG:4326 or EPSG:3857) from
georeferenced 8-bit rasters. It takes standard input and nothing else: an 8-bit, north-up,
pixel-interleaved raster with 1 to 4 bands, already in the tile grid's CRS; anything else
is rejected with what to change. The binary (`geotiles`) resolves the settings and passes
them in; any program can drive `generate` over its own ports.

May depend on: no workspace crate; restricted libraries: `image`, `jxl-encoder`, `tiff`,
`wgpu`; its tests may add `tracing-subscriber` ([crates/README.md](../README.md)).

| Module | What |
| ------ | ---- |
| `geo` | Bounding boxes, the raster-to-model affine transform, the two CRSs |
| `coords` | Tile addressing and the two built-in grids: `geographic` (EPSG:4326), `mercator` (EPSG:3857) |
| `raster` | `RasterSource`, what the tiler reads; `MemoryRaster`, and `geotiff` (feature `geotiff`) |
| `plan` | Which tiles a zoom needs, their sub-pixel source windows, and row batches with a kernel's margin |
| `resample` | A tile's source window to `tile_size × tile_size` pixels: `cpu` (Lanczos3), `gpu` (feature `gpu`, `wgpu`) |
| `pixels` | Band layouts of rendered tiles (L, LA, RGB, RGBA) |
| `encode` | Tile formats and their `options`: PNG, JPEG, WebP, AVIF, JPEG XL, each behind its feature |
| `sink` | `TileSink`, where tiles go; `DirSink`, a tile directory |
| `tiler` | The driver, `generate`: source, plan, resample, encode, sink |
| `error` | `Error`: what went wrong, and what to change in the input |

The benchmarks (`benches/encode.rs`, `benches/pipeline.rs`) run with `cargo bench -p
geotiles-core`; their results and the comparison with GTiff2Tiles are in
[docs/benchmarks.md](../../docs/benchmarks.md).
