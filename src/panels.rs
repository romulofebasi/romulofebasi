//! The ASSAY panels: cast, elements, specimens, structure and surface.
//!
//! Panels are drawn on a 1280-wide canvas. GitHub shrinks them to about a
//! quarter of that on a phone, so readable text stays at 22px or more.

use std::fmt::Write as _;
use std::path::Path;

use crate::model::{Profile, ReleaseRepo, Stats};
use crate::seal;
use crate::svg::{Doc, Theme};
use crate::text::{Anchor, Font, Fonts, Style, num};

const W: f32 = 1280.0;
const M: f32 = 64.0;
const EASE: &str = "cubic-bezier(.2,.8,.2,1)";

fn label(doc: &mut Doc, x: f32, y: f32, s: &str, t: &Theme) {
    doc.text(x, y, s, &Style::new(Font::Mono, 22.0, t.faint).tracking(2.0));
}

/// A rounded rectangle as a path, so `pathLength` behaves in every browser.
fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> String {
    format!(
        "M{} {y}H{}A{r} {r} 0 0 1 {} {}V{}A{r} {r} 0 0 1 {} {}H{}A{r} {r} 0 0 1 {x} {}V{}A{r} {r} 0 0 1 {} {y}Z",
        num(x + r),
        num(x + w - r),
        num(x + w),
        num(y + r),
        num(y + h - r),
        num(x + w - r),
        num(y + h),
        num(x + r),
        num(y + h - r),
        num(y + r),
        num(x + r),
    )
}

fn max_lines(doc: &Doc, what: &str, text: &str, style: &Style, width: f32, max: usize) {
    let n = doc.wrap(text, style, width).len();
    assert!(n <= max, "{what} wraps to {n} lines (max {max}); shorten it: {text}");
}

// ------------------------------------------------------------------ cast

pub fn cast(fonts: &Fonts, p: &Profile, s: &Stats, t: &Theme) -> String {
    let title = format!("{}. {} {}", p.name, p.headline[0], p.headline[1]);
    let mut doc = Doc::new(fonts, W, 0.0, &title, &format!("{} {}", p.lede, p.bio));
    doc.canvas(t);
    let mut stamp = format!("ASSAY No. {}-{}", p.since, p.symbol.to_uppercase());
    if !s.batch.is_empty() {
        stamp.push_str(&format!("  ·  BATCH {}", s.batch));
    }
    label(&mut doc, M, 72.0, &stamp, t);
    doc.text(W - M, 72.0, &p.place, &Style::new(Font::Mono, 22.0, t.faint).tracking(2.0).anchor(Anchor::End));

    // The element tile, filled by a pour that cools away.
    let (x, y, s) = (M, 112.0, 360.0);
    doc.def(format!("<clipPath id=\"tc\"><rect x=\"{x}\" y=\"{y}\" width=\"{s}\" height=\"{s}\" rx=\"8\"/></clipPath>"));
    doc.raw(format!("<rect x=\"{x}\" y=\"{y}\" width=\"{s}\" height=\"{s}\" rx=\"8\" fill=\"{}\"/>", t.elevated));
    doc.raw(format!(
        "<g clip-path=\"url(#tc)\"><rect class=\"pour\" x=\"{x}\" y=\"{y}\" width=\"{s}\" height=\"{s}\" fill=\"{}\"/></g>",
        t.heat
    ));
    doc.raw(format!(
        "<rect class=\"rim\" x=\"{x}\" y=\"{y}\" width=\"{s}\" height=\"{s}\" rx=\"8\" fill=\"none\" stroke=\"{}\" stroke-width=\"3\"/>",
        t.alloy
    ));
    doc.text(x + 28.0, y + 54.0, &p.born.to_string(), &Style::new(Font::Mono, 28.0, t.faint));
    doc.text(x + s - 28.0, y + 54.0, "EST.", &Style::new(Font::Mono, 24.0, t.faint).tracking(1.0).anchor(Anchor::End));
    doc.text(
        x + s / 2.0,
        y + 236.0,
        &p.symbol,
        &Style::new(Font::Serif, 184.0, t.ink).anchor(Anchor::Middle).stagger("drop", 0.45, 0.09),
    );
    doc.text(x + s / 2.0, y + 290.0, &p.name, &Style::new(Font::SansMedium, 32.0, t.ink).anchor(Anchor::Middle));
    for (i, g) in p.groups.iter().enumerate() {
        let cx = x + s / 2.0 - 90.0 + i as f32 * 90.0;
        doc.raw(format!("<circle cx=\"{}\" cy=\"{}\" r=\"6\" fill=\"{}\"/>", num(cx - 22.0), num(y + 324.0), t.group(&g.key)));
        doc.text(cx - 8.0, y + 332.0, &g.symbol, &Style::new(Font::Mono, 22.0, t.faint));
    }

    // Statement.
    let cx = 484.0;
    let maxw = W - M - cx;
    doc.text(cx, 196.0, &p.headline[0], &Style::new(Font::Serif, 84.0, t.ink).stagger("rise", 0.15, 0.02));
    doc.text(cx, 284.0, &p.headline[1], &Style::new(Font::SerifItalic, 84.0, t.ink).stagger("rise", 0.45, 0.02));
    let lede = Style::new(Font::Sans, 30.0, t.faint).class("fade");
    max_lines(&doc, "lede", &p.lede, &lede, maxw, 3);
    doc.paragraph(cx, 350.0, &p.lede.clone(), &lede, maxw, 42.0);

    // The longer story, full width under the tile and the statement.
    let ry = y + s + 52.0;
    doc.raw(format!(
        "<rect class=\"fade\" x=\"{M}\" y=\"{ry}\" width=\"{}\" height=\"1\" fill=\"{}\" fill-opacity=\".2\"/>",
        W - 2.0 * M,
        t.rule
    ));
    let bio = Style::new(Font::Sans, 32.0, t.ink).class("bio");
    let last = doc.paragraph(M, ry + 62.0, &p.bio.clone(), &bio, W - 2.0 * M, 46.0);
    doc.h = last + 58.0;

    doc.css(".pour{opacity:0;transform-box:fill-box;transform-origin:50% 100%;}");
    doc.motion(&format!(
        ".pour{{animation:pour 1.3s {EASE} .05s both;}}\
         @keyframes pour{{0%{{opacity:1;transform:scaleY(0);}}55%{{opacity:1;transform:scaleY(1);}}100%{{opacity:0;transform:scaleY(1);}}}}\
         .rim{{animation:fade .6s ease-out .9s both;}}\
         .drop{{animation:drop .7s {EASE} both;}}@keyframes drop{{from{{opacity:0;transform:translateY(520px);}}}}\
         .rise{{animation:rise .6s {EASE} both;}}@keyframes rise{{from{{opacity:0;transform:translateY(-300px);}}}}\
         .fade{{animation:fade .7s ease-out 1s both;}}@keyframes fade{{from{{opacity:0;}}}}\
         .bio{{animation:fade .8s ease-out 1.3s both;}}"
    ));
    doc.finish()
}

// ------------------------------------------------------------------ elements

/// Seal-led, no boxes: one lead product, three beside it, the rest in a line.
pub fn elements(fonts: &Fonts, root: &Path, p: &Profile, t: &Theme) -> String {
    let desc = p
        .flagships
        .iter()
        .map(|e| format!("{}: {} ({}).", e.name, e.pitch, e.status))
        .chain(std::iter::once(format!(
            "Also built: {}.",
            p.trace.iter().map(|e| format!("{}, {}", e.name, e.pitch.to_lowercase())).collect::<Vec<_>>().join("; ")
        )))
        .collect::<Vec<_>>()
        .join(" ");
    let mut doc = Doc::new(fonts, W, 0.0, "Elements: what I am building", &desc);
    doc.canvas(t);
    label(&mut doc, M, 72.0, "ELEMENTS  /  WHAT I AM BUILDING", t);
    let status = |doc: &mut Doc, x: f32, y: f32, s: &str, size: f32| {
        doc.text(x, y, s, &Style::new(Font::SerifItalic, size, t.faint).class("fade"));
    };

    // Lead product.
    let lead = &p.flagships[0];
    let (ly, ls) = (116.0, 196.0);
    seal::draw(&mut doc, root, &lead.seal, M, ly, ls, "stamp");
    let lx = M + ls + 52.0;
    doc.text(lx, ly + 100.0, &lead.name, &Style::new(Font::Serif, 112.0, t.ink).class("fade"));
    let pitch = Style::new(Font::Sans, 32.0, t.ink).class("fade");
    max_lines(&doc, "lead pitch", &lead.pitch, &pitch, W - M - lx, 2);
    let last = doc.paragraph(lx, ly + 158.0, &lead.pitch, &pitch, W - M - lx, 44.0);
    status(&mut doc, lx, last + 50.0, &lead.status, 30.0);
    let mut y = (last + 50.0).max(ly + ls) + 84.0;

    // The next three, in columns.
    let rest = &p.flagships[1..];
    let n = rest.len() as f32;
    let gap = 56.0;
    let cw = (W - 2.0 * M - gap * (n - 1.0)) / n;
    let cs = 112.0;
    let pitch = Style::new(Font::Sans, 26.0, t.ink).class("fade");
    let lines = rest.iter().map(|e| doc.wrap(&e.pitch, &pitch, cw).len()).max().unwrap_or(1);
    assert!(lines <= 3, "a flagship pitch wraps to {lines} lines; shorten it");
    for (i, e) in rest.iter().enumerate() {
        let x = M + i as f32 * (cw + gap);
        seal::draw(&mut doc, root, &e.seal, x, y, cs, "stamp");
        doc.text(x, y + cs + 74.0, &e.name, &Style::new(Font::Serif, 64.0, t.ink).class("fade"));
        doc.paragraph(x, y + cs + 124.0, &e.pitch, &pitch, cw, 36.0);
        status(&mut doc, x, y + cs + 124.0 + 36.0 * (lines as f32 - 1.0) + 50.0, &e.status, 26.0);
    }
    y += cs + 124.0 + 36.0 * (lines as f32 - 1.0) + 50.0 + 92.0;

    // Everything else, on one line.
    label(&mut doc, M, y, "ALSO BUILT", t);
    y += 32.0;
    let n = p.trace.len() as f32;
    let iw = (W - 2.0 * M) / n;
    let ts = 72.0;
    let tp = Style::new(Font::Sans, 24.0, t.faint).class("fade");
    for (i, e) in p.trace.iter().enumerate() {
        let x = M + i as f32 * iw;
        match &e.seal {
            Some(name) => seal::draw(&mut doc, root, name, x, y, ts, "stamp"),
            None => seal::monogram(&mut doc, t, &e.symbol, x, y, ts, "stamp"),
        }
        let tx = x + ts + 16.0;
        doc.text(tx, y + ts / 2.0 + 10.0, &e.name, &Style::new(Font::SansBold, 28.0, t.ink).class("fade"));
        max_lines(&doc, "trace pitch", &e.pitch, &tp, iw - 32.0, 2);
        doc.paragraph(x, y + ts + 40.0, &e.pitch, &tp, iw - 32.0, 30.0);
    }
    doc.h = y + ts + 40.0 + 30.0 + 56.0;

    doc.motion(&format!(
        ".stamp{{transform-box:fill-box;transform-origin:50% 50%;animation:stamp .7s {EASE} both;}}\
         @keyframes stamp{{from{{opacity:0;transform:scale(1.12);}}}}\
         .fade{{animation:fade .8s ease-out .35s both;}}@keyframes fade{{from{{opacity:0;}}}}"
    ));
    doc.finish()
}

// ------------------------------------------------------------------ specimens

/// One clickable card per public repository; the README wraps each in a link.
pub fn specimen(fonts: &Fonts, root: &Path, r: &ReleaseRepo, s: &Stats, t: &Theme) -> String {
    let (w, h) = (632.0, 400.0);
    let release = s.releases.iter().find(|x| x.repo == r.repo);
    let version = release.map(|x| format!("{}, released {}", x.tag, x.date)).unwrap_or_default();
    let desc = format!("{}: {}. {}. Install: {}", r.name, r.pitch, version, r.install);
    let mut doc = Doc::new(fonts, w, h, &format!("{}, public", r.name), &desc);
    doc.canvas(t);
    let c = t.group(&r.group);
    let m = 24.0;
    doc.raw(format!(
        "<rect x=\"{m}\" y=\"{m}\" width=\"{}\" height=\"{}\" rx=\"14\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\".18\"/>\
         <path class=\"sweep\" d=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"2.5\" pathLength=\"100\"/>",
        w - 2.0 * m,
        h - 2.0 * m,
        t.elevated,
        t.rule,
        round_rect(m, m, w - 2.0 * m, h - 2.0 * m, 14.0),
    ));
    let x = m + 32.0;
    let right = w - m - 32.0;
    seal::draw(&mut doc, root, &r.seal, x, m + 32.0, 104.0, "seal");
    let nx = x + 104.0 + 28.0;
    doc.text(nx, m + 84.0, &r.name, &Style::new(Font::Serif, 60.0, t.ink));
    doc.text(nx, m + 122.0, &version, &Style::new(Font::SerifItalic, 24.0, t.faint));
    doc.text(right, m + 54.0, "\u{2197}", &Style::new(Font::Sans, 30.0, c).anchor(Anchor::End));
    let pitch = Style::new(Font::Sans, 28.0, t.ink);
    max_lines(&doc, "specimen pitch", &r.pitch, &pitch, right - x, 2);
    doc.paragraph(x, m + 196.0, &r.pitch, &pitch, right - x, 38.0);

    // Install command, shrunk to fit the card if needed.
    let by = h - m - 32.0 - 54.0;
    doc.raw(format!(
        "<rect x=\"{x}\" y=\"{by}\" width=\"{}\" height=\"54\" rx=\"8\" fill=\"{}\"/>",
        right - x,
        t.band
    ));
    let mut size = 22.0;
    while size > 14.0 && doc.measure(&r.install, &Style::new(Font::Mono, size, t.ink)) > right - x - 40.0 {
        size -= 1.0;
    }
    doc.text(x + 20.0, by + 35.0, &r.install, &Style::new(Font::Mono, size, "#f4f1ea"));
    doc.motion(".sweep{stroke-dasharray:100;animation:sweep 1.2s ease-in-out .3s both;}@keyframes sweep{from{stroke-dashoffset:100;}}");
    doc.finish()
}

// ------------------------------------------------------------------ divider

/// Separates the private story above from the public work below.
pub fn divider(fonts: &Fonts, t: &Theme) -> String {
    let mut doc = Doc::new(fonts, W, 170.0, "Above the surface", "Above the surface: what you can open, install and read today.");
    doc.canvas(t);
    doc.raw(format!(
        "<rect class=\"line\" x=\"{M}\" y=\"60\" width=\"{}\" height=\"3\" fill=\"{}\"/>",
        W - 2.0 * M,
        t.ink
    ));
    doc.text(M, 124.0, "Above the surface.", &Style::new(Font::Serif, 52.0, t.ink));
    doc.text(W - M, 120.0, "What you can open, install and read today.", &Style::new(Font::SerifItalic, 30.0, t.faint).anchor(Anchor::End));
    doc.motion(&format!(
        ".line{{transform-box:fill-box;transform-origin:0 50%;animation:draw 1s {EASE} both;}}@keyframes draw{{from{{transform:scaleX(0);}}}}"
    ));
    doc.finish()
}

// ------------------------------------------------------------------ structure

pub fn structure(fonts: &Fonts, p: &Profile, t: &Theme) -> String {
    let desc = format!(
        "Platforms I ship to: {}.",
        p.platforms
            .iter()
            .map(|x| format!("{} ({})", x.name, x.stack.to_lowercase().replace("  ·  ", ", ")))
            .collect::<Vec<_>>()
            .join("; ")
    );
    let mut doc = Doc::new(fonts, W, 0.0, "Crystal structure: platforms I ship to", &desc);
    doc.canvas(t);
    label(&mut doc, M, 72.0, "CRYSTAL STRUCTURE  /  PLATFORMS I SHIP TO", t);
    let (cols, gx, gy) = (3usize, 44.0, 40.0);
    let tw = (W - 2.0 * M - gx * (cols as f32 - 1.0)) / cols as f32;
    let th = 132.0;
    let top = 108.0;
    let n = p.platforms.len();
    let rows = n.div_ceil(cols);
    // Bonds first, so tiles sit on top of them; they appear once the tiles have landed.
    for i in 0..n {
        let (r, c) = (i / cols, i % cols);
        let cx = M + c as f32 * (tw + gx) + tw / 2.0;
        let cy = top + r as f32 * (th + gy) + th / 2.0;
        let mut ends = Vec::new();
        if c + 1 < cols && i + 1 < n {
            ends.push((cx + tw + gx, cy));
        }
        if r + 1 < rows && i + cols < n {
            ends.push((cx, cy + th + gy));
        }
        for (x2, y2) in ends {
            doc.raw(format!(
                "<line class=\"bond\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-opacity=\".4\" stroke-width=\"2\" stroke-dasharray=\"6 6\"/>",
                num(cx), num(cy), num(x2), num(y2), t.rule
            ));
        }
    }
    for (i, x) in p.platforms.iter().enumerate() {
        let (r, c) = (i / cols, i % cols);
        let tx = M + c as f32 * (tw + gx);
        let ty = top + r as f32 * (th + gy);
        let delay = 0.1 + (r + c) as f32 * 0.1;
        let _ = write!(doc.body, "<g class=\"cell\" style=\"animation-delay:{delay:.2}s\">");
        doc.raw(format!(
            "<rect x=\"{tx}\" y=\"{ty}\" width=\"{tw}\" height=\"{th}\" rx=\"8\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\".16\"/>",
            t.elevated, t.rule
        ));
        doc.raw(format!("<circle cx=\"{}\" cy=\"{}\" r=\"7\" fill=\"{}\"/>", tx + 34.0, ty + 51.0, t.alloy));
        doc.text(tx + 56.0, ty + 64.0, &x.name, &Style::new(Font::SansBold, 40.0, t.ink));
        doc.text(tx + 26.0, ty + 108.0, &x.stack, &Style::new(Font::Mono, 22.0, t.faint).tracking(0.5));
        doc.raw("</g>");
    }
    doc.h = top + rows as f32 * (th + gy) - gy + 52.0;
    doc.motion(&format!(
        ".cell{{animation:settle .6s {EASE} both;}}@keyframes settle{{from{{opacity:0;transform:translateY(-14px);}}}}\
         .bond{{animation:fade .5s ease-out .8s both;}}@keyframes fade{{from{{opacity:0;}}}}"
    ));
    doc.finish()
}

// ------------------------------------------------------------------ surface

pub fn surface_sentence(s: &Stats) -> Option<(u32, String)> {
    let c = s.contributions.as_ref().filter(|c| c.total > 0)?;
    let pct = (c.private as f64 * 100.0 / c.total as f64).round() as u32;
    Some((pct, format!("{pct}% of my {} contributions in the last 12 months went to private repositories.", thousands(c.total))))
}

pub fn surface(fonts: &Fonts, s: &Stats, t: &Theme) -> Option<String> {
    let (pct, sentence) = surface_sentence(s)?;
    let share = pct as f32 / 100.0;
    let mut doc = Doc::new(fonts, W, 400.0, "Surface", &format!("{sentence} The contribution graph below is only the surface."));
    doc.canvas(t);
    label(&mut doc, M, 72.0, "SURFACE  /  WHAT THE GRAPH BELOW CAN SEE", t);

    // Ingot cross-section: polished above the line, crystalline below.
    let (x0, x1, y0, y1, inset) = (M, 560.0, 116.0, 344.0, 40.0);
    let surface_y = y0 + (y1 - y0) * (1.0 - share);
    doc.def(format!(
        "<clipPath id=\"ingot\"><path d=\"M{} {y0} L{} {y0} L{x1} {y1} L{x0} {y1} Z\"/></clipPath>\
         <pattern id=\"hatch\" width=\"10\" height=\"10\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\">\
         <rect width=\"10\" height=\"10\" fill=\"{}\"/><rect width=\"3\" height=\"10\" fill=\"{}\" fill-opacity=\".35\"/></pattern>",
        x0 + inset,
        x1 - inset,
        t.deep,
        t.alloy
    ));
    doc.raw(format!(
        "<g clip-path=\"url(#ingot)\"><rect x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>\
         <rect class=\"depth\" x=\"{x0}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#hatch)\"/></g>",
        x1 - x0,
        y1 - y0,
        t.heat,
        num(surface_y),
        x1 - x0,
        num(y1 - surface_y)
    ));
    doc.raw(format!(
        "<path d=\"M{} {y0} L{} {y0} L{x1} {y1} L{x0} {y1} Z\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\"/>",
        x0 + inset,
        x1 - inset,
        t.ink
    ));
    doc.raw(format!(
        "<rect class=\"line\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"3\" fill=\"{}\"/>",
        x0 - 16.0,
        num(surface_y - 1.5),
        x1 - x0 + 32.0,
        t.ink
    ));
    doc.text(x1 + 26.0, surface_y + 9.0, &format!("{}%", 100 - pct), &Style::new(Font::MonoBold, 24.0, t.ink));

    let tx = 660.0;
    let last = doc.paragraph(tx, 164.0, &sentence, &Style::new(Font::Serif, 48.0, t.ink).class("fade"), W - M - tx, 56.0);
    doc.text(tx, last + 58.0, "The graph below is only the surface.", &Style::new(Font::SerifItalic, 36.0, t.faint).class("fade"));
    doc.motion(&format!(
        ".line{{transform-box:fill-box;animation:sink 1s {EASE} .2s both;}}@keyframes sink{{from{{transform:translateY({}px);}}}}\
         .depth{{transform-box:fill-box;transform-origin:50% 0;animation:grow .8s {EASE} 1s both;}}@keyframes grow{{from{{transform:scaleY(0);}}}}\
         .fade{{animation:fade .8s ease-out 1.2s both;}}@keyframes fade{{from{{opacity:0;}}}}",
        num(y0 - surface_y - 40.0)
    ));
    Some(doc.finish())
}

pub fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
