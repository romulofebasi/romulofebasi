"""Build the profile SVGs and refresh the README's generated blocks.

Every image is written into assets/ and embedded with a relative path, so the
profile never depends on a third-party image host. Fonts are subset to the
glyphs each file uses and embedded as data URIs, because GitHub renders SVGs
inside <img>, where external fonts and scripts are blocked.

Usage:
    python src/build.py               # SVGs from src/data.json + cached stats
    GH_TOKEN=... python src/build.py --refresh   # also refetch languages and releases
"""

from __future__ import annotations

import base64
import datetime as dt
import html
import io
import json
import os
import re
import sys
import urllib.request
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "src"
ASSETS = ROOT / "assets"
FONTS = SRC / "fonts"
USER = "romulofebasi"
PUBLIC_RELEASE_REPOS = ["ingot", "synapse-releases"]

THEMES = {
    "light": {
        "canvas": "#efebe0", "elevated": "#fbf8f1", "ink": "#1a1712",
        "faint": "#5f5b54", "rule": "#1a1712", "grid": 0.07,
        "fe": "#9a5c00", "ba": "#0a7a52", "si": "#0a7682", "alloy": "#6a3fd0",
    },
    "dark": {
        "canvas": "#0a0a0a", "elevated": "#141418", "ink": "#f4f1ea",
        "faint": "#8a8f99", "rule": "#ffffff", "grid": 0.06,
        "fe": "#f2a23b", "ba": "#34e0a1", "si": "#38e0e0", "alloy": "#8b5cf6",
    },
}

FONT_FILES = {
    "serif": "InstrumentSerif-Regular.ttf",
    "serif-italic": "InstrumentSerif-Italic.ttf",
    "sans": "DMSans-Variable.ttf",
    "mono": "JetBrainsMono-Variable.ttf",
}
FONT_STACKS = {
    "serif": "'RF Serif', 'Instrument Serif', Georgia, serif",
    "serif-italic": "'RF Serif Italic', 'Instrument Serif', Georgia, serif",
    "sans": "'RF Sans', 'DM Sans', -apple-system, 'Segoe UI', sans-serif",
    "mono": "'RF Mono', 'JetBrains Mono', ui-monospace, Menlo, monospace",
}
FONT_FAMILIES = {"serif": "RF Serif", "serif-italic": "RF Serif Italic", "sans": "RF Sans", "mono": "RF Mono"}


def esc(text: str) -> str:
    return html.escape(text, quote=True)


class Svg:
    """Collects elements and the glyphs each font needs."""

    def __init__(self, width: int, height: int, title: str, desc: str):
        self.width, self.height = width, height
        self.title, self.desc = title, desc
        self.parts: list[str] = []
        self.glyphs: dict[str, set[str]] = {k: set() for k in FONT_FILES}

    def add(self, fragment: str) -> None:
        self.parts.append(fragment)

    def text(self, x, y, s, font, size, fill, extra="", weight=None, spacing=None, anchor=None):
        self.glyphs[font].update(s)
        attrs = [f'x="{x}"', f'y="{y}"', f'class="f-{font}"', f'font-size="{size}"', f'fill="{fill}"']
        if weight:
            attrs.append(f'font-weight="{weight}"')
        if spacing is not None:
            attrs.append(f'letter-spacing="{spacing}"')
        if anchor:
            attrs.append(f'text-anchor="{anchor}"')
        if extra:
            attrs.append(extra)
        self.add(f"<text {' '.join(attrs)}>{esc(s)}</text>")

    def font_css(self) -> str:
        rules = []
        for key, chars in self.glyphs.items():
            if not chars:
                continue
            data = subset_font(FONTS / FONT_FILES[key], chars)
            rules.append(
                f"@font-face{{font-family:'{FONT_FAMILIES[key]}';"
                f"src:url(data:font/woff2;base64,{data}) format('woff2');"
                f"font-weight:100 900;}}"
                f".f-{key}{{font-family:{FONT_STACKS[key]};}}"
            )
        return "".join(rules)

    def render(self, css: str) -> str:
        return (
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.width}" height="{self.height}" '
            f'viewBox="0 0 {self.width} {self.height}" role="img" aria-labelledby="t d">'
            f'<title id="t">{esc(self.title)}</title><desc id="d">{esc(self.desc)}</desc>'
            f"<style>{self.font_css()}{css}"
            "@media (prefers-reduced-motion: reduce){*{animation:none!important;}}</style>"  # resting state is the visible one
            + "".join(self.parts)
            + "</svg>\n"
        )


_font_cache: dict[tuple[str, str], str] = {}


def subset_font(path: Path, chars: set[str]) -> str:
    text = "".join(sorted(chars | {" "}))
    key = (str(path), text)
    if key not in _font_cache:
        font = TTFont(path)
        options = subset.Options()
        options.flavor = "woff2"
        options.layout_features = ["kern", "liga"]
        options.name_IDs = [0, 1, 2, 13, 14]  # keep copyright and licence records
        options.notdef_outline = True
        sub = subset.Subsetter(options)
        sub.populate(text=text)
        sub.subset(font)
        buf = io.BytesIO()
        font.flavor = "woff2"
        font.save(buf)
        _font_cache[key] = base64.b64encode(buf.getvalue()).decode()
    return _font_cache[key]


def grid(svg: Svg, t: dict, step: int = 32) -> None:
    svg.add(
        f'<defs><pattern id="g" width="{step}" height="{step}" patternUnits="userSpaceOnUse">'
        f'<path d="M {step} 0 L 0 0 0 {step}" fill="none" stroke="{t["rule"]}" '
        f'stroke-opacity="{t["grid"]}" stroke-width="1"/></pattern></defs>'
        f'<rect width="100%" height="100%" rx="14" fill="{t["canvas"]}"/>'
        f'<rect width="100%" height="100%" rx="14" fill="url(#g)"/>'
    )


# ---------------------------------------------------------------- hero


def hero(data: dict, t: dict, theme: str) -> str:
    svg = Svg(
        1280, 460,
        f"{data['name']}, software engineer and founder of Febasi",
        f"{data['headline'][0]} {data['headline'][1]} " + " ".join(data["lede"]),
    )
    grid(svg, t)

    # Element tile.
    x, y, s = 64, 70, 300
    svg.add(
        f'<rect x="{x}" y="{y}" width="{s}" height="{s}" rx="6" fill="{t["elevated"]}" '
        f'stroke="{t["alloy"]}" stroke-width="2" class="tile"/>'
    )
    svg.text(x + 22, y + 42, str(data["since"]), "mono", 20, t["faint"])
    svg.text(x + s - 22, y + 42, "EST.", "mono", 16, t["faint"], anchor="end", spacing=1)
    svg.text(x + s / 2, y + 196, data["symbol"], "serif", 150, t["ink"], anchor="middle")
    svg.text(x + s / 2, y + 240, data["name"], "sans", 24, t["ink"], anchor="middle", weight=500)
    dots = [("fe", "Fe"), ("ba", "Ba"), ("si", "Si")]
    for i, (k, sym) in enumerate(dots):
        cx = x + s / 2 - 64 + i * 64
        svg.add(f'<circle cx="{cx - 16}" cy="{y + 271}" r="4" fill="{t[k]}" class="p p{i}"/>')
        svg.text(cx - 6, y + 277, sym, "mono", 16, t["faint"])

    # Copy column.
    cx = 430
    svg.text(cx, 104, f"FEBASI  /  {data['place']}", "mono", 17, t["faint"], spacing=1.5)
    svg.text(cx, 178, data["headline"][0], "serif", 62, t["ink"])
    svg.text(cx, 244, data["headline"][1], "serif-italic", 62, t["ink"])
    for i, line in enumerate(data["lede"]):
        svg.text(cx, 302 + i * 32, line, "sans", 24, t["faint"])
    svg.add(
        f'<rect x="{cx}" y="398" width="12" height="2" fill="{t["alloy"]}" class="cursor"/>'
    )
    svg.text(cx + 22, 404, data["site"], "mono", 16, t["faint"], spacing=1)

    css = (
        ".tile{stroke-dasharray:1200;stroke-dashoffset:0;animation:draw 2.4s ease-out .2s backwards;}"
        "@keyframes draw{from{stroke-dashoffset:1200;}}"
        ".p{animation:pulse 3.6s ease-in-out infinite;transform-box:fill-box;transform-origin:center;}"
        ".p1{animation-delay:1.2s;}.p2{animation-delay:2.4s;}"
        "@keyframes pulse{0%,70%,100%{opacity:1;transform:scale(1);}35%{opacity:.35;transform:scale(1.6);}}"
        ".cursor{animation:blink 1.1s steps(1) infinite;}@keyframes blink{50%{opacity:0;}}"
    )
    return svg.render(css)


# ---------------------------------------------------------------- periodic table


def table(data: dict, t: dict, theme: str) -> str:
    cols, tw, th, gap = 3, 320, 176, 18
    left, top = 220, 60
    height = top + 3 * th + 2 * gap + 28
    svg = Svg(
        1280, height,
        "A periodic table of things I build",
        "; ".join(f"{e['name']}: {e['line']} ({e['status'].lower()})" for e in data["elements"]),  # full list for screen readers
    )
    grid(svg, t)
    svg.text(64, 44, "PERIODIC TABLE OF WORK", "mono", 16, t["faint"], spacing=2)

    for gi, g in enumerate(data["groups"]):
        gy = top + gi * (th + gap)
        color = t[g["key"]]
        svg.add(f'<rect x="64" y="{gy}" width="3" height="{th}" fill="{color}"/>')
        svg.text(82, gy + 46, g["symbol"], "serif-italic", 44, color)
        words = g["label"].split(" ")
        lines = [" ".join(words[: max(1, len(words) // 2)]), " ".join(words[max(1, len(words) // 2):])]
        for li, ln in enumerate(l for l in lines if l):
            svg.text(82, gy + 86 + li * 18, ln, "mono", 12, t["faint"], spacing=0.6)

        row = [e for e in data["elements"] if e["group"] == g["key"]]
        for ci, e in enumerate(row[:cols]):
            ex = left + ci * (tw + gap)
            delay = 0.15 * (gi * cols + ci)
            svg.add(f'<g class="el" style="animation-delay:{delay:.2f}s">')
            public = e["status"].startswith("PUBLIC") or e["status"] == "OPEN SOURCE"
            svg.add(
                f'<rect x="{ex}" y="{gy}" width="{tw}" height="{th}" rx="6" fill="{t["elevated"]}" '
                + (f'stroke="{color}" stroke-width="2"/>' if public else f'stroke="{t["rule"]}" stroke-opacity=".14"/>')
                + f'<rect x="{ex}" y="{gy}" width="{tw}" height="4" fill="{color}"/>'
            )
            svg.text(ex + 18, gy + 34, f"{e['n']:02d}", "mono", 15, t["faint"])
            status = e["status"] + (" \u2197" if public else "")
            svg.text(ex + tw - 18, gy + 34, status, "mono", 13, color if public else t["faint"], anchor="end", spacing=1, weight=600 if public else None)
            svg.text(ex + 18, gy + 104, e["symbol"], "serif", 60, t["ink"])
            svg.text(ex + 100, gy + 82, e["name"], "sans", 24, t["ink"], weight=600)
            svg.text(ex + 100, gy + 106, e["stack"], "mono", 12.5, t["faint"], spacing=0.6)
            svg.text(ex + 18, gy + 152, e["line"], "sans", 19, t["ink"])
            svg.add("</g>")

    css = (
        ".el{animation:in .7s ease-out backwards;}"
        "@keyframes in{from{opacity:0;transform:translateY(6px);}}"
    )
    return svg.render(css)


# ---------------------------------------------------------------- composition bar


def composition(langs: list[list], t: dict, theme: str) -> str:
    total = sum(v for _, v in langs)
    top = langs[:5]
    rest = total - sum(v for _, v in top)
    parts = [(n, v / total) for n, v in top] + [("Other", rest / total)]
    palette = [t["fe"], t["alloy"], t["si"], t["ba"], t["ink"], t["faint"]]
    svg = Svg(
        1280, 160,
        "Composition by language",
        ", ".join(f"{n} {p * 100:.0f}%" for n, p in parts) + ". Bytes in my own repositories pushed to in the last 12 months.",
    )
    grid(svg, t)
    svg.text(64, 44, "COMPOSITION  /  REPOS I PUSHED TO IN THE LAST 12 MONTHS", "mono", 16, t["faint"], spacing=1.5)
    x, w = 64, 1152
    for i, (name, p) in enumerate(parts):
        pw = max(w * p, 2)
        svg.add(
            f'<rect x="{x:.1f}" y="64" width="{pw - 3:.1f}" height="14" rx="2" fill="{palette[i]}" '
            f'class="seg" style="animation-delay:{0.12 * i:.2f}s"/>'
        )
        x += pw
    for i, (name, p) in enumerate(parts):
        lx = 64 + i * 192
        svg.add(f'<rect x="{lx}" y="98" width="10" height="10" rx="2" fill="{palette[i]}"/>')
        svg.text(lx + 18, 109, f"{name} {p * 100:.0f}%", "mono", 16, t["ink"])
    svg.text(1216, 140, f"refreshed {dt.date.today():%Y-%m}", "mono", 13, t["faint"], anchor="end")
    css = (
        ".seg{transform-box:fill-box;transform-origin:left;"
        "animation:grow .9s cubic-bezier(.2,.7,.2,1) backwards;}@keyframes grow{from{transform:scaleX(0);}}"
    )
    return svg.render(css)


# ---------------------------------------------------------------- data refresh


def gh(path: str) -> object:
    req = urllib.request.Request(f"https://api.github.com/{path}")
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    if token:
        req.add_header("Authorization", f"Bearer {token}")
    req.add_header("Accept", "application/vnd.github+json")
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def gh_graphql(query: str) -> dict:
    req = urllib.request.Request("https://api.github.com/graphql", data=json.dumps({"query": query}).encode())
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    if token:
        req.add_header("Authorization", f"Bearer {token}")
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def refresh(stats: dict, exclude: set[str]) -> dict:
    # Languages only count when the token sees private repos too; otherwise keep the cache.
    repos = []
    page = 1
    try:
        while True:
            batch = gh(f"user/repos?affiliation=owner&per_page=100&page={page}")
            if not batch:
                break
            repos += batch
            page += 1
    except Exception as exc:  # the Actions token cannot list a user's repos
        print(f"languages: keeping cache ({exc})")
    cutoff = (dt.datetime.now(dt.timezone.utc) - dt.timedelta(days=365)).isoformat()
    owned = [r for r in repos if not r["fork"] and r["pushed_at"] >= cutoff[:19]
             and r["name"] not in exclude]
    if any(r["private"] for r in owned):
        counts: dict[str, int] = {}
        for r in owned:
            for k, v in gh(f"repos/{r['full_name']}/languages").items():
                counts[k] = counts.get(k, 0) + v
        stats["languages"] = sorted(([k, v] for k, v in counts.items()), key=lambda kv: -kv[1])
    releases = []
    for name in PUBLIC_RELEASE_REPOS:
        for rel in gh(f"repos/{USER}/{name}/releases?per_page=10")[:2]:
            if rel["draft"] or rel["prerelease"]:
                continue
            releases.append({
                "repo": name, "tag": rel["tag_name"], "url": rel["html_url"],
                "date": rel["published_at"][:10],
            })
    try:
        year = dt.date.today().year
        q = ('{user(login:"%s"){contributionsCollection(from:"%d-01-01T00:00:00Z"){'
             'restrictedContributionsCount contributionCalendar{totalContributions}}}}' % (USER, year))
        c = gh_graphql(q)["data"]["user"]["contributionsCollection"]
        stats["contributions"] = {"year": year, "total": c["contributionCalendar"]["totalContributions"],
                                  "private": c["restrictedContributionsCount"]}
    except Exception as exc:
        print(f"contributions: keeping cache ({exc})")
    stats["releases"] = sorted(releases, key=lambda r: r["date"], reverse=True)[:4]
    return stats


def replace_block(text: str, name: str, body: str) -> str:
    pattern = rf"<!-- {name}:start -->.*?<!-- {name}:end -->"
    return re.sub(pattern, lambda _: f"<!-- {name}:start -->\n{body}\n<!-- {name}:end -->", text, flags=re.S)


def readme_block(stats: dict) -> None:
    path = ROOT / "README.md"
    text = path.read_text()
    names = {"ingot": "Ingot", "synapse-releases": "Synapse"}
    lines = [
        f"- `{r['date']}` [{names.get(r['repo'], r['repo'])} {r['tag']}]({r['url']})"
        for r in stats.get("releases", [])
    ]
    text = replace_block(text, "releases", "\n".join(lines))
    c = stats.get("contributions")
    if c and c["total"]:
        share = c["private"] / c["total"]
        line = (f"{c['private']:,} of my {c['total']:,} contributions in {c['year']} went to private repositories "
                f"({share:.0%}). The graph below is the visible part of the work.")
        text = replace_block(text, "surface", line)
    path.write_text(text)


def main() -> None:
    data = json.loads((SRC / "data.json").read_text())
    stats_path = SRC / "stats.json"
    stats = json.loads(stats_path.read_text()) if stats_path.exists() else {}
    if "--refresh" in sys.argv:
        stats = refresh(stats, set(data.get("exclude_from_languages", [])))
        stats_path.write_text(json.dumps(stats, indent=2, ensure_ascii=False) + "\n")
    ASSETS.mkdir(exist_ok=True)
    for theme, t in THEMES.items():
        (ASSETS / f"hero-{theme}.svg").write_text(hero(data, t, theme))
        (ASSETS / f"table-{theme}.svg").write_text(table(data, t, theme))
        if stats.get("languages"):
            (ASSETS / f"composition-{theme}.svg").write_text(composition(stats["languages"], t, theme))
    if stats.get("releases"):
        readme_block(stats)
    for p in sorted(ASSETS.glob("*.svg")):
        print(f"{p.relative_to(ROOT)}  {p.stat().st_size / 1024:.0f} KiB")


if __name__ == "__main__":
    main()
