"""Check translation keys, bilingual formatting and Gallery IDs without a display."""

import json
import re
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GALLERY = ROOT / "examples/gallery"
LITERAL = r'("(?:[^"\\\r\n]|\\.)*")'
PAIR = re.compile(LITERAL + r"\s*=>\s*(?:\{\s*)?" + LITERAL)
CALL = re.compile(r"\btr\(\s*" + LITERAL)
LOCAL = re.compile(r"\b(local_fmt|sample_text)!\(\s*" + LITERAL + r"\s*,\s*" + LITERAL)
CJK = re.compile("[一-鿿]")


def placeholders(text):
    return Counter(re.findall(r"\{[^{}]*\}", text.replace("{{", "").replace("}}", "")))


def check_pair(zh, en, location):
    if not en.strip() or CJK.search(en):
        raise ValueError(f"{location}: expected an English translation for {zh!r}")
    if placeholders(zh) != placeholders(en):
        raise ValueError(f"{location}: different placeholders for {zh!r} and {en!r}")
    if zh.count("#") != en.count("#"):
        raise ValueError(f"{location}: inline markers differ for {zh!r}")


def check():
    phrases = (
        (GALLERY / "locale.rs")
        .read_text("utf8")
        .split("match zh {", 1)[1]
        .split("_ => zh,", 1)[0]
    )
    translations = {}
    for key, value in PAIR.findall(phrases):
        zh, en = json.loads(key), json.loads(value)
        check_pair(zh, en, "locale.rs")
        if zh in translations:
            raise ValueError(f"Duplicate translation: {zh!r}")
        translations[zh] = en

    aliases = 0
    used = set()
    for path in [ROOT / "examples/gallery.rs", *sorted(GALLERY.rglob("*.rs"))]:
        src = path.read_text("utf8")
        # Include references to named strings such as the sample editor source.
        constants = dict(re.findall(r"\bconst\s+(\w+)\s*:\s*&str\s*=\s*" + LITERAL, src))
        values = CALL.findall(src)
        for name in re.findall(r"\btr\(\s*([A-Z_]\w*)\s*\)", src):
            if name not in constants:
                raise ValueError(f"{path.name}: unknown translation constant {name}")
            values.append(constants[name])
        for literal in values:
            key = json.loads(literal)
            used.add(key)
            if key not in translations:
                raise ValueError(f"{path.name}: translate {key!r} in locale.rs")
        calls = LOCAL.findall(src)
        if len(calls) != len(re.findall(r'(?<!")\b(?:local_fmt|sample_text)!\(', src)):
            raise ValueError(
                f"{path.name}: use a pair of checked string literals for each localized macro"
            )
        for method, original, localized in calls:
            check_pair(
                json.loads(original), json.loads(localized), f"{path.name}/{method}"
            )
        aliases += len(calls)

    if unused := translations.keys() - used:
        raise ValueError(f"Unused Gallery translations: {sorted(unused)}")

    expected = (ROOT / "tests/visual/entries.txt").read_text("utf8").splitlines()
    records = [
        line.split("\t")
        for line in (GALLERY / "entries.en.tsv").read_text("utf8").splitlines()
    ]
    if [row[0] for row in records] != expected:
        raise ValueError("English Gallery IDs differ from the canonical list")
    for key, title, description in records:
        if (
            not title.strip()
            or not description.strip()
            or CJK.search(title + description)
        ):
            raise ValueError(f"Incomplete English example: {key}")
    print(
        f"Verified {len(translations)} labels, {aliases} bilingual calls and {len(records)} Gallery descriptions."
    )


if __name__ == "__main__":
    check()
