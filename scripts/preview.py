"""Build the stand-alone, network-free gesture demo. Run from any directory."""

from pathlib import Path
import base64
import csv
import json
import subprocess

root = Path(__file__).resolve().parents[1]
subprocess.run(
    [
        "cargo",
        "build",
        "--locked",
        "--release",
        "--target",
        "wasm32-unknown-unknown",
        "-p",
        "hintleaf-preview",
        "--target-dir",
        str(root / "target"),
    ],
    cwd=root,
    check=True,
)
wasm = root / "target/wasm32-unknown-unknown/release/hintleaf_preview.wasm"
with (root / "profiles/demo.tsv").open(encoding="utf-8", newline="") as file:
    rows = list(csv.DictReader(file, delimiter="\t"))
data = json.dumps(rows, ensure_ascii=False).replace("<", r"\u003c")
template = (root / "preview/index.html").read_text(encoding="utf-8")
page = template.replace(
    "__WASM__", base64.b64encode(wasm.read_bytes()).decode()
).replace("__DATA__", data)
path = root / "dist/Hintleaf.html"
path.parent.mkdir(exist_ok=True)
path.write_text(page, encoding="utf-8")
print(path)
