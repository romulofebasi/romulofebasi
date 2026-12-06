//! The ASSAY panels: cast, elements, specimens, structure and surface.
//!
//! Panels are drawn on a 1280-wide canvas. GitHub shrinks them to about a
//! quarter of that on a phone, so readable text stays at 22px or more.

use std::fmt::Write as _;

use crate::model::{Profile, ReleaseRepo, Stats};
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

pub fn elements(fonts: &Fonts, p: &Profile, t: &Theme) -> String {
    let desc = p
        .flagships
        .iter()
        .map(|e| format!("{}: {} ({}).", e.name, e.pitch, e.status.replace("  ·  ", ", ")))
        .chain(p.trace.iter().map(|e| format!("Also: {}, {}.", e.name, e.pitch)))
        .collect::<Vec<_>>()
        .join(" ");
    let mut doc = Doc::new(fonts, W, 0.0, "Elements: what I am building", &desc);
    doc.canvas(t);
    label(&mut doc, M, 72.0, "ELEMENTS  /  WHAT I AM BUILDING", t);

    let (tw, th, gap) = ((W - 2.0 * M - 20.0) / 2.0, 296.0, 20.0);
    let top = 104.0;
    for (i, e) in p.flagships.iter().enumerate() {
        let x = M + (i % 2) as f32 * (tw + gap);
        let y = top + (i / 2) as f32 * (th + gap);
        let c = t.group(&e.group);
        let delay = 0.1 + i as f32 * 0.1;
        let _ = write!(doc.body, "<g class=\"cell\" style=\"animation-delay:{delay:.2}s\">");
        doc.raw(format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{tw}\" height=\"{th}\" rx=\"8\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\".16\"/>\
             <rect x=\"{x}\" y=\"{y}\" width=\"{tw}\" height=\"6\" fill=\"{c}\"/>",
            t.elevated, t.rule
        ));
        if e.public {
            doc.raw(format!(
                "<path class=\"sweep\" d=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"3\" pathLength=\"100\"/>",
                round_rect(x, y, tw, th, 8.0)
            ));
        }
        doc.text(x + 32.0, y + 56.0, &format!("{:02}", i + 1), &Style::new(Font::Mono, 26.0, t.faint));
        let st = if e.public { Style::new(Font::MonoBold, 22.0, c) } else { Style::new(Font::Mono, 22.0, t.faint) };
        doc.text(x + tw - 32.0, y + 56.0, &e.status, &st.tracking(1.5).anchor(Anchor::End));
        doc.text(x + 32.0, y + 200.0, &e.symbol, &Style::new(Font::Serif, 150.0, t.ink));
        let nx = x + 218.0;
        doc.text(nx, y + 130.0, &e.name, &Style::new(Font::SansBold, 50.0, t.ink));
        let pitch = Style::new(Font::Sans, 29.0, t.ink);
        max_lines(&doc, "pitch", &e.pitch, &pitch, tw - 218.0 - 32.0, 2);
        doc.paragraph(nx, y + 176.0, &e.pitch, &pitch, tw - 218.0 - 32.0, 37.0);
        doc.text(x + 32.0, y + th - 32.0, &e.detail, &Style::new(Font::Mono, 22.0, t.faint).tracking(0.5));
        doc.raw("</g>");
    }

    // Legend for the groups.
    let ly = top + 2.0 * th + gap + 66.0;
    let mut lx = M;
    for g in &p.groups {
        doc.text(lx, ly, &g.symbol, &Style::new(Font::SerifItalic, 44.0, t.group(&g.key)));
        lx += 58.0;
        lx += doc.text(lx, ly - 6.0, &g.label, &Style::new(Font::Mono, 22.0, t.faint).tracking(1.0)) + 52.0;
    }

    // Trace elements.
    let ty = ly + 76.0;
    label(&mut doc, M, ty, "TRACE ELEMENTS  /  ALSO BUILT", t);
    let n = p.trace.len() as f32;
    let (sw, sh, sg) = ((W - 2.0 * M - (n - 1.0) * 16.0) / n, 214.0, 16.0);
    for (i, e) in p.trace.iter().enumerate() {
        let x = M + i as f32 * (sw + sg);
        let y = ty + 28.0;
        let c = t.group(&e.group);
        let delay = 0.5 + i as f32 * 0.08;
        let _ = write!(doc.body, "<g class=\"cell\" style=\"animation-delay:{delay:.2}s\">");
        doc.raw(format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{sw}\" height=\"{sh}\" rx=\"8\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\".16\"/>\
             <rect x=\"{x}\" y=\"{y}\" width=\"{sw}\" height=\"5\" fill=\"{c}\"/>",
            t.elevated, t.rule
        ));
        let sym = doc.text(x + 24.0, y + 86.0, &e.symbol, &Style::new(Font::Serif, 74.0, t.ink));
        doc.text(x + 24.0 + sym + 14.0, y + 78.0, &e.name, &Style::new(Font::SansBold, 29.0, t.ink));
        let pitch = Style::new(Font::Sans, 26.0, t.faint);
        max_lines(&doc, "trace pitch", &e.pitch, &pitch, sw - 48.0, 2);
        doc.paragraph(x + 24.0, y + 140.0, &e.pitch, &pitch, sw - 48.0, 34.0);
        doc.raw("</g>");
    }
    doc.h = ty + 28.0 + sh + 48.0;

    doc.motion(&format!(
        ".cell{{animation:settle .6s {EASE} both;}}@keyframes settle{{from{{opacity:0;transform:translateY(-14px);}}}}\
         .sweep{{stroke-dasharray:100;animation:sweep 1.2s ease-in-out 1s both;}}@keyframes sweep{{from{{stroke-dashoffset:100;}}}}"
    ));
    doc.finish()
}

// ------------------------------------------------------------------ specimens

/// One clickable card per public repository; the README wraps each in a link.
pub fn specimen(fonts: &Fonts, r: &ReleaseRepo, s: &Stats, t: &Theme) -> String {
    let (w, h) = (632.0, 420.0);
    let release = s.releases.iter().find(|x| x.repo == r.repo);
    let version = release.map(|x| format!("{}  ·  {}", x.tag, x.date)).unwrap_or_default();
    let desc = format!("{}: {}. Latest release {}. Install: {}", r.name, r.pitch, version.replace("  ·  ", ", "), r.install);
    let mut doc = Doc::new(fonts, w, h, &format!("{}, public", r.name), &desc);
    doc.canvas(t);
    let c = t.group(&r.group);
    let m = 28.0;
    doc.raw(format!(
        "<rect x=\"{m}\" y=\"{m}\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"{}\"/>\
         <path class=\"sweep\" d=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"3\" pathLength=\"100\"/>\
         <rect x=\"{m}\" y=\"{m}\" width=\"{}\" height=\"6\" fill=\"{c}\"/>",
        w - 2.0 * m,
        h - 2.0 * m,
        t.elevated,
        round_rect(m, m, w - 2.0 * m, h - 2.0 * m, 8.0),
        w - 2.0 * m
    ));
    let x = m + 28.0;
    let right = w - m - 28.0;
    doc.text(x, m + 56.0, "PUBLIC", &Style::new(Font::MonoBold, 22.0, c).tracking(2.0));
    doc.text(right, m + 56.0, "OPEN  \u{2197}", &Style::new(Font::MonoBold, 22.0, c).tracking(2.0).anchor(Anchor::End));
    doc.text(x, m + 196.0, &r.symbol, &Style::new(Font::Serif, 140.0, t.ink));
    let nx = x + 190.0;
    doc.text(nx, m + 132.0, &r.name, &Style::new(Font::SansBold, 48.0, t.ink));
    let pitch = Style::new(Font::Sans, 28.0, t.ink);
    max_lines(&doc, "specimen pitch", &r.pitch, &pitch, right - nx, 2);
    doc.paragraph(nx, m + 176.0, &r.pitch, &pitch, right - nx, 36.0);
    doc.text(x, m + 262.0, &version, &Style::new(Font::Mono, 24.0, t.faint));

    // Install command, shrunk to fit the card if needed.
    let by = h - m - 76.0;
    doc.raw(format!(
        "<rect x=\"{x}\" y=\"{by}\" width=\"{}\" height=\"52\" rx=\"6\" fill=\"{}\"/>",
        right - x,
        t.band
    ));
    let mut size = 22.0;
    let cmd = r.install.clone();
    while size > 14.0 && doc.measure(&cmd, &Style::new(Font::Mono, size, t.ink)) > right - x - 36.0 {
        size -= 1.0;
    }
    doc.text(x + 18.0, by + 34.0, &cmd, &Style::new(Font::Mono, size, "#f4f1ea"));
    doc.motion(".sweep{stroke-dasharray:100;animation:sweep 1.2s ease-in-out .3s both;}@keyframes sweep{from{stroke-dashoffset:100;}}");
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
