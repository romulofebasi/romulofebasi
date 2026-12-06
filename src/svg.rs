//! A panel document: canvas, blueprint grid, glyph defs and two layers of CSS.
//!
//! Every element's resting style is its final state. Motion lives only inside
//! `prefers-reduced-motion: no-preference` and uses `from` keyframes with
//! `animation-fill-mode: both`, so a viewer without motion, a rasteriser that
//! ignores CSS animation, or a screenshot taken late all get the full image.

use std::fmt::Write as _;

use crate::text::{Fonts, Glyphs, Style};

pub struct Theme {
    pub name: &'static str,
    pub canvas: &'static str,
    pub elevated: &'static str,
    pub ink: &'static str,
    pub faint: &'static str,
    pub rule: &'static str,
    pub grid: f32,
    pub fe: &'static str,
    pub ba: &'static str,
    pub si: &'static str,
    pub alloy: &'static str,
    pub heat: &'static str,
    pub band: &'static str,
    pub deep: &'static str,
}

pub const THEMES: [Theme; 2] = [
    Theme {
        name: "light",
        canvas: "#efebe0",
        elevated: "#fbf8f1",
        ink: "#1a1712",
        faint: "#5f5b54",
        rule: "#1a1712",
        grid: 0.07,
        fe: "#9a5c00",
        ba: "#0a7a52",
        si: "#0a7682",
        alloy: "#6a3fd0",
        heat: "#f2a23b",
        band: "#15130f",
        deep: "#3a3226",
    },
    Theme {
        name: "dark",
        canvas: "#0a0a0a",
        elevated: "#141418",
        ink: "#f4f1ea",
        faint: "#a3a8b2",
        rule: "#ffffff",
        grid: 0.06,
        fe: "#f2a23b",
        ba: "#34e0a1",
        si: "#38e0e0",
        alloy: "#8b5cf6",
        heat: "#f2a23b",
        band: "#040405",
        deep: "#2a2632",
    },
];

impl Theme {
    pub fn group(&self, key: &str) -> &'static str {
        match key {
            "fe" => self.fe,
            "ba" => self.ba,
            _ => self.si,
        }
    }
}

pub struct Doc<'f> {
    pub w: f32,
    pub h: f32,
    title: String,
    desc: String,
    pub glyphs: Glyphs<'f>,
    pub body: String,
    defs: String,
    css: String,
    motion: String,
    ids: u32,
}

impl<'f> Doc<'f> {
    pub fn new(fonts: &'f Fonts, w: f32, h: f32, title: &str, desc: &str) -> Self {
        Doc {
            w,
            h,
            title: title.into(),
            desc: desc.into(),
            glyphs: Glyphs::new(fonts),
            body: String::new(),
            defs: String::new(),
            css: String::new(),
            motion: String::new(),
            ids: 0,
        }
    }

    /// A number unique within this document, for prefixing ids.
    pub fn next_id(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }

    pub fn raw(&mut self, s: impl AsRef<str>) {
        self.body.push_str(s.as_ref());
    }

    pub fn def(&mut self, s: impl AsRef<str>) {
        self.defs.push_str(s.as_ref());
    }

    pub fn css(&mut self, s: &str) {
        self.css.push_str(s);
    }

    /// CSS that only applies when the viewer allows motion.
    pub fn motion(&mut self, s: &str) {
        self.motion.push_str(s);
    }

    pub fn text(&mut self, x: f32, y: f32, s: &str, style: &Style) -> f32 {
        self.glyphs.text(&mut self.body, x, y, s, style)
    }

    pub fn measure(&self, s: &str, style: &Style) -> f32 {
        self.glyphs.measure(s, style)
    }

    /// Greedy word wrap by shaped width.
    pub fn wrap(&self, s: &str, style: &Style, max: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in s.split_whitespace() {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && self.measure(&candidate, style) > max {
                lines.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    /// Draws wrapped text; returns the baseline of the last line.
    pub fn paragraph(&mut self, x: f32, y: f32, s: &str, style: &Style, max: f32, leading: f32) -> f32 {
        let lines = self.wrap(s, style, max);
        let mut yy = y;
        for (i, l) in lines.iter().enumerate() {
            yy = y + leading * i as f32;
            self.text(x, yy, l, style);
        }
        yy
    }

    /// Paper or night canvas with a blueprint grid.
    pub fn canvas(&mut self, t: &Theme) {
        let step = 32;
        self.def(format!(
            "<pattern id=\"grid\" width=\"{step}\" height=\"{step}\" patternUnits=\"userSpaceOnUse\">\
             <path d=\"M {step} 0 L 0 0 0 {step}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"{}\" stroke-width=\"1\"/></pattern>",
            t.rule, t.grid
        ));
        self.raw(format!(
            "<rect width=\"100%\" height=\"100%\" rx=\"16\" fill=\"{}\"/><rect width=\"100%\" height=\"100%\" rx=\"16\" fill=\"url(#grid)\"/>",
            t.canvas
        ));
    }

    pub fn finish(self) -> String {
        let mut s = String::new();
        let _ = write!(
            s,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" role=\"img\" aria-labelledby=\"t d\">\
             <title id=\"t\">{}</title><desc id=\"d\">{}</desc><style>{}@media (prefers-reduced-motion:no-preference){{{}}}</style>",
            esc(&self.title),
            esc(&self.desc),
            self.css,
            self.motion,
            w = self.w,
            h = self.h,
        );
        let glyph_defs = self.glyphs.defs();
        s.push_str(&glyph_defs[..glyph_defs.len() - "</defs>".len()]);
        s.push_str(&self.defs);
        s.push_str("</defs>");
        s.push_str(&self.body);
        s.push_str("</svg>\n");
        s
    }
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
