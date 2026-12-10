#!/usr/bin/env python3
"""Deterministic brand SVG, social preview PNG, icon PNG, and real-output demo GIF generator for almanac."""

from __future__ import annotations

import argparse
import json
import shutil
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
DOCS_ASSETS = REPO_ROOT / "docs" / "assets"
VERSION = "0.1.0"
VERSION_TAG = f"v{VERSION}"

THEMES = {
    "dark": {
        "bg0": "#0b101b",
        "bg1": "#0f172a",
        "bg2": "#0b1120",
        "surface": "#151f32",
        "surface2": "#131c2e",
        "frame": "#243247",
        "stroke": "#334155",
        "title": "#f8fafc",
        "head": "#e2e8f0",
        "body": "#cbd5e1",
        "muted": "#94a3b8",
        "accent": "#38bdf8",
        "accent2": "#818cf8",
        "blue_bg": "#0d2538",
        "blue_ink": "#7dd3fc",
        "teal_bg": "#112625",
        "teal_ink": "#5eead4",
        "green_bg": "#0c291a",
        "green_ink": "#86efac",
        "red_bg": "#311217",
        "red_ink": "#fca5a5",
        "purple_bg": "#1e1538",
        "purple_ink": "#ddd6fe",
        "amber_bg": "#2a2009",
        "amber_ink": "#fde68a",
    },
    "light": {
        "bg0": "#f8fafc",
        "bg1": "#f1f5f9",
        "bg2": "#e2e8f0",
        "surface": "#ffffff",
        "surface2": "#f1f5f9",
        "frame": "#cbd5e1",
        "stroke": "#cbd5e1",
        "title": "#0f172a",
        "head": "#1e293b",
        "body": "#334155",
        "muted": "#475569",
        "accent": "#0284c7",
        "accent2": "#4f46e5",
        "blue_bg": "#f0f9ff",
        "blue_ink": "#0369a1",
        "teal_bg": "#f0fdfa",
        "teal_ink": "#0f766e",
        "green_bg": "#f0fdf4",
        "green_ink": "#15803d",
        "red_bg": "#fef2f2",
        "red_ink": "#b91c1c",
        "purple_bg": "#f5f3ff",
        "purple_ink": "#6d28d9",
        "amber_bg": "#fffbeb",
        "amber_ink": "#b45309",
    },
}

FONT_SANS = 'ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif'
FONT_MONO = 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace'


def glyph_paths(accent: str, accent2: str, ox: int = 0, oy: int = 0) -> str:
    cx = ox + 42
    cy = oy + 42
    return (
        f'<circle cx="{cx}" cy="{cy}" r="22" fill="none" stroke="{accent}" stroke-width="2.6"/>'
        f'<circle cx="{cx}" cy="{cy}" r="11" fill="none" stroke="{accent2}" stroke-width="2.2" stroke-dasharray="4 3"/>'
        f'<line x1="{cx}" y1="{oy + 14}" x2="{cx}" y2="{oy + 70}" stroke="{accent}" stroke-width="2.6" stroke-linecap="round"/>'
        f'<line x1="{ox + 16}" y1="{cy}" x2="{ox + 68}" y2="{cy}" stroke="{accent2}" stroke-width="2" stroke-linecap="round"/>'
        f'<circle cx="{cx}" cy="{cy}" r="4" fill="{accent}"/>'
    )


def render_icon_svg() -> str:
    p = THEMES["dark"]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 84 84" width="512" height="512" role="img" aria-label="almanac icon">
  <defs>
    <linearGradient id="alm-icon-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="100%" stop-color="{p['bg1']}"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="80" height="80" rx="18" fill="url(#alm-icon-bg)" stroke="{p['accent']}" stroke-width="2.4"/>
  {glyph_paths(p['accent'], p['accent2'], 0, 0)}
</svg>
"""


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 168" width="960" height="168" role="img" aria-label="almanac {VERSION_TAG} brand lockup">
  <defs>
    <linearGradient id="alm-lk-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <linearGradient id="alm-lk-acc-{mode}" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{p['accent']}"/>
      <stop offset="100%" stop-color="{p['accent2']}"/>
    </linearGradient>
    <pattern id="alm-lk-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#alm-lk-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#alm-lk-grid-{mode})"/>
  <path d="M 24 4.75 L 936 4.75" stroke="url(#alm-lk-acc-{mode})" stroke-width="2.5" stroke-linecap="round"/>

  <rect x="34" y="42" width="84" height="84" rx="20" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="2"/>
  {glyph_paths(p['accent'], p['accent2'], 34, 42)}

  <text x="142" y="82" font-family='{FONT_SANS}' font-size="44" font-weight="800" fill="{p['title']}" letter-spacing="-1.2">almanac</text>
  <rect x="334" y="53" width="76" height="26" rx="13" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="372" y="70" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['blue_ink']}">{VERSION_TAG}</text>

  <text x="142" y="116" font-family='{FONT_SANS}' font-size="17" font-weight="500" fill="{p['muted']}">Drift gate for agent discovery catalogs (ARD, MCP, OpenAPI, A2A).</text>

  <rect x="650" y="42" width="276" height="32" rx="10" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1"/>
  <text x="788" y="62" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['green_ink']}">42 us 3-way check | 1.3 us JCS</text>
  <rect x="650" y="88" width="276" height="32" rx="10" fill="{p['teal_bg']}" stroke="{p['teal_ink']}" stroke-width="1"/>
  <text x="788" y="108" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['teal_ink']}">Dual-path | Deterministic CI gate</text>
</svg>
"""


def render_hero_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 360" width="1200" height="360" role="img" aria-label="almanac {VERSION_TAG} overview hero">
  <defs>
    <linearGradient id="alm-hero-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <linearGradient id="alm-hero-acc-{mode}" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{p['accent']}"/>
      <stop offset="100%" stop-color="{p['accent2']}"/>
    </linearGradient>
    <pattern id="alm-hero-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="352" rx="20" fill="url(#alm-hero-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="352" rx="20" fill="url(#alm-hero-grid-{mode})"/>
  <path d="M 28 4.75 L 1172 4.75" stroke="url(#alm-hero-acc-{mode})" stroke-width="3" stroke-linecap="round"/>

  <rect x="42" y="44" width="84" height="84" rx="20" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="2"/>
  {glyph_paths(p['accent'], p['accent2'], 42, 44)}

  <text x="148" y="84" font-family='{FONT_SANS}' font-size="46" font-weight="800" fill="{p['title']}" letter-spacing="-1.2">almanac</text>
  <rect x="348" y="54" width="78" height="28" rx="14" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="387" y="72" text-anchor="middle" font-family='{FONT_MONO}' font-size="13.5" font-weight="700" fill="{p['blue_ink']}">{VERSION_TAG}</text>

  <text x="148" y="118" font-family='{FONT_SANS}' font-size="19" font-weight="600" fill="{p['head']}">Drift gate for agent discovery catalogs (ARD, MCP, OpenAPI, A2A, skills).</text>
  <text x="42" y="164" font-family='{FONT_SANS}' font-size="15.5" fill="{p['muted']}">Keep /.well-known/ard.json, /.well-known/ai-catalog.json, baseline.json, and live endpoints in lockstep.</text>

  <rect x="42" y="196" width="352" height="122" rx="14" fill="{p['surface']}" stroke="{p['green_ink']}" stroke-width="1.4"/>
  <rect x="58" y="212" width="126" height="24" rx="7" fill="{p['green_bg']}"/>
  <text x="121" y="228" text-anchor="middle" font-family='{FONT_MONO}' font-size="11.5" font-weight="700" fill="{p['green_ink']}">PASS  EXIT 0</text>
  <text x="58" y="260" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['head']}">almanac check --site .</text>
  <text x="58" y="284" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">Catalog, baseline, and server agree</text>
  <text x="58" y="304" font-family='{FONT_MONO}' font-size="11.5" fill="{p['green_ink']}">42 us deterministic 3-way check</text>

  <rect x="424" y="196" width="352" height="122" rx="14" fill="{p['surface']}" stroke="{p['red_ink']}" stroke-width="1.4"/>
  <rect x="440" y="212" width="150" height="24" rx="7" fill="{p['red_bg']}"/>
  <text x="515" y="228" text-anchor="middle" font-family='{FONT_MONO}' font-size="11.5" font-weight="700" fill="{p['red_ink']}">CRITICAL  EXIT 1</text>
  <text x="440" y="260" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['head']}">tool renamed in source</text>
  <text x="440" y="284" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">announced-tool-missing + unannounced</text>
  <text x="440" y="304" font-family='{FONT_MONO}' font-size="11.5" fill="{p['red_ink']}">60+ named drift &amp; trust findings</text>

  <rect x="806" y="196" width="352" height="122" rx="14" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.4"/>
  <rect x="822" y="212" width="154" height="24" rx="7" fill="{p['blue_bg']}"/>
  <text x="899" y="228" text-anchor="middle" font-family='{FONT_MONO}' font-size="11.5" font-weight="700" fill="{p['blue_ink']}">MIGRATE &amp; VERIFY</text>
  <text x="822" y="260" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['head']}">cargo install almanac-cli</text>
  <text x="822" y="284" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">Dual-path, ES256 JWS, WASM Drift Lab</text>
  <text x="822" y="304" font-family='{FONT_MONO}' font-size="11.5" fill="{p['blue_ink']}">Composite Action + SARIF + MCP</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    stages = [
        ("1. PUBLISHED (P)", "ard.json + ai-catalog", "Dual-path bytes", p["blue_bg"], p["blue_ink"], p["accent"]),
        ("2. BASELINE (B)", "baseline.json lockfile", "Hashes + provenance", p["teal_bg"], p["teal_ink"], p["teal_ink"]),
        ("3. SURFACE (L)", "Live MCP / Card / Repo", "HTTP, stdio, or card", p["purple_bg"], p["purple_ink"], p["accent2"]),
        ("4. DRIFT ENGINE", "60+ pure rules in Rust", "Sorted &amp; deterministic", p["amber_bg"], p["amber_ink"], p["amber_ink"]),
        ("5. CI GATE", "json | text | sarif | gh", "Exit 0 / 1 / 2", p["green_bg"], p["green_ink"], p["green_ink"]),
    ]
    cards = []
    for idx, (title, sub, metric, bg, ink, border) in enumerate(stages):
        x = 32 + idx * 230
        cards.append(
            f'  <rect x="{x}" y="94" width="210" height="214" rx="14" fill="{p["surface"]}" stroke="{border}" stroke-width="1.4"/>\n'
            f'  <rect x="{x + 14}" y="112" width="182" height="30" rx="8" fill="{bg}"/>\n'
            f'  <text x="{x + 105}" y="131" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="12" font-weight="700" fill="{ink}">{title}</text>\n'
            f'  <text x="{x + 105}" y="178" text-anchor="middle" font-family=\'{FONT_SANS}\' font-size="14" font-weight="600" fill="{p["head"]}">{sub}</text>\n'
            f'  <rect x="{x + 22}" y="246" width="166" height="34" rx="17" fill="{p["surface2"]}" stroke="{p["stroke"]}" stroke-width="1"/>\n'
            f'  <text x="{x + 105}" y="267" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="12" font-weight="600" fill="{p["body"]}">{metric}</text>'
        )
        if idx < 4:
            ax1 = x + 212
            ax2 = x + 228
            cards.append(
                f'  <line x1="{ax1}" y1="201" x2="{ax2}" y2="201" stroke="{p["accent"]}" stroke-width="2" stroke-linecap="round"/>'
            )
    body = "\n".join(cards)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 350" width="1200" height="350" role="img" aria-label="almanac three-way drift gate pipeline">
  <defs>
    <linearGradient id="alm-hw-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="alm-hw-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="342" rx="18" fill="url(#alm-hw-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="342" rx="18" fill="url(#alm-hw-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">How Almanac Gates Agent Discovery Drift (P x B x L)</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">One pure core compares published catalog, baseline lockfile, and live or declared surface in 42 us.</text>
{body}
</svg>
"""


def render_dual_path_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 330" width="1200" height="330" role="img" aria-label="almanac dual-path and SEP-2127 contract">
  <defs>
    <linearGradient id="alm-dp-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="alm-dp-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="322" rx="18" fill="url(#alm-dp-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="322" rx="18" fill="url(#alm-dp-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">One Internal Model, Every Discovery Reader Reached</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Single canonical generation run emits both ARD and legacy paths plus SEP-2127 server cards and SHA-256 bindings.</text>

  <rect x="34" y="96" width="356" height="196" rx="14" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.4"/>
  <rect x="52" y="114" width="320" height="28" rx="8" fill="{p['blue_bg']}"/>
  <text x="212" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['blue_ink']}">PRECEDENCE-ORDERED INPUTS</text>
  <text x="52" y="172" font-family='{FONT_SANS}' font-size="14" font-weight="600" fill="{p['head']}">Live facts beat declared &amp; config</text>
  <text x="52" y="198" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">1. Live MCP (2026-07-28 / 2025)</text>
  <text x="52" y="220" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">2. SEP-2127 Card | OpenAPI | A2A</text>
  <text x="52" y="242" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">3. SKILL.md frontmatter + hash</text>
  <text x="52" y="268" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">almanac.toml suppresses, never invents</text>

  <rect x="422" y="96" width="356" height="196" rx="14" fill="{p['surface']}" stroke="{p['teal_ink']}" stroke-width="1.4"/>
  <rect x="440" y="114" width="320" height="28" rx="8" fill="{p['teal_bg']}"/>
  <text x="600" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['teal_ink']}">DUAL-PATH CATALOG PAIR</text>
  <text x="440" y="172" font-family='{FONT_SANS}' font-size="14" font-weight="600" fill="{p['head']}">Byte-identical entries &amp; host</text>
  <text x="440" y="200" font-family='{FONT_MONO}' font-size="12" fill="{p['green_ink']}">/.well-known/ard.json (ARD v0.91)</text>
  <text x="440" y="224" font-family='{FONT_MONO}' font-size="12" fill="{p['blue_ink']}">/.well-known/ai-catalog.json</text>
  <text x="440" y="248" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">&lt;endpoint&gt;/server-card + well-known</text>
  <text x="440" y="272" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">CRITICAL path-divergence if split</text>

  <rect x="810" y="96" width="356" height="196" rx="14" fill="{p['surface']}" stroke="{p['purple_ink']}" stroke-width="1.4"/>
  <rect x="828" y="114" width="320" height="28" rx="8" fill="{p['purple_bg']}"/>
  <text x="988" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['purple_ink']}">LOCKFILE BASELINE &amp; DIGESTS</text>
  <text x="828" y="172" font-family='{FONT_SANS}' font-size="14" font-weight="600" fill="{p['head']}">Committed beside the catalog</text>
  <text x="828" y="200" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">baseline.json records surface state</text>
  <text x="828" y="224" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">sha256: digests bind url entries</text>
  <text x="828" y="248" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">agents.json cross-checked at MINOR</text>
  <text x="828" y="272" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">migrate verifies before emitting pair</text>
</svg>
"""


def render_auth_and_trust_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 330" width="1200" height="330" role="img" aria-label="almanac OAuth and trust verification">
  <defs>
    <linearGradient id="alm-at-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="alm-at-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="322" rx="18" fill="url(#alm-at-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="322" rx="18" fill="url(#alm-at-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">Protected OAuth Surfaces &amp; ES256 Trust Manifest Verification</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Never fakes a live pass on a 401 endpoint and verifies RFC 8785 JCS + ES256 envelopes natively or in WASM.</text>

  <rect x="34" y="96" width="554" height="196" rx="14" fill="{p['surface']}" stroke="{p['amber_ink']}" stroke-width="1.4"/>
  <rect x="52" y="114" width="518" height="28" rx="8" fill="{p['amber_bg']}"/>
  <text x="311" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber_ink']}">AUTHENTICATED MCP LADDER (HTTP 401)</text>
  <text x="52" y="170" font-family='{FONT_MONO}' font-size="12.5" fill="{p['green_ink']}">ALMANAC_TOKEN set  -&gt; retries MCP endpoint only, full live walk</text>
  <text x="52" y="196" font-family='{FONT_MONO}' font-size="12.5" fill="{p['amber_ink']}">No token / refused -&gt; honest "declared-evidence-only" report</text>
  <text x="52" y="222" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">RFC 9728 + RFC 8414 metadata hashed &amp; checked field by field</text>
  <text x="52" y="248" font-family='{FONT_MONO}' font-size="12.5" fill="{p['red_ink']}">Dropped scope / issuer shift / auth toggle -&gt; MAJOR</text>
  <text x="52" y="272" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">Tokens stay in env vars, never CLI args, files, or metadata fetches</text>

  <rect x="612" y="96" width="554" height="196" rx="14" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.4"/>
  <rect x="630" y="114" width="518" height="28" rx="8" fill="{p['blue_bg']}"/>
  <text x="889" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['blue_ink']}">TRUST MANIFEST &amp; ATTESTATION LAYERS</text>
  <text x="630" y="170" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">RFC 8785 JCS canonical bytes + detached ES256 (P-256) JWS</text>
  <text x="630" y="196" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">did:web resolution (--fetch-keys) or local JWKS (--trust-keys)</text>
  <text x="630" y="222" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">Attestation SHA-256 pinning, statement subject &amp; cross-origin bind</text>
  <text x="630" y="248" font-family='{FONT_MONO}' font-size="12.5" fill="{p['red_ink']}">Envelope removal, subject mismatch, bad sig -&gt; CRITICAL</text>
  <text x="630" y="272" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">Same verification engine runs in CLI check, validate, and browser WASM</text>
</svg>
"""


SOCIAL_CARD_HTML = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    width: 1280px;
    height: 640px;
    overflow: hidden;
    background: #0b101b;
    color: #f8fafc;
    font-family: ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
  }}
  .canvas {{
    position: relative;
    width: 1280px;
    height: 640px;
    background:
      radial-gradient(circle at 82% 18%, rgba(56, 189, 248, 0.16), transparent 45%),
      radial-gradient(circle at 18% 84%, rgba(129, 140, 248, 0.14), transparent 45%),
      linear-gradient(135deg, #0b101b 0%, #0f172a 60%, #0b1120 100%);
    padding: 46px 56px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }}
  .grid-overlay {{
    position: absolute;
    inset: 0;
    background-image: radial-gradient(rgba(148, 163, 184, 0.14) 1px, transparent 1px);
    background-size: 26px 26px;
    pointer-events: none;
  }}
  .top-rule {{
    position: relative;
    display: flex;
    justify-content: space-between;
    align-items: center;
    z-index: 1;
  }}
  .repo {{
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 17px;
    color: #94a3b8;
    font-weight: 600;
  }}
  .ver-badge {{
    padding: 6px 16px;
    border-radius: 999px;
    background: #0d2538;
    border: 1.5px solid #38bdf8;
    color: #7dd3fc;
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 16px;
    font-weight: 700;
  }}
  .main-grid {{
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: 1.08fr 0.92fr;
    gap: 38px;
    align-items: center;
  }}
  .brand-row {{
    display: flex;
    align-items: center;
    gap: 20px;
    margin-bottom: 22px;
  }}
  h1 {{
    font-size: 72px;
    font-weight: 800;
    letter-spacing: -2px;
    line-height: 1;
  }}
  .headline {{
    font-size: 29px;
    font-weight: 700;
    color: #e2e8f0;
    line-height: 1.25;
    margin-bottom: 14px;
  }}
  .sub {{
    font-size: 18.5px;
    color: #94a3b8;
    line-height: 1.48;
  }}
  .panel {{
    background: rgba(15, 23, 42, 0.94);
    border: 1.5px solid #293548;
    border-radius: 18px;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.45);
  }}
  .row {{
    border-radius: 10px;
    padding: 12px 15px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 13.5px;
  }}
  .r-pass {{ background: #0c291a; border: 1px solid #22c55e; color: #86efac; }}
  .r-crit {{ background: #311217; border: 1px solid #ef4444; color: #fca5a5; }}
  .r-maj {{ background: #2a2009; border: 1px solid #f59e0b; color: #fde68a; }}
  .r-blue {{ background: #0d2538; border: 1px solid #38bdf8; color: #7dd3fc; }}
  .tag {{ font-weight: 800; letter-spacing: 0.04em; }}
  .footer {{
    position: relative;
    z-index: 1;
    display: flex;
    gap: 14px;
    flex-wrap: wrap;
  }}
  .pill {{
    padding: 10px 18px;
    border-radius: 999px;
    background: #131c2e;
    border: 1px solid #334155;
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 15px;
    color: #cbd5e1;
    font-weight: 600;
  }}
  .pill.acc {{
    background: #0d2538;
    border-color: #38bdf8;
    color: #7dd3fc;
  }}
</style>
</head>
<body>
  <div class="canvas">
    <div class="grid-overlay"></div>
    <div class="top-rule">
      <div class="repo">github.com/david-engelmann/almanac-ai</div>
      <div class="ver-badge">{VERSION_TAG}</div>
    </div>
    <div class="main-grid">
      <div>
        <div class="brand-row">
          <svg width="78" height="78" viewBox="0 0 84 84">
            <rect x="2" y="2" width="80" height="80" rx="18" fill="#0d2538" stroke="#38bdf8" stroke-width="2.5"/>
            {glyph_paths("#38bdf8", "#818cf8", 0, 0)}
          </svg>
          <h1>almanac</h1>
        </div>
        <div class="headline">Drift gate for agent discovery catalogs</div>
        <div class="sub">Compare /.well-known/ard.json, /.well-known/ai-catalog.json, repo baseline, and live MCP, OpenAPI, A2A, and skill surfaces in CI.</div>
      </div>
      <div class="panel">
        <div class="row r-pass"><span>almanac check --site .</span><span class="tag">PASS  EXIT 0</span></div>
        <div class="row r-crit"><span>announced-tool-missing</span><span class="tag">CRITICAL  EXIT 1</span></div>
        <div class="row r-maj"><span>tool-schema-changed</span><span class="tag">MAJOR  EXIT 1</span></div>
        <div class="row r-blue"><span>trustManifest ES256 + JCS</span><span class="tag">VERIFIED</span></div>
      </div>
    </div>
    <div class="footer">
      <div class="pill acc">cargo install almanac-cli</div>
      <div class="pill">almanac mcp</div>
      <div class="pill">WASM Drift Lab</div>
      <div class="pill">SARIF + GitHub Action</div>
      <div class="pill">60+ Findings</div>
    </div>
  </div>
</body>
</html>
"""


def png_dimensions(path: Path) -> tuple[int, int]:
    raw = path.read_bytes()
    assert raw[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
    width, height = struct.unpack(">II", raw[16:24])
    return width, height


def render_chrome_png(html_or_svg: str, suffix: str, width: int, height: int, dest: Path) -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        tmp = Path(tmpdir)
        src = tmp / f"input{suffix}"
        out_png = tmp / "out.png"
        src.write_text(html_or_svg, encoding="utf-8")
        subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                f"--window-size={width},{height}",
                f"--screenshot={out_png}",
                f"file://{src}",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        w, h = png_dimensions(out_png)
        assert (w, h) == (width, height), f"expected {width}x{height}, got {w}x{h}"
        shutil.copyfile(out_png, dest)


def render_icon_png() -> None:
    svg = render_icon_svg()
    html = f"""<!DOCTYPE html><html><body style="margin:0;padding:0;width:512px;height:512px;overflow:hidden;background:transparent;">{svg}</body></html>"""
    render_chrome_png(html, ".html", 512, 512, DOCS_MEDIA / "icon.png")


def render_social_card_png() -> None:
    out_media = DOCS_MEDIA / "social-card-dark.png"
    render_chrome_png(SOCIAL_CARD_HTML, ".html", 1280, 640, out_media)
    shutil.copyfile(out_media, DOCS_ASSETS / "social-card.png")


def render_social_card_svg() -> str:
    p = THEMES["dark"]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="almanac {VERSION_TAG} social preview">
  <defs>
    <linearGradient id="alm-sc-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="60%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="alm-sc-grid" width="26" height="26" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.14"/>
    </pattern>
  </defs>
  <rect x="0" y="0" width="1280" height="640" fill="url(#alm-sc-bg)"/>
  <rect x="0" y="0" width="1280" height="640" fill="url(#alm-sc-grid)"/>
  <text x="56" y="64" font-family='{FONT_MONO}' font-size="17" font-weight="600" fill="{p['muted']}">github.com/david-engelmann/almanac-ai</text>
  <rect x="1126" y="40" width="98" height="34" rx="17" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1.5"/>
  <text x="1175" y="62" text-anchor="middle" font-family='{FONT_MONO}' font-size="16" font-weight="700" fill="{p['blue_ink']}">{VERSION_TAG}</text>
  <rect x="56" y="160" width="84" height="84" rx="20" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="2.4"/>
  {glyph_paths(p['accent'], p['accent2'], 56, 160)}
  <text x="162" y="224" font-family='{FONT_SANS}' font-size="68" font-weight="800" fill="{p['title']}" letter-spacing="-2">almanac</text>
  <text x="56" y="294" font-family='{FONT_SANS}' font-size="28" font-weight="700" fill="{p['head']}">Drift gate for agent discovery catalogs</text>
  <text x="56" y="336" font-family='{FONT_SANS}' font-size="18.5" fill="{p['muted']}">Keep ard.json, ai-catalog.json, baseline.json, and live MCP, OpenAPI, and skill surfaces aligned.</text>
</svg>
"""


def build_real_demo_cast(binary: Path, server: Path, renamed: Path, scratch: Path) -> Path:
    """Run real almanac commands to produce an authentic asciinema v2 cast."""
    site = scratch / "site"
    legacy_site = scratch / "legacy-site"
    ci_file = scratch / "almanac.yml"

    def run_cli(args: list[str]) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            text=True,
            capture_output=True,
            cwd=REPO_ROOT,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    _, ver_out = run_cli(["--version"])
    _, gen_out = run_cli([
        "generate",
        "--site",
        str(site),
        "--domain",
        "example.com",
        "--name",
        "Example",
        "--command",
        str(server),
    ])
    _, check_ok = run_cli([
        "check",
        "--site",
        str(site),
        "--format",
        "text",
        "--command",
        str(server),
    ])
    drift_code, check_drift = run_cli([
        "check",
        "--site",
        str(site),
        "--format",
        "text",
        "--command",
        str(renamed),
    ])

    # Prepare a stranded legacy ai-catalog.json to demo migrate
    (legacy_site / ".well-known").mkdir(parents=True, exist_ok=True)
    legacy_doc = {
        "host": {"displayName": "Example", "domain": "example.com"},
        "entries": [
            {
                "identifier": "urn:air:example.com:mcp:telorama",
                "displayName": "telorama",
                "type": "application/mcp-server-card+json",
                "url": "https://example.com/.well-known/mcp/server-card.json",
                "description": "Stale legacy catalog entry",
                "capabilities": ["render_scene", "stale_removed_tool"],
                "representativeQueries": ["render a scene", "check tools"],
            }
        ],
    }
    (legacy_site / ".well-known" / "ai-catalog.json").write_text(
        json.dumps(legacy_doc, indent=2) + "\n", encoding="utf-8"
    )
    mig_code, mig_out = run_cli([
        "migrate",
        "--site",
        str(legacy_site),
        "--ci",
        str(ci_file),
        "--command",
        str(server),
    ])

    events: list[list[object]] = []
    t = 0.0

    def emit(text: str, dt: float = 0.04) -> None:
        nonlocal t
        t = round(t + dt, 3)
        events.append([t, "o", text.replace("\n", "\r\n")])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;36m$\x1b[0m ", 0.25)
        for ch in cmd:
            emit(ch, 0.020)
        emit("\r\n", 0.14)

    emit("\x1b[2J\x1b[H\x1b[1;34m# almanac v0.1.0 | deterministic drift gate for agent discovery catalogs\x1b[0m\r\n\r\n", 0.1)

    type_cmd("almanac --version")
    emit(f"\x1b[1;32m{ver_out}\x1b[0m\r\n\r\n", 0.4)

    gen_summary = json.loads(gen_out)
    type_cmd("almanac generate --site site --domain example.com --command ./mcp-server")
    emit(
        f'\x1b[32mwrote {len(gen_summary["files"])} files: .well-known/ard.json, ai-catalog.json, server-card.json, baseline.json\x1b[0m\r\n\r\n',
        0.9,
    )

    type_cmd("almanac check --site site --format text --command ./mcp-server")
    emit(f"\x1b[1;32m{check_ok}\x1b[0m\r\n\r\n", 0.9)

    type_cmd("almanac check --site site --format text --command ./mcp-server-renamed")
    emit(f"\x1b[1;31m{check_drift}\x1b[0m\r\n\x1b[31mexit {drift_code}\x1b[0m\r\n\r\n", 1.8)

    mig_summary = json.loads(mig_out)
    type_cmd("almanac migrate --site legacy-site --command ./mcp-server")
    fail_reason = mig_summary["failed"][0]["reason"] if mig_summary["failed"] else "verified"
    emit(
        f'\x1b[33mcarried={mig_summary["carried"]} | caught stale claim: {fail_reason} (exit {mig_code})\x1b[0m\r\n',
        1.8,
    )

    cast_path = scratch / "demo.cast"
    header = json.dumps({"version": 2, "width": 120, "height": 23, "title": "almanac v0.1.0"})
    lines = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "almanac"
    server = REPO_ROOT / "target" / "release" / "examples" / "fixture_server"
    renamed = REPO_ROOT / "target" / "release" / "examples" / "fixture_server_renamed"
    assert binary.is_file(), f"build release binary first at {binary}"
    assert server.is_file(), f"build release examples first at {server}"
    assert renamed.is_file(), f"build release examples first at {renamed}"
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        scratch = Path(tmpdir)
        cast_path = build_real_demo_cast(binary, server, renamed, scratch)
        gif_path = DOCS_MEDIA / "demo.gif"
        poster_path = DOCS_MEDIA / "demo-poster.png"
        subprocess.run(
            [
                agg,
                "--theme",
                "monokai",
                "--font-size",
                "16",
                "--cols",
                "120",
                "--rows",
                "23",
                str(cast_path),
                str(gif_path),
            ],
            check=True,
        )
        frames_dir = scratch / "frames"
        frames_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [
                ffmpeg,
                "-y",
                "-i",
                str(gif_path),
                str(frames_dir / "frame_%04d.png"),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        all_frames = sorted(frames_dir.glob("frame_*.png"))
        assert all_frames, "ffmpeg extracted zero frames from demo.gif"
        # Frame near the end captures the crisp PASS -> CRITICAL -> migrate comparison
        shutil.copyfile(all_frames[-1], poster_path)
        assert gif_path.stat().st_size < 2_500_000, f"demo.gif too large: {gif_path.stat().st_size}"
        png_dimensions(poster_path)


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {
        DOCS_MEDIA / "icon.svg": render_icon_svg(),
        DOCS_ASSETS / "hero.svg": render_hero_svg("dark"),
        DOCS_ASSETS / "hero-dark.svg": render_hero_svg("dark"),
        DOCS_ASSETS / "hero-light.svg": render_hero_svg("light"),
        DOCS_ASSETS / "social-card.svg": render_social_card_svg(),
    }
    for mode in ("dark", "light"):
        out[DOCS_MEDIA / f"almanac-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"dual-path-contract-{mode}.svg"] = render_dual_path_svg(mode)
        out[DOCS_MEDIA / f"auth-and-trust-{mode}.svg"] = render_auth_and_trust_svg(mode)
    return out


def validate_svg_file(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    assert "\u2014" not in text and "\u2013" not in text, f"typographic dash in {path}"
    root = ET.fromstring(text)
    assert root.tag in ("{http://www.w3.org/2000/svg}svg", "svg"), f"invalid svg tag in {path}"
    assert "viewBox" in root.attrib, f"missing viewBox in {path}"


def check_all() -> None:
    for path, expected in generated_svgs().items():
        actual = path.read_text(encoding="utf-8")
        assert actual == expected, f"stale generated asset: {path}"
        validate_svg_file(path)

    for rel in ("hero.svg", "hero-dark.svg", "hero-light.svg", "social-card.svg"):
        assert f">{VERSION_TAG}</text>" in (DOCS_ASSETS / rel).read_text(encoding="utf-8"), f"{rel} stale version"

    sc_dark = DOCS_MEDIA / "social-card-dark.png"
    sc_asset = DOCS_ASSETS / "social-card.png"
    assert png_dimensions(sc_dark) == (1280, 640)
    assert sc_dark.read_bytes() == sc_asset.read_bytes(), "social-card.png out of sync"

    assert png_dimensions(DOCS_MEDIA / "icon.png") == (512, 512)
    pw, ph = png_dimensions(DOCS_MEDIA / "demo-poster.png")
    assert pw >= 640 and ph >= 320, f"unexpected demo-poster.png dimensions {pw}x{ph}"

    demo_gif = DOCS_MEDIA / "demo.gif"
    gif_bytes = demo_gif.read_bytes()
    assert gif_bytes[:6] in (b"GIF87a", b"GIF89a"), "demo.gif missing GIF header"
    assert 10_000 < len(gif_bytes) < 2_500_000, f"unexpected demo.gif size {len(gif_bytes)}"


def main() -> int:
    parser = argparse.ArgumentParser(description="Render and verify almanac brand visual assets")
    parser.add_argument("--check", action="store_true", help="Verify assets without regenerating binaries")
    args = parser.parse_args()

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    DOCS_ASSETS.mkdir(parents=True, exist_ok=True)
    if args.check:
        check_all()
        print("render_assets: all visual assets verified cleanly")
        return 0

    for path, content in generated_svgs().items():
        path.write_text(content, encoding="utf-8")
    render_icon_png()
    render_social_card_png()
    render_demo_gif_and_poster()
    check_all()
    print("render_assets: generated and verified all SVGs, icon.png, social-card-dark.png, demo.gif, and demo-poster.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
