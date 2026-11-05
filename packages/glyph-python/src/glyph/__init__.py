"""Pure-Python SVG writer that mirrors glyph's SVG backend output.

No native bindings yet; this is enough to build simple scenes from Python.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from html import escape


@dataclass
class Size:
    width: float
    height: float


@dataclass
class Scene:
    items: list[str] = field(default_factory=list)

    def rect(self, x: float, y: float, w: float, h: float, fill: str = "#000") -> "Scene":
        d = f"M {x} {y} L {x + w} {y} L {x + w} {y + h} L {x} {y + h} Z"
        return self.path(d, fill)

    def path(self, d: str, fill: str = "#000") -> "Scene":
        self.items.append(f'  <path d="{d}" fill="{escape(fill)}" />')
        return self

    def text(self, s: str, x: float = 8, y: float = 20, size: float = 14) -> "Scene":
        self.items.append(f'  <text x="{x}" y="{y}" font-size="{size}">{escape(s)}</text>')
        return self


class SvgRenderer:
    def render(self, scene: Scene | None = None, size: Size | None = None) -> bytes:
        size = size or Size(400, 300)
        body = "".join(i + "\n" for i in (scene.items if scene else []))
        w, h = size.width, size.height
        return (
            '<?xml version="1.0" encoding="UTF-8"?>\n'
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">\n'
            f"{body}</svg>"
        ).encode()


def version() -> str:
    return "0.1.0"


__all__ = ["Scene", "Size", "SvgRenderer", "version"]
