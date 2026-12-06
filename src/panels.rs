//! The five panels of the ASSAY profile: cast, elements, spectrum, yield, surface.

use std::fmt::Write as _;

use crate::model::{Profile, Stats};
use crate::svg::{Doc, EMISSION, Theme};
use crate::text::{Anchor, Font, Fonts, Style, num};

const W: f32 = 1280.0;
const M: f32 = 64.0;
const EASE: &str = "cubic-bezier(.2,.8,.2,1)";

fn label(doc: &mut Doc, x: f32, y: f32, s: &str, t: &Theme) {
    doc.text(x, y, s, &Style::new(Font::Mono, 20.0, t.faint).tracking(2.0));
}

// ------------------------------------------------------------------ P1 cast

pub fn cast(fonts: &Fonts, p: &Profile, t: &Theme) -> String {
    let title = format!("{}. {} {}", p.name, p.headline[0], p.headline[1]);
    let mut doc = Doc::new(fonts, W, 0.0, &title, &p.lede);
    doc.canvas(t);
    label(&mut doc, M, 72.0, &format!("ASSAY No. {}-{}", p.since, p.symbol.to_uppercase()), t);
    doc.text(W - M, 72.0, &p.place, &Style::new(Font::Mono, 20.0, t.faint).tracking(2.0).anchor(Anchor::End));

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
    doc.text(x + 28.0, y + 52.0, &p.born.to_string(), &Style::new(Font::Mono, 26.0, t.faint));
    doc.text(x + s - 28.0, y + 52.0, "EST.", &Style::new(Font::Mono, 22.0, t.faint).tracking(1.0).anchor(Anchor::End));
    doc.text(
        x + s / 2.0,
        y + 236.0,
        &p.symbol,
        &Style::new(Font::Serif, 184.0, t.ink).anchor(Anchor::Middle).stagger("drop", 0.55, 0.09),
    );
    doc.text(x + s / 2.0, y + 290.0, &p.name, &Style::new(Font::SansMedium, 30.0, t.ink).anchor(Anchor::Middle));
    for (i, g) in p.groups.iter().enumerate() {
        let cx = x + s / 2.0 - 84.0 + i as f32 * 84.0;
        doc.raw(format!("<circle cx=\"{}\" cy=\"{}\" r=\"5.5\" fill=\"{}\"/>", num(cx - 20.0), num(y + 324.0), t.group(&g.key)));
        doc.text(cx - 8.0, y + 331.0, &g.symbol, &Style::new(Font::Mono, 20.0, t.faint));
    }

    // Statement.
    let cx = 484.0;
    let maxw = W - M - cx;
    doc.text(cx, 196.0, &p.headline[0], &Style::new(Font::Serif, 80.0, t.ink).stagger("rise", 1.0, 0.022));
    doc.text(cx, 282.0, &p.headline[1], &Style::new(Font::SerifItalic, 80.0, t.ink).stagger("rise", 1.35, 0.022));
    let lede = Style::new(Font::Sans, 28.0, t.faint).class("fade");
    let last = doc.paragraph(cx, 344.0, &p.lede.clone(), &lede, maxw, 40.0);
    doc.h = (last + 44.0).max(y + s + 56.0);

    doc.css(&format!(".pour{{opacity:0;transform-box:fill-box;transform-origin:50% 100%;}}"));
    doc.motion(&format!(
        ".pour{{animation:pour 1.5s {EASE} .1s both;}}\
         @keyframes pour{{0%{{opacity:1;transform:scaleY(0);}}55%{{opacity:1;transform:scaleY(1);}}100%{{opacity:0;transform:scaleY(1);}}}}\
         .rim{{animation:cool 1.6s ease-out .2s both;}}@keyframes cool{{from{{stroke:{};}}}}\
         .drop{{animation:drop .7s {EASE} both;}}@keyframes drop{{from{{opacity:0;transform:translateY(520px);}}}}\
         .rise{{animation:rise .6s {EASE} both;}}@keyframes rise{{from{{opacity:0;transform:translateY(-420px);}}}}\
         .fade{{animation:fade .8s ease-out 1.8s both;}}@keyframes fade{{from{{opacity:0;}}}}",
        t.heat
    ));
    doc.finish()
}

// ------------------------------------------------------------------ P2 elements

pub fn elements(fonts: &Fonts, p: &Profile, t: &Theme) -> String {
    let desc = p
        .flagships
        .iter()
        .map(|e| format!("{}: {} ({}).", e.name, e.pitch, e.status.to_lowercase()))
        .chain(p.trace.iter().map(|e| format!("Also: {}, {}.", e.name, e.pitch)))
        .collect::<Vec<_>>()
        .join(" ");
    let mut doc = Doc::new(fonts, W, 0.0, "Elements: what I am building", &desc);
    doc.canvas(t);
    label(&mut doc, M, 72.0, "ELEMENTS  /  WHAT I AM BUILDING", t);

    let (tw, th, gap) = ((W - 2.0 * M - 20.0) / 2.0, 288.0, 20.0);
    let top = 104.0;
    for (i, e) in p.flagships.iter().enumerate() {
        let x = M + (i % 2) as f32 * (tw + gap);
        let y = top + (i / 2) as f32 * (th + gap);
        let c = t.group(&e.group);
        let delay = 0.1 + i as f32 * 0.12;
        let _ = write!(doc.body, "<g class=\"cell\" style=\"animation-delay:{delay:.2}s\">");
        doc.raw(format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{tw}\" height=\"{th}\" rx=\"8\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\".16\"/>\
             <rect x=\"{x}\" y=\"{y}\" width=\"{tw}\" height=\"6\" fill=\"{c}\"/>",
            t.elevated, t.rule
        ));
        if e.public {
            doc.raw(format!(
                "<rect class=\"sweep\" x=\"{x}\" y=\"{y}\" width=\"{tw}\" height=\"{th}\" rx=\"8\" fill=\"none\" stroke=\"{c}\" stroke-width=\"3\" pathLength=\"100\"/>"
            ));
        }
        doc.text(x + 32.0, y + 54.0, &format!("{:02}", i + 1), &Style::new(Font::Mono, 24.0, t.faint));
        let status = if e.public { format!("{}  \u{2197}", e.status) } else { e.status.clone() };
        let st = if e.public { Style::new(Font::MonoBold, 20.0, c) } else { Style::new(Font::Mono, 20.0, t.faint) };
        doc.text(x + tw - 32.0, y + 54.0, &status, &st.tracking(1.5).anchor(Anchor::End));
        doc.text(x + 32.0, y + 198.0, &e.symbol, &Style::new(Font::Serif, 150.0, t.ink));
        let nx = x + 218.0;
        doc.text(nx, y + 128.0, &e.name, &Style::new(Font::SansBold, 50.0, t.ink));
        let pitch = Style::new(Font::Sans, 28.0, t.ink);
        let lines = doc.wrap(&e.pitch, &pitch, tw - 218.0 - 32.0);
        assert!(lines.len() <= 2, "pitch for {} wraps to {} lines; shorten it", e.name, lines.len());
        doc.paragraph(nx, y + 172.0, &e.pitch, &pitch, tw - 218.0 - 32.0, 36.0);
        doc.text(x + 32.0, y + th - 32.0, &e.detail, &Style::new(Font::Mono, 18.0, t.faint).tracking(1.0));
        doc.raw("</g>");
    }

    // Legend for the groups.
    let ly = top + 2.0 * th + gap + 64.0;
    let mut lx = M;
    for g in &p.groups {
        doc.text(lx, ly, &g.symbol, &Style::new(Font::SerifItalic, 40.0, t.group(&g.key)));
        lx += 54.0;
        lx += doc.text(lx, ly - 6.0, &g.label, &Style::new(Font::Mono, 18.0, t.faint).tracking(1.5)) + 56.0;
    }

    // Trace elements.
    let ty = ly + 70.0;
    label(&mut doc, M, ty, "TRACE ELEMENTS  /  ALSO BUILT", t);
    let n = p.trace.len() as f32;
    let (sw, sh, sg) = ((W - 2.0 * M - (n - 1.0) * 16.0) / n, 200.0, 16.0);
    for (i, e) in p.trace.iter().enumerate() {
        let x = M + i as f32 * (sw + sg);
        let y = ty + 28.0;
        let c = t.group(&e.group);
        let delay = 0.6 + i as f32 * 0.08;
        let _ = write!(doc.body, "<g class=\"cell\" style=\"animation-delay:{delay:.2}s\">");
        doc.raw(format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{sw}\" height=\"{sh}\" rx=\"8\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\".16\"/>\
             <rect x=\"{x}\" y=\"{y}\" width=\"{sw}\" height=\"5\" fill=\"{c}\"/>",
            t.elevated, t.rule
        ));
        let sym = doc.text(x + 24.0, y + 84.0, &e.symbol, &Style::new(Font::Serif, 72.0, t.ink));
        doc.text(x + 24.0 + sym + 16.0, y + 76.0, &e.name, &Style::new(Font::SansBold, 28.0, t.ink));
        let pitch = Style::new(Font::Sans, 23.0, t.faint);
        let lines = doc.wrap(&e.pitch, &pitch, sw - 48.0);
        assert!(lines.len() <= 2, "pitch for {} wraps to {} lines; shorten it", e.name, lines.len());
        doc.paragraph(x + 24.0, y + 136.0, &e.pitch, &pitch, sw - 48.0, 32.0);
        doc.raw("</g>");
    }
    doc.h = ty + 28.0 + sh + 48.0;

    doc.motion(&format!(
        ".cell{{animation:settle .7s {EASE} both;}}@keyframes settle{{from{{opacity:0;transform:translateY(-14px);}}}}\
         .sweep{{stroke-dasharray:100;animation:sweep 1.4s ease-in-out 1.2s both;}}@keyframes sweep{{from{{stroke-dashoffset:100;}}}}"
    ));
    doc.finish()
}

// ------------------------------------------------------------------ structure

pub fn structure(fonts: &Fonts, p: &Profile, t: &Theme) -> String {
    let desc = format!(
        "Platforms I ship to: {}. {}",
        p.platforms.iter().map(|x| format!("{} ({})", x.name, x.stack.to_lowercase().replace("  ·  ", ", "))).collect::<Vec<_>>().join("; "),
        p.structure_note
    );
    let mut doc = Doc::new(fonts, W, 0.0, "Structure: platforms I ship to", &desc);
    doc.canvas(t);
    label(&mut doc, M, 72.0, "CRYSTAL STRUCTURE  /  PLATFORMS I SHIP TO", t);
    let (cols, gx, gy) = (3usize, 40.0, 36.0);
    let tw = (W - 2.0 * M - gx * (cols as f32 - 1.0)) / cols as f32;
    let th = 116.0;
    let top = 108.0;
    let rows = p.platforms.len().div_ceil(cols);
    // Bonds first, so tiles sit on top of them.
    for r in 0..rows {
        for c in 0..cols {
            let i = r * cols + c;
            if i >= p.platforms.len() {
                continue;
            }
            let cx = M + c as f32 * (tw + gx) + tw / 2.0;
            let cy = top + r as f32 * (th + gy) + th / 2.0;
            let delay = 0.1 + (r + c) as f32 * 0.12;
            if c + 1 < cols && i + 1 < p.platforms.len() {
                doc.raw(format!(
                    "<line class=\"bond\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-opacity=\".35\" stroke-width=\"2\" stroke-dasharray=\"6 6\" pathLength=\"100\" style=\"animation-delay:{delay:.2}s\"/>",
                    num(cx), num(cy), num(cx + tw + gx), num(cy), t.rule
                ));
            }
            if r + 1 < rows && i + cols < p.platforms.len() {
                doc.raw(format!(
                    "<line class=\"bond\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-opacity=\".35\" stroke-width=\"2\" stroke-dasharray=\"6 6\" pathLength=\"100\" style=\"animation-delay:{delay:.2}s\"/>",
                    num(cx), num(cy), num(cx), num(cy + th + gy), t.rule
                ));
            }
        }
    }
    for (i, x) in p.platforms.iter().enumerate() {
        let (r, c) = (i / cols, i % cols);
        let tx = M + c as f32 * (tw + gx);
        let ty = top + r as f32 * (th + gy);
        let col = t.group(&x.group);
        let delay = 0.2 + (r + c) as f32 * 0.12;
        let _ = write!(doc.body, "<g class=\"cell\" style=\"animation-delay:{delay:.2}s\">");
        let stroke = if x.star { format!("stroke=\"{col}\" stroke-width=\"3\"") } else { format!("stroke=\"{}\" stroke-opacity=\".16\"", t.rule) };
        doc.raw(format!("<rect x=\"{tx}\" y=\"{ty}\" width=\"{tw}\" height=\"{th}\" rx=\"8\" fill=\"{}\" {stroke}/>", t.elevated));
        doc.raw(format!("<circle cx=\"{}\" cy=\"{}\" r=\"7\" fill=\"{col}\"/>", tx + 32.0, ty + 47.0));
        doc.text(tx + 52.0, ty + 58.0, &x.name, &Style::new(Font::SansBold, 34.0, t.ink));
        doc.text(tx + 24.0, ty + 96.0, &x.stack, &Style::new(Font::Mono, 18.0, t.faint).tracking(0.5));
        doc.raw("</g>");
    }
    let ny = top + rows as f32 * (th + gy) + 20.0;
    let last = doc.paragraph(M, ny, &p.structure_note, &Style::new(Font::SerifItalic, 36.0, t.ink).class("fade"), W - 2.0 * M, 44.0);
    doc.h = last + 48.0;
    doc.motion(&format!(
        ".cell{{animation:settle .7s {EASE} both;}}@keyframes settle{{from{{opacity:0;transform:translateY(-14px);}}}}\
         .bond{{animation:bond .9s ease-out both;}}@keyframes bond{{from{{stroke-opacity:0;}}}}\
         .fade{{animation:fade .8s ease-out 1.2s both;}}@keyframes fade{{from{{opacity:0;}}}}"
    ));
    doc.finish()
}

// ------------------------------------------------------------------ P3 spectrum

pub fn spectrum(fonts: &Fonts, s: &Stats, t: &Theme) -> String {
    let total: u64 = s.languages.iter().map(|(_, b)| b).sum();
    let top: Vec<(String, f32)> = s.languages.iter().take(5).map(|(n, b)| (n.clone(), *b as f32 / total as f32)).collect();
    let rest = 1.0 - top.iter().map(|(_, p)| p).sum::<f32>();
    let parts: Vec<(String, f32)> = top.into_iter().chain(std::iter::once(("Other".to_string(), rest))).collect();
    let desc = parts.iter().map(|(n, p)| format!("{n} {:.0}%", p * 100.0)).collect::<Vec<_>>().join(", ")
        + ". Bytes in my own repositories pushed to in the last 12 months.";
    let mut doc = Doc::new(fonts, W, 330.0, "Emission spectrum: languages", &desc);
    doc.canvas(t);
    label(&mut doc, M, 72.0, "EMISSION SPECTRUM  /  MY OWN REPOS, BYTES, LAST 12 MONTHS", t);

    let (bx, by, bw, bh) = (M, 100.0, W - 2.0 * M, 120.0);
    doc.raw(format!("<rect x=\"{bx}\" y=\"{by}\" width=\"{bw}\" height=\"{bh}\" rx=\"6\" fill=\"{}\"/>", t.band));
    let mut x = bx + 10.0;
    let inner = bw - 20.0;
    let mut k = 0usize;
    for (i, (_, p)) in parts.iter().enumerate() {
        let seg = inner * p;
        let lines = ((seg / 7.0).floor() as usize).max(1);
        for j in 0..lines {
            let lx = x + j as f32 * 7.0;
            // Brighter at the head of each segment, like a strong line in a spectrum.
            let o = if j == 0 { 1.0 } else { 0.55 + 0.35 * ((j as f32 * 1.7).sin().abs()) };
            let _ = write!(
                doc.body,
                "<rect class=\"ln\" x=\"{}\" y=\"{}\" width=\"3\" height=\"{}\" fill=\"{}\" fill-opacity=\"{o:.2}\" style=\"animation-delay:{:.2}s\"/>",
                num(lx),
                by + 14.0,
                bh - 28.0,
                EMISSION[i],
                0.2 + k as f32 * 0.006
            );
            k += 1;
        }
        x += seg;
    }
    let colours = [t.fe, t.alloy, t.si, t.ba, t.ink, t.faint];
    let legend = Style::new(Font::Mono, 22.0, t.ink);
    let labels: Vec<String> = parts.iter().map(|(n, p)| format!("{n} {:.0}%", p * 100.0)).collect();
    let used: f32 = labels.iter().map(|l| 24.0 + doc.measure(l, &legend)).sum();
    let gap = ((W - 2.0 * M - used) / (labels.len() as f32 - 1.0)).max(16.0);
    let mut lx = M;
    for (i, l) in labels.iter().enumerate() {
        doc.raw(format!("<rect x=\"{}\" y=\"254\" width=\"14\" height=\"14\" rx=\"3\" fill=\"{}\"/>", num(lx), colours[i]));
        lx += 24.0 + doc.text(lx + 24.0, 268.0, l, &legend) + gap;
    }
    if !s.refreshed.is_empty() {
        doc.text(W - M, 306.0, &format!("refreshed {}", s.refreshed), &Style::new(Font::Mono, 16.0, t.faint).anchor(Anchor::End));
    }
    doc.motion(&format!(
        ".ln{{transform-box:fill-box;transform-origin:50% 50%;animation:strike .5s {EASE} both;}}\
         @keyframes strike{{from{{opacity:0;transform:scaleY(1.6);}}}}"
    ));
    doc.finish()
}

// ------------------------------------------------------------------ P4 yield

pub fn yield_(fonts: &Fonts, p: &Profile, s: &Stats, t: &Theme) -> String {
    let rows = &s.releases;
    let desc = rows
        .iter()
        .map(|r| format!("{} {} released {}.", r.name, r.tag, r.date))
        .collect::<Vec<_>>()
        .join(" ")
        + &format!(" Currently forging: {}.", p.forging);
    let mut doc = Doc::new(fonts, W, 0.0, "Yield: recent releases", &desc);
    doc.canvas(t);
    label(&mut doc, M, 72.0, "YIELD  /  RECENT RELEASES", t);
    let top = 96.0;
    let rh = 62.0;
    let mono = |c: &'static str| Style::new(Font::Mono, 28.0, c);
    for (i, r) in rows.iter().enumerate() {
        let y = top + i as f32 * rh;
        doc.raw(format!("<rect x=\"{M}\" y=\"{y}\" width=\"{}\" height=\"1\" fill=\"{}\" fill-opacity=\".18\"/>", W - 2.0 * M, t.rule));
        let start = 0.2 + i as f32 * 0.35;
        let b = y + 42.0;
        doc.text(M, b, &r.date, &mono(t.faint).stagger("key", start, 0.012));
        doc.text(M + 260.0, b, &r.name.to_uppercase(), &Style::new(Font::MonoBold, 28.0, t.ink).stagger("key", start + 0.12, 0.012));
        doc.text(M + 560.0, b, &r.tag, &mono(t.ink).stagger("key", start + 0.2, 0.012));
        let c = p.release_repos.iter().find(|x| x.repo == r.repo).map(|x| t.group(&x.group)).unwrap_or(t.alloy);
        doc.text(W - M, b, "RELEASED", &Style::new(Font::Mono, 22.0, c).tracking(2.0).anchor(Anchor::End).stagger("key", start + 0.28, 0.012));
    }
    let y = top + rows.len() as f32 * rh + 24.0;
    doc.raw(format!(
        "<rect class=\"glow\" x=\"{M}\" y=\"{y}\" width=\"{}\" height=\"76\" rx=\"8\" fill=\"{}\" fill-opacity=\".14\" stroke=\"{}\" stroke-opacity=\".5\"/>",
        W - 2.0 * M, t.heat, t.heat
    ));
    doc.text(M + 28.0, y + 48.0, "CURRENTLY FORGING", &Style::new(Font::MonoBold, 20.0, t.fe).tracking(2.0));
    doc.text(M + 320.0, y + 50.0, &p.forging, &Style::new(Font::Sans, 30.0, t.ink));
    doc.h = y + 76.0 + 44.0;
    doc.motion(&format!(
        ".key{{animation:key .01s linear both;}}@keyframes key{{from{{opacity:0;}}}}\
         .glow{{animation:glow 1.6s ease-out 1.8s both;}}@keyframes glow{{from{{fill-opacity:.55;}}}}"
    ));
    doc.finish()
}

// ------------------------------------------------------------------ P5 surface

pub fn surface(fonts: &Fonts, s: &Stats, t: &Theme) -> Option<String> {
    let c = s.contributions.as_ref()?;
    if c.total == 0 {
        return None;
    }
    let share = c.private as f32 / c.total as f32;
    let pct = (share * 100.0).round() as u32;
    let sentence = format!(
        "{pct}% of my {} contributions in {} went to private repositories.",
        thousands(c.total),
        c.year
    );
    let mut doc = Doc::new(fonts, W, 380.0, "Surface", &format!("{sentence} The contribution graph below is only the surface."));
    doc.canvas(t);
    label(&mut doc, M, 72.0, "SURFACE  /  WHAT THE GRAPH BELOW CAN SEE", t);

    // Ingot cross-section: a trapezoid, polished above the line, crystalline below.
    let (x0, x1, y0, y1, inset) = (M, 560.0, 112.0, 330.0, 40.0);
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
    doc.text(x1 + 24.0, surface_y + 8.0, &format!("{}%", 100 - pct), &Style::new(Font::MonoBold, 20.0, t.ink));

    let tx = 640.0;
    let last = doc.paragraph(tx, 160.0, &sentence, &Style::new(Font::Serif, 48.0, t.ink).class("fade"), W - M - tx, 56.0);
    doc.text(tx, last + 56.0, "The graph below is only the surface.", &Style::new(Font::SerifItalic, 34.0, t.faint).class("fade"));
    doc.motion(&format!(
        ".line{{transform-box:fill-box;animation:sink 1s {EASE} .2s both;}}@keyframes sink{{from{{transform:translateY({}px);}}}}\
         .depth{{transform-box:fill-box;transform-origin:50% 0;animation:fill .8s {EASE} 1s both;}}@keyframes fill{{from{{transform:scaleY(0);}}}}\
         .fade{{animation:fade .8s ease-out 1.4s both;}}@keyframes fade{{from{{opacity:0;}}}}",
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
