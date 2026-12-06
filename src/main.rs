//! Builds the profile README and its SVG panels.
//!
//!     cargo run --release              # render from data/*.json
//!     cargo run --release -- --refresh # refetch stats from GitHub first (GH_TOKEN)

mod model;
mod panels;
mod refresh;
mod svg;
mod text;

use std::fs;
use std::path::Path;

use model::{Profile, Stats};
use svg::{THEMES, esc};
use text::Fonts;

/// Panels above this size fail the build; GitHub serves them on every profile view.
const BUDGET: usize = 160 * 1024;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let profile: Profile = serde_json::from_str(&read(root, "data/profile.json")).expect("data/profile.json");
    let stats_path = root.join("data/stats.json");
    let mut stats: Stats = fs::read_to_string(&stats_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    for r in &mut stats.releases {
        if let Some(rr) = profile.release_repos.iter().find(|x| x.repo == r.repo) {
            r.name = rr.name.clone();
        }
    }
    if std::env::args().any(|a| a == "--refresh") {
        refresh::refresh(&profile, &mut stats);
        fs::write(&stats_path, serde_json::to_string_pretty(&stats).unwrap() + "\n").unwrap();
    }

    let fonts = Fonts::load();
    let assets = root.join("assets");
    fs::create_dir_all(&assets).unwrap();
    let mut over = Vec::new();
    for t in &THEMES {
        let mut files = vec![
            ("cast", panels::cast(&fonts, &profile, t)),
            ("elements", panels::elements(&fonts, &profile, t)),
            ("structure", panels::structure(&fonts, &profile, t)),
            ("yield", panels::yield_(&fonts, &profile, &stats, t)),
            ("spectrum", panels::spectrum(&fonts, &stats, t)),
        ];
        if let Some(s) = panels::surface(&fonts, &stats, t) {
            files.push(("surface", s));
        }
        for (name, svg) in files {
            let file = format!("{name}-{}.svg", t.name);
            println!("assets/{file:<22} {:>4} KiB", svg.len() / 1024);
            if svg.len() > BUDGET {
                over.push(file.clone());
            }
            fs::write(assets.join(&file), svg).unwrap();
        }
    }
    write_readme(root, &profile, &stats);
    if !over.is_empty() {
        eprintln!("over the {} KiB budget: {}", BUDGET / 1024, over.join(", "));
        std::process::exit(1);
    }
}

fn read(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn write_readme(root: &Path, p: &Profile, s: &Stats) {
    let cast = format!("{}. {} {} {}", p.name, p.headline[0], p.headline[1], p.lede);
    let elements = format!(
        "Elements, what I am building. {} Also built: {}.",
        p.flagships.iter().map(|e| format!("{}: {} ({}).", e.name, e.pitch, e.status.to_lowercase())).collect::<Vec<_>>().join(" "),
        p.trace.iter().map(|e| format!("{}, {}", e.name, e.pitch.to_lowercase())).collect::<Vec<_>>().join("; ")
    );
    let yield_ = format!(
        "Recent releases: {}. Currently forging: {}.",
        s.releases.iter().map(|r| format!("{} {} on {}", r.name, r.tag, r.date)).collect::<Vec<_>>().join(", "),
        p.forging
    );
    let total: u64 = s.languages.iter().map(|(_, b)| b).sum::<u64>().max(1);
    let spectrum = format!(
        "Languages by bytes in my own repositories pushed to in the last 12 months: {}.",
        s.languages.iter().take(5).map(|(n, b)| format!("{n} {:.0}%", *b as f64 * 100.0 / total as f64)).collect::<Vec<_>>().join(", ")
    );
    let surface = match &s.contributions {
        Some(c) if c.total > 0 => format!(
            "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"./assets/surface-dark.svg\">\n  <img alt=\"{}\" src=\"./assets/surface-light.svg\" width=\"100%\">\n</picture>",
            esc(&format!(
                "{}% of my {} contributions in {} went to private repositories. The graph below is only the surface.",
                (c.private as f64 * 100.0 / c.total as f64).round(),
                panels::thousands(c.total),
                c.year
            ))
        ),
        _ => String::new(),
    };
    let out = read(root, "data/README.md.tpl")
        .replace("{{CAST_ALT}}", &esc(&cast))
        .replace("{{ELEMENTS_ALT}}", &esc(&elements))
        .replace("{{YIELD_ALT}}", &esc(&yield_))
        .replace("{{SPECTRUM_ALT}}", &esc(&spectrum))
        .replace(
            "{{STRUCTURE_ALT}}",
            &esc(&format!(
                "Platforms I ship to: {}. {}",
                p.platforms.iter().map(|x| x.name.as_str()).collect::<Vec<_>>().join(", "),
                p.structure_note
            )),
        )
        .replace("{{SURFACE}}", &surface);
    fs::write(root.join("README.md"), out).unwrap();
}
