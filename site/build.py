import gzip
import html
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

SITE = Path(__file__).resolve().parent
ROOT = SITE.parent
DIST = SITE / "dist"
DEMOS = ROOT / "gallery" / "demos"
ASSETS = ROOT / "gallery" / "assets"
TOOLCHAIN = os.environ.get("KIKI_WASM_TOOLCHAIN", "nightly")

KEYWORDS = (
    "as async await break const continue crate else enum fn for if impl in let loop match mod "
    "move mut pub ref return self Self static struct super trait type use where while"
).split()

TOKEN = re.compile(
    r"""(?P<str>"(?:\\.|[^"\\])*")"""
    r"""|(?P<attr>\#\[[^\]]*\])"""
    r"""|(?P<num>\b\d[\d_]*(?:\.\d*)?\b)"""
    r"""|(?P<mac>\b\w+!)"""
    r"""|(?P<word>\b[A-Za-z_]\w*\b)""",
)


def highlight(code):
    out = []
    end = 0
    for match in TOKEN.finditer(code):
        out.append(html.escape(code[end : match.start()]))
        end = match.end()
        text = match.group()
        kind = match.lastgroup
        if kind == "word":
            if text in KEYWORDS:
                kind = "kw"
            elif text[0].isupper():
                kind = "type"
            elif code[end : end + 1] == "(":
                kind = "fn"
            else:
                kind = None
        escaped = html.escape(text)
        out.append(f'<span class="t-{kind}">{escaped}</span>' if kind else escaped)
    out.append(html.escape(code[end:]))
    return "".join(out)


def load_pages():
    data = json.loads((SITE / "pages.json").read_text(encoding="utf-8"))
    files = {path.relative_to(DEMOS).with_suffix("").as_posix(): path for path in DEMOS.glob("*/*.rs")}
    listed = []
    problems = []
    for group in data["groups"]:
        for page in group["pages"]:
            for section in page.get("sections", []):
                if "code" in section:
                    section["html"] = highlight(section["code"])
            for demo in page.get("demos", []):
                listed.append(demo["id"])
                path = files.get(demo["id"])
                if path is None:
                    problems.append(f"pages.json lists {demo['id']} but gallery/demos has no such file")
                    continue
                demo["code"] = path.read_text(encoding="utf-8")
                demo["html"] = highlight(demo["code"])
    problems += [f"gallery/demos/{name}.rs is not listed in pages.json" for name in sorted(set(files) - set(listed))]
    problems += [f"{name} is listed twice in pages.json" for name in sorted({n for n in listed if listed.count(n) > 1})]
    if problems:
        sys.exit("\n".join(problems))
    return data


def run(*command, **options):
    return subprocess.run(command, cwd=ROOT, check=True, **options)


def build_wasm():
    run("cargo", f"+{TOOLCHAIN}", "build", "-p", "kiki-gallery", "--target", "wasm32-unknown-unknown", "--profile", "web")
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    run(
        "wasm-bindgen",
        "--target",
        "web",
        "--no-typescript",
        "--remove-name-section",
        "--remove-producers-section",
        "--out-dir",
        str(DIST / "pkg"),
        str(target / "wasm32-unknown-unknown" / "web" / "kiki_gallery.wasm"),
    )


def main():
    data = load_pages()
    shutil.rmtree(DIST, ignore_errors=True)
    DIST.mkdir(parents=True)
    build_wasm()
    css = run("cargo", "run", "--quiet", "-p", "kiki-style", "--example", "css", capture_output=True, text=True)
    (DIST / "tokens.css").write_text(css.stdout, encoding="utf-8")
    (DIST / "data.json").write_text(json.dumps(data), encoding="utf-8")
    for name in ("index.html", "demo.html", "app.js", "style.css", "logo.svg"):
        shutil.copy(SITE / name, DIST / name)
    fonts = DIST / "fonts"
    licenses = DIST / "licenses"
    fonts.mkdir()
    licenses.mkdir()
    for path in ASSETS.iterdir():
        shutil.copy(path, (fonts if path.suffix == ".ttf" else licenses) / path.name)
    shutil.copy(ROOT / "ui" / "assets" / "LICENSE-PHOSPHOR", licenses / "LICENSE-PHOSPHOR")
    (DIST / ".nojekyll").touch()
    wasm = (DIST / "pkg" / "kiki_gallery_bg.wasm").read_bytes()
    print(f"wasm: {len(wasm)} bytes, {len(gzip.compress(wasm, 9))} bytes gzipped")
    print(f"site: {DIST}")


if __name__ == "__main__":
    main()
