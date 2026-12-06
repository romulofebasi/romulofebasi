//! Product seals from brand/seals, inlined into a panel.
//!
//! Each seal is a 48x48 SVG. Its ids are prefixed per use so several seals
//! (or the same seal twice) can share one document. Products without a seal
//! get a monogram in the same squircle shape.

use std::fmt::Write as _;
use std::path::Path;

use crate::svg::{Doc, Theme};
use crate::text::{Anchor, Font, Style, num};

/// Servo's idle loop, from Eved's own `servo.css` (servoLook and servoBlink).
const IDLE: &str = ".look{transform-box:fill-box;transform-origin:center;animation:look 7s ease-in-out 1s infinite;}\
@keyframes look{0%,28%{transform:translateX(0);}32%,48%{transform:translateX(-1.4px);}52%,68%{transform:translateX(0);}72%,88%{transform:translateX(1.4px);}92%,100%{transform:translateX(0);}}\
.blink{transform-box:fill-box;transform-origin:center;animation:blink 4.5s 1s infinite;}\
@keyframes blink{0%,90%,100%{transform:scaleY(1);}95%{transform:scaleY(.12);}}";

/// Draws the seal `name` with its top-left corner at (x, y), `size` pixels wide.
pub fn draw(doc: &mut Doc, root: &Path, name: &str, x: f32, y: f32, size: f32, class: &str) {
    let path = root.join("brand/seals").join(format!("{name}.svg"));
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let open = src.find('>').expect("seal has an <svg> tag") + 1;
    let close = src.rfind("</svg>").expect("seal closes its <svg>");
    let mut inner = src[open..close].to_string();
    let prefix = format!("{name}{}", doc.next_id());
    let ids: Vec<String> = src
        .match_indices(" id=\"")
        .map(|(i, m)| {
            let rest = &src[i + m.len()..];
            rest[..rest.find('"').unwrap()].to_string()
        })
        .collect();
    for id in ids {
        inner = inner
            .replace(&format!("id=\"{id}\""), &format!("id=\"{prefix}-{id}\""))
            .replace(&format!("url(#{id})"), &format!("url(#{prefix}-{id})"))
            .replace(&format!("href=\"#{id}\""), &format!("href=\"#{prefix}-{id}\""));
    }
    if name == "eved" {
        // Servo, Eved's mascot, keeps its idle loop: a glance left and right, and a blink.
        inner = inner.replacen("<g fill=\"#FFC56B\">", "<g class=\"look\"><g class=\"blink\" fill=\"#FFC56B\">", 1).replacen(
            "<circle cx=\"29.5\" cy=\"24\" r=\"3\"></circle></g>",
            "<circle cx=\"29.5\" cy=\"24\" r=\"3\"></circle></g></g>",
            1,
        );
        doc.motion(IDLE);
    }
    let s = size / 48.0;
    let _ = write!(
        doc.body,
        "<g class=\"{class}\"><g transform=\"translate({} {}) scale({})\">{inner}</g></g>",
        num(x),
        num(y),
        s
    );
}

/// A monogram in the seals' squircle, for products without a seal.
pub fn monogram(doc: &mut Doc, t: &Theme, symbol: &str, x: f32, y: f32, size: f32, class: &str) {
    let s = size / 48.0;
    let _ = write!(
        doc.body,
        "<g class=\"{class}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\".25\"/></g>",
        num(x + 3.0 * s),
        num(y + 3.0 * s),
        num(42.0 * s),
        num(42.0 * s),
        num(11.0 * s),
        t.elevated,
        t.rule
    );
    doc.text(
        x + size / 2.0,
        y + size * 0.66,
        symbol,
        &Style::new(Font::Serif, size * 0.5, t.ink).anchor(Anchor::Middle).class(class),
    );
}
