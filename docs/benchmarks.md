# Performance benchmarks: `geotiles` (refactor vs previous) and `GTiff2Tiles.Console`

Date: 2026-11-28

"old" is `geotiles` before the refactor (GDAL-free reader already in place, pipeline in the
CLI); "new" is the refactored version (pipeline in `geotiles-core` behind
`RasterSource`/`TileGrid`/`Resampler`/`TileSink`, fractional-crop Lanczos3 on CPU,
box-filter supersampling on GPU, interleaved row batches).

## Versions

| Component | Version |
| --- | --- |
| `geotiles-rs` old | commit `890315a` (master) |
| `geotiles-rs` new | commit `8276543` (`chore/refactor-no-gdal`) |
| `GTiff2Tiles` | 2.0.0-rc.3 (numbers from 2026-08-25, not re-run) |
| `wgpu` (GPU backend) | 30.0.2 |
| `fast_image_resize` (new CPU backend) | 6.1.0 |
| `tiff` (Rust crate) | 0.11.3 |
| `png` / `jxl-encoder` | 0.18.1 / 0.3.4 |
| `rustc` / `cargo` | 1.100.0 |

## System

| | |
| --- | --- |
| OS | CachyOS Linux, kernel 7.3.6-3-cachyos-bcachefs (x86_64) |
| CPU | AMD Ryzen 5 5600H (6 cores / 12 threads, up to 4.28 GHz) |
| RAM | 14 GiB |
| GPU | NVIDIA GeForce RTX 3060 Laptop (Ampere, 6 GiB VRAM), driver 620.73.04, Vulkan 1.4.363 |
| Secondary GPU (unused) | AMD Radeon Vega (Cezanne iGPU) — `geotiles` selects the discrete NVIDIA card via `PowerPreference::HighPerformance` |

## Methodology

- Both `geotiles` binaries built in **release** mode with `--all-features` immediately before the run; old and new runs are interleaved cell by cell, so both see the same machine state.
- Flags for every run: `--zoom <range> --extension <png|jxl> --tms true --crs geographic --bands 4 --tilesize 256 --chunk-size 4096 --backend <cpu|gpu>`.
- Each cell is **3 runs**; the tables give the mean and the standard deviation of wall time.
- **Wall**, **user**/**sys** CPU time and **peak RSS** come from `wait4(2)` (`ru_maxrss`) for the child process. **GPU utilization** and **VRAM** come from `nvidia-smi --query-gpu=utilization.gpu,memory.used` polled every 200 ms, only for GPU runs. VRAM is the whole card's usage, so it includes the desktop's share.
- The output directory is deleted before every run. Tile count and output size are the same in all 3 runs of a cell (deterministic output).
- **`GTiff2Tiles.Console` was not re-run.** Its column is copied from the 2026-08-25 measurement (kernel 7.2.0, driver 610.57.04, `/proc` polling for RSS). It is a rough reference only: in that run `geotiles` at commit `b3fff1d` took 45.87 s / 107.38 s for the CPU PNG cells, versus 40.49 s / 93.60 s for "old" today, so the machine and toolchain alone account for roughly 10–13 %. `GTiff2Tiles` has no JPEG XL output, so the JXL tables don't have its column.

### Datasets

| | Small | Big |
| --- | --- | --- |
| File | `Input4326.tif` | `HYP_HR_SR_W_crop.tif` (Natural Earth hypsometric + shaded relief + water, cropped) |
| Size | 4473 × 3511 px, 3-band RGB, 47 MB | 21580 × 10780 px, 3-band RGB, 698 MB |
| Zoom range | 0–18 | 1–7 |
| Tile count | 20,890 | 43,688 |

The zoom ranges give tile counts of the same order for both files. Both ranges stay at or a bit above each raster's native resolution; deeper zooms on the big file would only add upsampled tiles.

---

## PNG — small dataset (zoom 0–18, 20,890 tiles)

| Metric | old CPU | **new CPU** | old GPU | new GPU | `GTiff2Tiles` (Aug) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Wall time (mean) | 40.49 s | 40.23 s | 40.29 s | 41.27 s | 45.41 s |
| Wall time (stdev) | 0.18 s | 0.29 s | 0.43 s | 0.39 s | 0.22 s |
| Tiles/sec | 515.9 | 519.3 | 518.5 | 506.1 | 460.0 |
| Avg cores utilized | 9.52 / 12 | 9.87 / 12 | 8.95 / 12 | 9.20 / 12 | 7.08 / 12 |
| Peak RSS | 140.5 MB | 71.8 MB | 583.0 MB | 552.1 MB | 588.7 MB |
| GPU utilization (avg / max) | — | — | 17.1% / 37% | 18.8% / 42% | — |
| GPU VRAM (peak) | — | — | 217 MB | 217 MB | — |
| Total output size | 1035.8 MB | 1051.6 MB | 944.7 MB | 976.5 MB | 1859.0 MB |
| Avg tile size | 49.58 KB | 50.34 KB | 45.22 KB | 46.74 KB | 91.1 KB |

New vs old: CPU wall -1%, CPU peak RSS -49%; GPU wall +2%, GPU peak RSS -5%.

## JPEG XL — small dataset (zoom 0–18, 20,890 tiles)

| Metric | old CPU | **new CPU** | old GPU | new GPU |
| --- | ---: | ---: | ---: | ---: |
| Wall time (mean) | 79.69 s | 82.92 s | 86.27 s | 86.36 s |
| Wall time (stdev) | 0.25 s | 0.96 s | 0.12 s | 0.75 s |
| Tiles/sec | 262.1 | 251.9 | 242.1 | 241.9 |
| Avg cores utilized | 10.64 / 12 | 10.82 / 12 | 10.36 / 12 | 10.47 / 12 |
| Peak RSS | 168.9 MB | 143.2 MB | 622.5 MB | 601.7 MB |
| GPU utilization (avg / max) | — | — | 12.5% / 18% | 12.7% / 40% |
| GPU VRAM (peak) | — | — | 217 MB | 217 MB |
| Total output size | 79.6 MB | 82.1 MB | 82.7 MB | 84.3 MB |
| Avg tile size | 3.81 KB | 3.93 KB | 3.96 KB | 4.04 KB |

New vs old: CPU wall +4%, CPU peak RSS -15%; GPU wall +0%, GPU peak RSS -3%.

## PNG — big dataset (zoom 1–7, 43,688 tiles, 698 MB input)

| Metric | old CPU | **new CPU** | old GPU | new GPU | `GTiff2Tiles` (Aug) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Wall time (mean) | 93.60 s | 85.97 s | 99.77 s | 94.74 s | 123.63 s |
| Wall time (stdev) | 0.90 s | 0.09 s | 1.45 s | 0.12 s | 0.54 s |
| Tiles/sec | 466.8 | 508.2 | 437.9 | 461.1 | 353.4 |
| Avg cores utilized | 11.06 / 12 | 11.64 / 12 | 10.49 / 12 | 11.14 / 12 | 8.51 / 12 |
| Peak RSS | 773.5 MB | 388.4 MB | 1286.3 MB | 1214.7 MB | 1347.4 MB |
| GPU utilization (avg / max) | — | — | 18.6% / 38% | 19.7% / 62% | — |
| GPU VRAM (peak) | — | — | 1239 MB | 1175 MB | — |
| Total output size | 2364.2 MB | 2363.5 MB | 2316.9 MB | 2297.5 MB | 2994.5 MB |
| Avg tile size | 54.12 KB | 54.10 KB | 53.03 KB | 52.59 KB | 70.2 KB |

New vs old: CPU wall -8%, CPU peak RSS -50%; GPU wall -5%, GPU peak RSS -6%.

## JPEG XL — big dataset (zoom 1–7, 43,688 tiles)

| Metric | old CPU | **new CPU** | old GPU | new GPU |
| --- | ---: | ---: | ---: | ---: |
| Wall time (mean) | 162.71 s | 157.83 s | 168.56 s | 162.52 s |
| Wall time (stdev) | 0.61 s | 0.28 s | 0.98 s | 0.38 s |
| Tiles/sec | 268.5 | 276.8 | 259.2 | 268.8 |
| Avg cores utilized | 11.36 / 12 | 11.65 / 12 | 11.03 / 12 | 11.36 / 12 |
| Peak RSS | 796.1 MB | 425.2 MB | 1310.5 MB | 1239.5 MB |
| GPU utilization (avg / max) | — | — | 13.6% / 33% | 14.2% / 78% |
| GPU VRAM (peak) | — | — | 917 MB | 1173 MB |
| Total output size | 167.1 MB | 166.5 MB | 147.0 MB | 144.7 MB |
| Avg tile size | 3.82 KB | 3.81 KB | 3.36 KB | 3.31 KB |

New vs old: CPU wall -3%, CPU peak RSS -47%; GPU wall -4%, GPU peak RSS -5%.

---

## Summary

- **Memory:** the new CPU path uses about half the peak RSS of the old one: 71.8 vs 140.5 MB on the small file and 388–425 vs 774–796 MB on the big one. The old pipeline held each batch twice, once band-planar and once re-interleaved per tile. The new one reads interleaved rows once, and the resampler works on a zero-copy view of each tile's footprint. GPU runs save less (3–6 %): most of their RSS is driver and Vulkan state.
- **Speed:** on the big raster, new is faster on both backends (CPU −8 % PNG / −3 % JXL, GPU −5 % / −4 %). On the small raster it's a tie, within ±2 %, except CPU JXL, which is 4 % slower (82.9 vs 79.7 s). An earlier run of the same cell, made with the binary from before the low-zoom tile fix below, measured 80.2 ± 2.0 s. So part of that gap is noise, and the rest is the fractional-crop Lanczos doing slightly more work per tile than the old whole-pixel crop.
- **Quality:** output sizes move by under 2 % because the pixels differ slightly. The new CPU path crops with sub-pixel precision instead of rounding the source window out to whole pixels. Against GDAL's Lanczos (`gdalwarp -r lanczos`) on reference crops, the mean absolute difference at z17 dropped from 0.21–0.44 (old) to 0.12–0.23 (new), and z11/z13 stayed equal or improved. The GPU shader now supersamples with a box filter instead of sampling bilinearly once, so low-zoom GPU tiles no longer alias.
- **Tile set:** old and new write the same 20,890 / 43,688 tiles. During this benchmark, new first produced 2 fewer tiles on the small file (its z0 and z1 tiles, where the whole raster is narrower than one tile pixel). That was fixed in `8276543` before the numbers above were taken.
- **VRAM** is the whole card's usage, including the desktop. The 917 → 1173 MB jump in big JXL mostly reflects what else was on screen; the PNG cells (1239 → 1175 MB) go the other way.

## CPU or GPU

The CPU backend is as fast as or faster than the GPU backend in every cell and needs a fraction of the memory. Encoding (PNG's per-scanline filter search, the JPEG XL encoder) dominates the run time and is CPU work on either backend. Resampling is a small share, so moving it to the GPU can't win much: GPU utilization averages 13–20 %. The GPU backend still falls back to the CPU for any tile whose source window exceeds the device's maximum texture size (8192 px here).

**Recommendation:** keep the CPU backend as the default. The GPU backend is behind the optional `gpu` feature for machines where the CPU is the bottleneck and the GPU is otherwise idle.
