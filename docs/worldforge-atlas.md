# WorldForge Seed Atlas

From `engine/eidolith`, generate an offline SVG of two seeded, coast-to-coast
vertical sections. Coordinates and colors match across both panels.

```sh
cargo run --offline --locked --release --example worldforge_atlas -- seeds.svg 82 -17
cargo test --offline --locked --release --example worldforge_atlas
```

Supported sizes range from `tiny` to `titanic`. Optional width and height set
the sample grid, bounded to 512×384 per panel. The renderer reads one sampled
tile per output pixel and retains at most one WorldForge chunk per panel.
Fine features can fall between samples. Colors encode terrain, selected
biomes, caves, deposits and growth. This is a diagnostic tool, not in-game art
or a census of total resources. It reads no save files and will not overwrite
an existing SVG.

Once the opt-in Continental profile is available, use a shared profile for
seed comparisons, or compare both profiles on the same seed:

```sh
cargo run --offline --locked --release --example worldforge_atlas -- continental.svg 82 -17 tiny 512 256 continental
cargo run --offline --locked --release --example worldforge_atlas -- profiles.svg 82 82 tiny 512 256 classic:continental
```
