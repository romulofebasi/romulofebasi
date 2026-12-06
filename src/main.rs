//! Builds the profile README and its SVG panels.
//!
//!     cargo run --release              # render from data/*.json
//!     cargo run --release -- --refresh # refetch stats from GitHub first (GH_TOKEN)

mod model;
mod panels;
mod refresh;
mod seal;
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
    let profile: Profile = serde_json::from_str(&read(root, "data/profile.json")).expect("data/profile.json is invalid");
    let stats_path = root.join("data/stats.json");
    let mut stats: Stats = match fs::read_to_string(&stats_path) {
        Ok(s) => serde_json::from_str(&s).expect("data/stats.json is invalid"),
        Err(_) => Stats::default(),
    };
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
            ("cast".to_string(), panels::cast(&fonts, &profile, &stats, t)),
            ("elements".to_string(), panels::elements(&fonts, root, &profile, t)),
            ("divider".to_string(), panels::divider(&fonts, t)),
            ("structure".to_string(), panels::structure(&fonts, &profile, t)),
        ];
        for r in &profile.release_repos {
            files.push((format!("specimen-{}", r.repo), panels::specimen(&fonts, root, r, &stats, t)));
        }
        if let Some(s) = panels::surface(&fonts, &stats, t) {
            files.push(("surface".to_string(), s));
        }
        for (name, svg) in files {
            let file = format!("{name}-{}.svg", t.name);
            println!("assets/{file:<34} {:>4} KiB", svg.len() / 1024);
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

fn picture(name: &str, alt: &str, width: &str) -> String {
    format!(
        "<picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"./assets/{name}-dark.svg\"><img alt=\"{}\" src=\"./assets/{name}-light.svg\" width=\"{width}\"></picture>",
        esc(alt)
    )
}

fn write_readme(root: &Path, p: &Profile, s: &Stats) {
    let cast = format!("{}. {} {} {} {}", p.name, p.headline[0], p.headline[1], p.lede, p.bio);
    let elements = format!(
        "Elements, what I am building. {} Also built: {}.",
        p.flagships
            .iter()
            .map(|e| format!("{}: {} ({}).", e.name, e.pitch, e.status))
            .collect::<Vec<_>>()
            .join(" "),
        p.trace.iter().map(|e| format!("{}, {}", e.name, e.pitch)).collect::<Vec<_>>().join("; ")
    );
    let structure = format!(
        "Platforms I ship to: {}.",
        p.platforms.iter().map(|x| x.name.as_str()).collect::<Vec<_>>().join(", ")
    );
    let specimens = p
        .release_repos
        .iter()
        .map(|r| {
            let rel = s.releases.iter().find(|x| x.repo == r.repo);
            let alt = format!(
                "{}, public: {}.{} Install with {}",
                r.name,
                r.pitch,
                rel.map(|x| format!(" Latest release {} on {}.", x.tag, x.date)).unwrap_or_default(),
                r.install
            );
            format!("<a href=\"{}\">{}</a>", r.url, picture(&format!("specimen-{}", r.repo), &alt, "49%"))
        })
        .collect::<Vec<_>>()
        .join("\n");
    let surface = panels::surface_sentence(s)
        .map(|(_, sentence)| picture("surface", &format!("{sentence} The graph below is only the surface."), "100%"))
        .unwrap_or_default();
    let out = read(root, "data/README.md.tpl")
        .replace("{{CAST_ALT}}", &esc(&cast))
        .replace("{{ELEMENTS_ALT}}", &esc(&elements))
        .replace("{{STRUCTURE_ALT}}", &esc(&structure))
        .replace("{{SPECIMENS}}", &specimens)
        .replace("{{SURFACE}}", &surface);
    fs::write(root.join("README.md"), out).unwrap();
}
