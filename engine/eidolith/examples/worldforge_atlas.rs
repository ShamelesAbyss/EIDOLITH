//! Produces a diagnostic SVG from the shipping WorldForge v1 API.
//!
//! Each plotted pixel is a single sampled world tile, not generated artwork.
//! The two panels use identical bounds, projection and palette. No saves are opened.
use eidolith::chunk::{Viewport, CHUNK_SIDE};
use eidolith::genesis::{Habitat, Matter, Size};
use eidolith::worldforge::{Deposit, Growth, Profile, Sample, WorldKey, WorldSession, GENERATOR_VERSION};
use std::fmt::Write as _;
use std::io::Write as _;

const MAX_WIDTH: usize = 512;
const MAX_HEIGHT: usize = 384;
const MAX_SVG_BYTES: usize = 2 * MAX_WIDTH * MAX_HEIGHT * 28 + 16_384;

const PALETTE: &[(&str, &str)] = &[
    ("#111729", "Open sky / air"),
    ("#221a36", "Subsurface cave"),
    ("#185e91", "Water"),
    ("#fb643a", "Lava"),
    ("#63834e", "Surface vegetation / soil"),
    ("#569c69", "Fen soil"),
    ("#b99a63", "Sand"),
    ("#9be2f8", "Ice"),
    ("#4bb5a3", "Reef"),
    ("#666981", "Stone"),
    ("#664f66", "Buried strata"),
    ("#4f384b", "Abyssal strata"),
    ("#8d88b7", "Aetherstone"),
    ("#33263e", "Obsidian"),
    ("#1e2030", "Bedrock"),
    ("#ffb244", "Root Amber"),
    ("#e478ff", "Prism Quartz"),
    ("#ef756f", "Basalt Iron"),
    ("#a5e479", "Reed Colony"),
    ("#b8f1da", "Frost Pine"),
    ("#54ffe2", "Glow Shelf"),
    ("#a6a678", "Vitrial Steppe"),
    ("#868d51", "Windgrass"),
    ("#476b58", "Cloudpine"),
];

#[derive(Clone, Copy)]
struct Options {
    seeds: [i64; 2],
    profiles: [Profile; 2],
    size: Size,
    width: usize,
    height: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self { seeds: [82, -17], profiles: [Profile::Classic; 2], size: Size::Tiny, width: 512, height: 256 }
    }
}

fn color(sample: Sample, subsurface: bool) -> u8 {
    if let Some(deposit) = sample.deposit {
        return match deposit {
            Deposit::RootAmber => 15,
            Deposit::PrismQuartz => 16,
            Deposit::BasaltIron => 17,
        };
    }
    if let Some(growth) = sample.growth {
        return match growth {
            Growth::ReedColony => 18,
            Growth::FrostPine => 19,
            Growth::GlowShelf => 20,
        };
    }
    match sample.cell.matter {
        Matter::Air => u8::from(subsurface),
        Matter::Water => 2,
        Matter::Lava => 3,
        Matter::Soil => match sample.cell.habitat {
            Habitat::Lanternfen => 5,
            Habitat::VitrialSteppe => 21,
            Habitat::Windgrass => 22,
            Habitat::Cloudpine => 23,
            _ => 4,
        },
        Matter::Sand => 6,
        Matter::Ice => 7,
        Matter::Reef => 8,
        Matter::Stone => match sample.cell.habitat {
            Habitat::BuriedAges => 10,
            Habitat::AbyssalCrust => 11,
            _ => 9,
        },
        Matter::Aetherstone => 12,
        Matter::Obsidian => 13,
        Matter::Bedrock => 14,
    }
}

fn coordinate(pixel: usize, pixels: usize, extent: i32) -> i32 {
    // Include world edges so bedrock/coasts do not disappear when downsampling.
    (pixel as i32 * (extent - 1)) / (pixels as i32 - 1)
}

fn section(options: Options, slot: u8, seed: i64) -> Result<Vec<u8>, &'static str> {
    if !(2..=MAX_WIDTH).contains(&options.width) || !(2..=MAX_HEIGHT).contains(&options.height) {
        return Err("atlas resolution outside 2..512 by 2..384");
    }

    let (world_width, world_height) = options.size.dimensions();
    let key = WorldKey { id: [slot; 16], seed, size: options.size };
    let mut world = WorldSession::new_with_profile(key, 1, 0, options.profiles[usize::from(slot - 1)]).ok_or("invalid survey world")?;
    let xs: Vec<_> = (0..options.width)
        .map(|px| {
            let x = coordinate(px, options.width, world_width) - world_width / 2;
            (x, world.surface(x).expect("projection lies in world"))
        })
        .collect();
    let y_at = |py| coordinate(py, options.height, world_height);
    let mut pixels = vec![0; options.width * options.height];

    // Fill each projected rectangle from a single resident chunk. This supports
    // all size presets without allocating imagery or terrain at native scale.
    let mut top = 0;
    while top < options.height {
        let chunk_y = y_at(top).div_euclid(CHUNK_SIDE);
        let mut bottom = top + 1;
        while bottom < options.height && y_at(bottom).div_euclid(CHUNK_SIDE) == chunk_y {
            bottom += 1;
        }
        let mut left = 0;
        while left < options.width {
            let chunk_x = xs[left].0.div_euclid(CHUNK_SIDE);
            let mut right = left + 1;
            while right < options.width && xs[right].0.div_euclid(CHUNK_SIDE) == chunk_x {
                right += 1;
            }
            let cx = chunk_x * CHUNK_SIDE;
            let cy = chunk_y * CHUNK_SIDE;
            if world.advance(
                Viewport { left: cx, right: cx, top: cy, bottom: cy },
                1,
            ) != Some(true) {
                return Err("unable to load survey chunk");
            }
            for py in top..bottom {
                let y = y_at(py);
                let row = &mut pixels[py * options.width..][..options.width];
                for (p, &(x, surface)) in row[left..right].iter_mut().zip(&xs[left..right]) {
                    let sample = world.sample(x, y).ok_or("resident survey tile missing")?;
                    *p = color(sample, y >= surface);
                }
            }
            left = right;
        }
        top = bottom;
    }
    Ok(pixels)
}

fn render(options: Options) -> Result<String, &'static str> {
    let a = section(options, 1, options.seeds[0])?;
    let b = section(options, 2, options.seeds[1])?;
    let panel_width = options.width.max(360);
    let plot_width = (panel_width * 2 + 52).max(820);
    let plot_height = options.height + 266;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {plot_width} {plot_height}\" role=\"img\" aria-labelledby=\"title desc\">\n\
        <title id=\"title\">WorldForge generated world sections</title>\n\
        <desc id=\"desc\">Two full-world cross-sections. One nearest sampled tile per pixel. Colors encode matter, selected habitats, growth and deposits.</desc>\n\
        <rect width=\"100%\" height=\"100%\" fill=\"#0a0d19\"/>\n\
        <g font-family=\"monospace\" fill=\"#e8e5f7\">\n\
        <text x=\"18\" y=\"29\" font-size=\"19\" font-weight=\"bold\">WORLDFORGE / SEED ATLAS</text>\n"
    );
    let (world_width, world_height) = options.size.dimensions();
    writeln!(svg, "<text x=\"18\" y=\"49\" font-size=\"12\">Generator base v{GENERATOR_VERSION} • {:?} / {world_width}×{world_height} tiles • {}×{} samples per world</text>", options.size, options.width, options.height).unwrap();

    for (panel, pixels) in [a, b].iter().enumerate() {
        let x = 18 + panel * (panel_width + 16);
        let y = 83;
        writeln!(svg, "<text x=\"{x}\" y=\"73\" font-size=\"13\">Seed {} · {:?}</text>", options.seeds[panel], options.profiles[panel]).unwrap();
        writeln!(svg, "<g transform=\"translate({x} {y})\" shape-rendering=\"crispEdges\">").unwrap();

        // Run-length paths reduce vector size without embedding art or binary data.
        let mut paths: Vec<String> = (0..PALETTE.len()).map(|_| String::new()).collect();
        for (row, line) in pixels.chunks_exact(options.width).enumerate() {
            let mut start = 0;
            while start < line.len() {
                let index = usize::from(line[start]);
                let mut end = start + 1;
                while end < line.len() && usize::from(line[end]) == index {
                    end += 1;
                }
                let len = end - start;
                write!(&mut paths[index], "M{start} {row}h{len}v1h-{len}z").unwrap();
                start = end;
            }
        }
        for ((hex, _), path) in PALETTE.iter().zip(paths) {
            if !path.is_empty() {
                writeln!(svg, "<path fill=\"{hex}\" d=\"{path}\"/>").unwrap();
            }
        }
        svg.push_str("</g>\n");
    }
    let y = options.height + 108;
    writeln!(svg, "<text x=\"18\" y=\"{y}\" font-size=\"12\">LEGEND / shades encode the diagnostic layer, not final game art</text>").unwrap();
    for (index, (hex, name)) in PALETTE.iter().enumerate() {
        let (x, y) = (18 + (index % 4) * 198, y + 18 + (index / 4) * 18);
        writeln!(svg, "<rect x=\"{x}\" y=\"{y}\" width=\"11\" height=\"11\" fill=\"{hex}\"/><text x=\"{}\" y=\"{}\" font-size=\"11\">{name}</text>", x + 16, y + 9).unwrap();
    }
    svg.push_str("</g>\n</svg>\n");
    if svg.len() > MAX_SVG_BYTES {
        return Err("atlas exceeded SVG byte budget");
    }
    Ok(svg)
}

fn parse_size(text: &str) -> Option<Size> {
    match text {
        "tiny" => Some(Size::Tiny),
        "small" => Some(Size::Small),
        "medium" => Some(Size::Medium),
        "large" => Some(Size::Large),
        "vast" => Some(Size::Vast),
        "colossal" => Some(Size::Colossal),
        "titanic" => Some(Size::Titanic),
        _ => None,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let output = args.next().ok_or("usage: worldforge_atlas OUT.svg [SEED_A [SEED_B [SIZE [WIDTH [HEIGHT [PROFILE[:PROFILE]]]]]]]")?;
    let mut options = Options::default();
    for seed in &mut options.seeds {
        if let Some(arg) = args.next() {
            *seed = arg.to_str().ok_or("seed must be UTF-8")?.parse()?;
        }
    }
    if let Some(arg) = args.next() {
        options.size = parse_size(arg.to_str().ok_or("size must be UTF-8")?)
            .ok_or("expected tiny, small, medium, large, vast, colossal or titanic")?;
    }
    if let Some(arg) = args.next() {
        options.width = arg.to_str().ok_or("width must be UTF-8")?.parse()?;
    }
    if let Some(arg) = args.next() {
        options.height = arg.to_str().ok_or("height must be UTF-8")?.parse()?;
    }
    if let Some(arg) = args.next() {
        let parse_profile = |name| match name {
            "classic" => Ok(Profile::Classic),
            "continental" => Ok(Profile::Continental),
            _ => Err("expected classic or continental profile"),
        };
        let text = arg.to_str().ok_or("profile must be UTF-8")?;
        let (a, b) = text.split_once(':').unwrap_or((text, text));
        options.profiles = [parse_profile(a)?, parse_profile(b)?];
    }
    if args.next().is_some() {
        return Err("unexpected extra argument".into());
    }
    let svg = render(options)?;
    std::fs::OpenOptions::new().write(true).create_new(true).open(output)?.write_all(svg.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_seed_sections_differ_and_are_deterministic() {
        let options = Options { width: 128, height: 64, ..Options::default() };
        let a = section(options, 1, 82).unwrap();
        assert_eq!(a, section(options, 2, 82).unwrap());
        assert_ne!(a, section(options, 2, -17).unwrap());
        for color in [1, 15, 16, 17] { assert!(a.contains(&color), "missing plotted color: {color}"); }
        let svg = render(options).unwrap();
        assert!(svg.contains("Seed 82") && svg.contains("Seed -17"));
        assert_eq!(svg, render(options).unwrap());
    }

    #[test]
    fn same_seed_profile_comparison_is_not_a_cosmetic_label() {
        let options = Options {
            seeds: [82, 82],
            profiles: [Profile::Classic, Profile::Continental],
            width: 128,
            height: 64,
            ..Options::default()
        };
        assert_ne!(section(options, 1, 82).unwrap(), section(options, 2, 82).unwrap());
        let svg = render(options).unwrap();
        assert!(svg.contains("Seed 82 · Classic") && svg.contains("Seed 82 · Continental"));
    }

    #[test]
    fn atlas_resolution_is_bounded_and_max_canvas_fits() {
        let options = Options { width: MAX_WIDTH + 1, height: MAX_HEIGHT, ..Options::default() };
        assert!(render(options).is_err());
        let options = Options { width: usize::MAX, ..options };
        assert!(render(options).is_err());
        let options = Options { width: MAX_WIDTH, height: MAX_HEIGHT, ..options };
        let svg = render(options).unwrap();
        assert!(svg.len() <= MAX_SVG_BYTES);
        assert!(svg.ends_with("</svg>\n"));
        assert_eq!(coordinate(MAX_WIDTH - 1, MAX_WIDTH, 131_072), 131_071);
    }
}
