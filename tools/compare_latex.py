#!/usr/bin/env python3
"""A diagram drawn by LaTeX (top) and by the Rust core (below), at the same scale.

    compare_latex.py FILE.erd OUT.png [--dpi 110]

Needs pdflatex, pdftoppm and rsvg-convert, and `cargo build -p devtool --release` (in app/).
"""
import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
RUST = HERE.parent / "app"
PACKAGES = HERE.parent / "latex_packages"


def latex_png(diagram: Path, dpi: int, tmp: Path) -> Image.Image:
    cmd = "\\inputgsmdiagram" if diagram.suffix == ".gsmd" else "\\inputerdiagram"
    (tmp / "d.tex").write_text("\\documentclass[border=4pt]{standalone}\\usepackage{erdiagram,gsmdiagram}"
                               f"\\begin{{document}}{cmd}{{{diagram}}}\\end{{document}}\n")
    env = {"TEXINPUTS": f"{PACKAGES}:", "PATH": "/usr/bin:/bin"}
    subprocess.run(["pdflatex", "-interaction=batchmode", "d.tex"], cwd=tmp, env=env, capture_output=True)
    subprocess.run(["pdftoppm", "-png", "-singlefile", "-r", str(dpi), "d.pdf", "latex"], cwd=tmp, check=True)
    return Image.open(tmp / "latex.png").convert("RGB")


def rust_png(diagram: Path, dpi: int, tmp: Path) -> Image.Image:
    devtool = RUST / "target" / "release" / "devtool"
    r = subprocess.run([str(devtool), "svg", str(diagram), str(tmp / "rust.svg")], capture_output=True, text=True)
    if r.stderr:
        print(r.stderr, file=sys.stderr, end="")
    subprocess.run(["rsvg-convert", "-d", str(dpi), "-p", str(dpi), "-b", "white", str(tmp / "rust.svg"),
                    "-o", str(tmp / "rust.png")], check=True)
    return Image.open(tmp / "rust.png").convert("RGB")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("diagram", type=Path)
    ap.add_argument("out", type=Path)
    ap.add_argument("--dpi", type=int, default=110)
    a = ap.parse_args()
    with tempfile.TemporaryDirectory() as t:
        tmp = Path(t)
        top = latex_png(a.diagram.resolve(), a.dpi, tmp)
        bottom = rust_png(a.diagram.resolve(), a.dpi, tmp)
    w = max(top.width, bottom.width)
    img = Image.new("RGB", (w, top.height + bottom.height + 30), "white")
    img.paste(top, (0, 14))
    img.paste(bottom, (0, top.height + 30))
    d = ImageDraw.Draw(img)
    d.text((4, 1), "LaTeX", fill=(200, 0, 0))
    d.line((0, top.height + 16, w, top.height + 16), fill=(255, 120, 120), width=2)
    d.text((4, top.height + 17), "Rust core", fill=(200, 0, 0))
    img.save(a.out)


if __name__ == "__main__":
    main()
