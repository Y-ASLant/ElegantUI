"""Assemble the offline review page after both Gallery passes have succeeded."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DIR = ROOT / "target/visual/states"


def build():
    matrix = json.loads((DIR / "matrix.json").read_text(encoding="utf-8"))
    captures = json.loads((DIR / "expanded/report.json").read_text(encoding="utf-8"))
    if matrix["failures"] or any(not r["passed"] for r in captures):
        raise ValueError("Review state and overlay failures before publishing the preview")
    rows = matrix["rows"]
    for field, filename, values in (
        ("matrix", "entries.txt", rows), ("expanded", "expanded.txt", captures)
    ):
        expected = (ROOT / "tests/visual" / filename).read_text().splitlines()
        if [row["id"] for row in values] != expected:
            raise ValueError(f"{field}: capture IDs differ from {filename}")
    close = {item["id"]: item["close"] for item in captures}
    count = 0
    for row in rows:
        key = row["id"]
        count += len(row["cases"])
        paths = {case: f"{key}-{case}.png" for case in row["cases"]}
        if key in close:
            row["close"] = close[key]
            paths["opened"] = f"expanded/{key}-open.png"
            paths["returned"] = f"expanded/{key}-closed.png"
        for path in paths.values():
            if not (DIR / path).is_file():
                raise FileNotFoundError(path)
        row["paths"] = paths
    if count != matrix["count"]:
        raise ValueError("Incomplete state matrix")
    page = Path(__file__).with_suffix(".html").read_text(encoding="utf-8")
    data = json.dumps(rows, ensure_ascii=False).replace("<", "\\u003c")
    (DIR / "index.html").write_text(page.replace("@CATALOG@", data), encoding="utf-8")
    print(f"Verified {len(rows)} entries and {count + 2 * len(close)} images in {DIR / 'index.html'}")


if __name__ == "__main__":
    build()
