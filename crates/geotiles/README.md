# geotiles

The `geotiles` command: GeoTIFF in, a tile directory out. It resolves the settings once
(command line, `config.toml`), then runs [geotiles-core](../geotiles-core/README.md)'s
`generate` and writes the TileMapResource XML. Its features mirror the library's format
and `gpu` features. How to use it is in the [README](../../README.md).

May depend on: `geotiles-core`; restricted libraries: `clap`, `toml`, `tracing-subscriber`
([crates/README.md](../README.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `config` | `config.toml` (see [examples/config.toml](../../examples/config.toml)) |
| `settings` | The settings: the command line over the config, resolved once in `main` |
| `logger` | The `tracing` subscriber, filtered by `RUST_LOG` (`info` without it) |
| `run` | Wires the settings to `geotiles-core`: GeoTIFF in, a tile directory out |
| `tmr` | The TileMapResource XML writer |
