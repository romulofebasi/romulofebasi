//! Text as glyph outlines.
//!
//! GitHub renders README SVGs inside `<img>`, where web fonts cannot be
//! fetched. Instead of embedding font files, every glyph a page uses is
//! shaped with rustybuzz, outlined once into `<defs>` and drawn with `<use>`.
//! The output is deterministic, needs no font licence gymnastics at view
//! time, and lets each glyph be animated on its own.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder, Tag};
use rustybuzz::{Face, UnicodeBuffer};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Font {
    Serif,
    SerifItalic,
    Sans,
    SansMedium,
    SansBold,
    Mono,
    MonoBold,
}

impl Font {
    const ALL: [Font; 7] = [
        Font::Serif,
        Font::SerifItalic,
        Font::Sans,
        Font::SansMedium,
        Font::SansBold,
        Font::Mono,
        Font::MonoBold,
    ];

    fn file(self) -> &'static [u8] {
        match self {
            Font::Serif => include_bytes!("../fonts/InstrumentSerif-Regular.ttf"),
            Font::SerifItalic => include_bytes!("../fonts/InstrumentSerif-Italic.ttf"),
            Font::Sans | Font::SansMedium | Font::SansBold => {
                include_bytes!("../fonts/DMSans-Variable.ttf")
            }
            Font::Mono | Font::MonoBold => include_bytes!("../fonts/JetBrainsMono-Variable.ttf"),
        }
    }

    fn weight(self) -> Option<f32> {
        match self {
            Font::Sans => Some(400.0),
            Font::SansMedium => Some(500.0),
            Font::SansBold => Some(650.0),
            Font::Mono => Some(400.0),
            Font::MonoBold => Some(650.0),
            _ => None,
        }
    }

    fn short(self) -> &'static str {
        match self {
            Font::Serif => "s",
            Font::SerifItalic => "i",
            Font::Sans => "d",
            Font::SansMedium => "m",
            Font::SansBold => "b",
            Font::Mono => "j",
            Font::MonoBold => "k",
        }
    }
}

pub struct Fonts {
    faces: Vec<(Font, Face<'static>)>,
}

impl Fonts {
    pub fn load() -> Self {
        let faces = Font::ALL
            .iter()
            .map(|&f| {
                let mut face = Face::from_slice(f.file(), 0).expect("font parses");
                if let Some(w) = f.weight() {
                    face.set_variation(Tag::from_bytes(b"wght"), w);
                    // DM Sans has an optical size axis; pin it so sizes stay consistent.
                    face.set_variation(Tag::from_bytes(b"opsz"), 14.0);
                }
                (f, face)
            })
            .collect();
        Fonts { faces }
    }

    fn face(&self, font: Font) -> &Face<'static> {
        &self.faces.iter().find(|(f, _)| *f == font).expect("font loaded").1
    }
}

/// One shaped run, positioned in font units.
pub struct Run {
    pub glyphs: Vec<(u16, f32)>,
    pub advance: f32,
    pub upem: f32,
}

impl Run {
    /// Width in pixels at `size`, with `tracking` pixels added after each glyph but the last.
    pub fn width(&self, size: f32, tracking: f32) -> f32 {
        let n = self.glyphs.len().saturating_sub(1) as f32;
        self.advance * size / self.upem + tracking * n
    }
}

#[derive(Clone, Copy)]
pub enum Anchor {
    Start,
    Middle,
    End,
}

/// Per-glyph animation: each glyph gets `class` and a delay of `start + i * step`.
#[derive(Clone)]
pub struct Stagger {
    pub class: &'static str,
    pub start: f32,
    pub step: f32,
}

pub struct Style<'a> {
    pub font: Font,
    pub size: f32,
    pub fill: &'a str,
    pub tracking: f32,
    pub anchor: Anchor,
    pub class: Option<&'a str>,
    pub stagger: Option<Stagger>,
}

impl<'a> Style<'a> {
    pub fn new(font: Font, size: f32, fill: &'a str) -> Self {
        Style { font, size, fill, tracking: 0.0, anchor: Anchor::Start, class: None, stagger: None }
    }
    pub fn tracking(mut self, t: f32) -> Self {
        self.tracking = t;
        self
    }
    pub fn anchor(mut self, a: Anchor) -> Self {
        self.anchor = a;
        self
    }
    pub fn class(mut self, c: &'a str) -> Self {
        self.class = Some(c);
        self
    }
    pub fn stagger(mut self, class: &'static str, start: f32, step: f32) -> Self {
        self.stagger = Some(Stagger { class, start, step });
        self
    }
}

/// Collects glyph outlines used by one SVG document.
pub struct Glyphs<'f> {
    fonts: &'f Fonts,
    defs: BTreeMap<(Font, u16), String>,
}

impl<'f> Glyphs<'f> {
    pub fn new(fonts: &'f Fonts) -> Self {
        Glyphs { fonts, defs: BTreeMap::new() }
    }

    pub fn shape(&self, font: Font, text: &str) -> Run {
        let face = self.fonts.face(font);
        let mut buf = UnicodeBuffer::new();
        buf.push_str(text);
        let out = rustybuzz::shape(face, &[], buf);
        let mut pen = 0.0;
        let mut glyphs = Vec::with_capacity(out.len());
        for (info, pos) in out.glyph_infos().iter().zip(out.glyph_positions()) {
            glyphs.push((info.glyph_id as u16, pen + pos.x_offset as f32));
            pen += pos.x_advance as f32;
        }
        Run { glyphs, advance: pen, upem: face.units_per_em() as f32 }
    }

    pub fn measure(&self, text: &str, style: &Style) -> f32 {
        self.shape(style.font, text).width(style.size, style.tracking)
    }

    /// Draws `text` with its baseline at (x, y). Returns the drawn width in pixels.
    pub fn text(&mut self, out: &mut String, x: f32, y: f32, text: &str, style: &Style) -> f32 {
        let run = self.shape(style.font, text);
        let width = run.width(style.size, style.tracking);
        let x0 = match style.anchor {
            Anchor::Start => x,
            Anchor::Middle => x - width / 2.0,
            Anchor::End => x - width,
        };
        let scale = style.size / run.upem;
        let tracking_units = style.tracking / scale;
        let class = style.class.map(|c| format!(" class=\"{c}\"")).unwrap_or_default();
        let _ = write!(
            out,
            "<g{class} fill=\"{}\" transform=\"translate({} {}) scale({} {})\">",
            style.fill,
            num(x0),
            num(y),
            num6(scale),
            num6(-scale)
        );
        let mut visible = 0usize;
        for (i, (gid, gx)) in run.glyphs.iter().enumerate() {
            let gx = gx + tracking_units * i as f32;
            let Some(id) = self.glyph(style.font, *gid) else { continue };
            match &style.stagger {
                Some(s) => {
                    let delay = s.start + s.step * visible as f32;
                    let _ = write!(
                        out,
                        "<use href=\"#{id}\" x=\"{}\" class=\"{}\" style=\"animation-delay:{delay:.2}s\"/>",
                        num(gx),
                        s.class
                    );
                }
                None => {
                    let _ = write!(out, "<use href=\"#{id}\" x=\"{}\"/>", num(gx));
                }
            }
            visible += 1;
        }
        out.push_str("</g>");
        width
    }

    /// Outlines a glyph once; returns its id, or None for empty glyphs such as spaces.
    fn glyph(&mut self, font: Font, gid: u16) -> Option<String> {
        let id = format!("{}{gid}", font.short());
        if let Some(path) = self.defs.get(&(font, gid)) {
            return (!path.is_empty()).then_some(id);
        }
        let mut b = PathBuilder(String::new());
        let face = self.fonts.face(font);
        let path = match face.outline_glyph(GlyphId(gid), &mut b) {
            Some(_) => b.0,
            None => String::new(),
        };
        let empty = path.is_empty();
        self.defs.insert((font, gid), path);
        (!empty).then_some(id)
    }

    /// The `<defs>` block with every outlined glyph.
    pub fn defs(&self) -> String {
        let mut s = String::from("<defs>");
        for ((font, gid), path) in &self.defs {
            if !path.is_empty() {
                let _ = write!(s, "<path id=\"{}{gid}\" d=\"{path}\"/>", font.short());
            }
        }
        s.push_str("</defs>");
        s
    }
}

struct PathBuilder(String);

impl OutlineBuilder for PathBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "M{} {}", num(x), num(y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "L{} {}", num(x), num(y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let _ = write!(self.0, "Q{} {} {} {}", num(x1), num(y1), num(x), num(y));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let _ = write!(
            self.0,
            "C{} {} {} {} {} {}",
            num(x1),
            num(y1),
            num(x2),
            num(y2),
            num(x),
            num(y)
        );
    }
    fn close(&mut self) {
        self.0.push('Z');
    }
}

/// Compact number formatting: at most one decimal, no trailing zeros.
pub fn num(v: f32) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r == r.trunc() { format!("{}", r as i64) } else { format!("{r:.1}") }
}

fn num6(v: f32) -> String {
    let s = format!("{v:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}
