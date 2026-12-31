"""Compare the public library with a pinned Git revision using one Rust toolchain."""
import argparse
from io import BytesIO
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
from tempfile import TemporaryDirectory
import tomllib

ROOT = Path(__file__).resolve().parents[1]
BUILD = ROOT / "target/api-check"
BASELINE = "tools/api-baseline.txt"
PUBLISHED = "tools/published.toml"
PROFILES = {
    "minimal": ["--no-default-features"],
    "default": [],
    "models": ["--no-default-features", "--features", "models"],
    "all": ["--all-features"],
}


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


# The public mirror starts one commit after the original pin. The SDK tree,
# manifests, resources and build script are identical in these two commits.
MIRROR_BASELINES = {
    "ff2eed14f2301e0b1c9c064855da7489d3eed848": "3246f6500c69e8b29183fa38dcd13ca09a1ccb5f",
}


def revision(value, *, pinned=False):
    if not re.fullmatch(r"[0-9a-f]{40}", value):
        raise ValueError("API baseline requires a full Git commit ID")
    # A push/PR base must resolve exactly. Only the checked-in pins have aliases.
    for candidate in (value, MIRROR_BASELINES.get(value) if pinned else None):
        if candidate and not subprocess.run(
            ["git", "merge-base", "--is-ancestor", candidate, "HEAD"],
            cwd=ROOT, stderr=subprocess.DEVNULL,
        ).returncode:
            return candidate
    raise ValueError(f"Missing API baseline {value} in HEAD history. Fetch full Git history.")


def baselines(base):
    pinned = revision((ROOT / BASELINE).read_text().strip(), pinned=True)
    refs = [pinned]
    released = revision(tomllib.loads((ROOT / PUBLISHED).read_text(encoding="utf-8"))["revision"])
    if released not in refs:
        refs.append(released)
    if base and base != "0" * 40:
        revision(base)
        if base not in refs:
            refs.append(base)
        if git("ls-tree", "--name-only", base, "--", PUBLISHED).strip():
            previous = revision(tomllib.loads(git("show", f"{base}:{PUBLISHED}").decode())["revision"])
            if previous not in refs:
                refs.append(previous)
        # Refreshing the pin in a PR must not erase the old compatibility check.
        if git("ls-tree", "--name-only", base, "--", BASELINE).strip():
            old = revision(git("show", f"{base}:{BASELINE}").decode().strip(), pinned=True)
            if old not in refs:
                refs.append(old)
        plan = "tests/visual/control-states.txt"
        if git("ls-tree", "--name-only", base, "--", plan).strip():
            check_retained(git("show", f"{base}:{plan}").decode(), (ROOT / plan).read_text())
    return refs


def manifest(root):
    return tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))


def version(s):
    if not re.fullmatch(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)", s):
        raise ValueError(f"Expected major.minor.patch, got {s!r}")
    return tuple(map(int, s.split(".")))


def sdk_features(package):
    features = package["features"].copy()
    # Only the pre-release demo host was moved out of the SDK. Preserve
    # checks for all real features and the entire default feature set.
    if (package["package"]["name"] == "elegant-ui"
            and package["package"]["version"] == "0.1.0"
            and features.get("showcase") == ["models", "dep:sysinfo"]):
        del features["showcase"]
    return features


def check_manifest(old, new):
    if new["package"]["name"] != old["package"]["name"]:
        raise ValueError("Public crate renamed")
    if version(new["package"]["version"].split("-")[0]) < version(old["package"]["version"].split("-")[0]):
        raise ValueError("Package version went backwards")
    removed = sdk_features(old).keys() - new["features"].keys()
    defaults = set(old["features"]["default"]) - set(new["features"]["default"])
    if removed or defaults:
        raise ValueError(f"Removed public features or defaults: {sorted(removed | defaults)}")


def check_deprecations(doc):
    current = version(doc["crate_version"].split("-")[0])
    for item in doc["index"].values():
        dep = item.get("deprecation")
        if item["crate_id"] != 0 or dep is None:
            continue
        if not dep.get("since") or not (dep.get("note") or "").strip():
            raise ValueError(f"{item['name']}: deprecated API needs since and migration note")
        if version(dep["since"]) > current:
            raise ValueError(f"{item['name']}: deprecation since is in the future")


def state_plan(text):
    result = {}
    for line in text.splitlines():
        name, *states = line.split()
        if name in result or len(set(states)) != len(states) or not states:
            raise ValueError(f"Duplicate or empty state entry: {line}")
        result[name] = set(states)
    return result


def check_retained(old, new):
    current = state_plan(new)
    for name, states in state_plan(old).items():
        missing = states - current.get(name, set())
        if missing:
            raise ValueError(f"Lost state coverage for {name}: {sorted(missing)}")


def check_disabled(doc):
    # The trait is implemented by both whole controls and individual options.
    cases = state_plan((ROOT / "tests/visual/control-states.txt").read_text())
    controls = {}
    for line in (ROOT / "docs/components.tsv").read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            name, example, _ = line.split("|")
            controls[name] = example
    options = dict(AccordionItem="accordion", BreadcrumbItem="breadcrumb", ChoiceNode="transfer_list",
                   CommandItem="command", Segment="segments", SidebarItem="side_menu", ListItem="list_view")
    found = set()
    for item in doc["index"].values():
        impl = item["inner"].get("impl")
        if item["crate_id"] or not impl or not impl["trait"]:
            continue
        if impl["trait"]["path"].split("::")[-1] != "Disableable":
            continue
        name = impl["for"]["resolved_path"]["path"].split("::")[-1]
        key = options.get(name, controls.get(name))
        case = "item-disabled" if name in options else "disabled"
        if case not in cases.get(key, set()):
            raise ValueError(f"{name} needs {case} coverage (example {key})")
        found.add(name)
    if not found:
        raise ValueError("No Disableable implementations found in rustdoc")
    print(f"Verified disabled states for {len(found)} public types")


def rustdoc(root, profile, output, package="elegant-ui", *, compare_kit=False):
    env = os.environ.copy()
    # Both passes of a Kit comparison must use the same compilation environment.
    # Enable JSON only for the crates being documented and this subprocess.
    crate = package.replace("-", "_")
    env["RUSTC_BOOTSTRAP"] = "gpui_component,elegant_ui" if compare_kit else crate
    cargo = "cargo"
    if shutil.which("rustup"):
        def tool(name):
            return subprocess.check_output(["rustup", "which", name], cwd=ROOT, text=True).strip()
        cargo, env["RUSTC"], env["RUSTDOC"] = map(tool, ("cargo", "rustc", "rustdoc"))
    flags = PROFILES[profile]
    if profile == "all" and package == "elegant-ui":
        baseline = manifest(root)
        features = sdk_features(baseline)
        if features != baseline["features"]:
            flags = ["--features", ",".join(sorted(features))]
    subprocess.run([cargo, "rustdoc", "--locked", "--lib", "-p", package, "--target-dir", BUILD,
                    *flags, "--", "-Z", "unstable-options", "--output-format", "json"],
                   cwd=root, env=env, check=True)
    # The two source trees share dependencies, never their rustdoc output.
    (BUILD / "doc" / f"{crate}.json").replace(output)


def signatures(doc):
    """Resolve build-local rustdoc IDs before comparing callable and callback types."""
    index, paths = doc["index"], doc["paths"]
    # A public type may live in a private module. Compare its actual public
    # spelling, so renaming that module neither hides nor fabricates a change.
    exports = {}
    for module in index.values():
        if module["crate_id"] or "module" not in module["inner"]:
            continue
        prefix = paths.get(str(module["id"]), {}).get("path")
        if not prefix or module["visibility"] != "public":
            continue
        for child in module["inner"]["module"]["items"]:
            item = index[str(child)]
            use = item["inner"].get("use")
            if not use or use["is_glob"] or item["visibility"] != "public":
                continue
            key = str(use["id"])
            target = paths.get(key, {})
            if target.get("crate_id") == 0 and target["path"][:len(prefix)] == prefix:
                name = prefix + [use["name"]]
                if len(name) < len(target["path"]):
                    exports[key] = min(exports.get(key, name), name)

    def path(item_id):
        key = str(item_id)
        return "::".join(exports.get(key, paths.get(key, {}).get("path", [])))

    def normalize(value):
        if isinstance(value, list):
            return [normalize(v) for v in value]
        if not isinstance(value, dict):
            return value
        result = {k: normalize(v) for k, v in value.items() if k != "id"}
        if "id" in value and "path" in value:
            result["path"] = path(value["id"]) or value["path"]
        return result

    result = {}

    def record(key, item):
        inner = item["inner"]
        if "function" in inner:
            fn = inner["function"]
            sig = dict(fn["sig"])
            # Parameter names and bodies are not part of a caller's contract.
            sig["inputs"] = [ty for _, ty in sig["inputs"]]
            value = [sig, fn["generics"], fn["header"]]
        elif "assoc_type" in inner:
            value = inner["assoc_type"]
        elif "struct_field" in inner:
            value = inner["struct_field"]
        elif "type_alias" in inner:
            value = inner["type_alias"]
        else:
            return
        result.setdefault(key, set()).add(json.dumps(normalize(value), sort_keys=True))

    for item in index.values():
        if item["crate_id"] != 0:
            continue
        inner = item["inner"]
        owner = path(item["id"])
        if owner and item["visibility"] == "public":
            record(owner, item)
        if "impl" in inner:
            impl = inner["impl"]
            target = impl["for"].get("resolved_path")
            if not target or impl["is_synthetic"] or impl["blanket_impl"] is not None:
                continue
            owner = path(target["id"])
            trait = impl["trait"]
            if trait:
                owner += " as " + path(trait["id"])
            members = impl["items"]
        elif "trait" in inner:
            members = inner["trait"]["items"]
            trait = True
        elif "struct" in inner:
            kind = inner["struct"]["kind"]
            if not isinstance(kind, dict):
                continue
            members = kind.get("plain", {}).get("fields", kind.get("tuple", []))
            trait = False
        else:
            continue
        for child in members:
            if child is None:
                continue
            member = index[str(child)]
            if trait or member["visibility"] == "public":
                record(f"{owner}::{member['name']}", member)
    return result


def accepts_native_field(original, candidate):
    """Validate the one-way widening from Kit Field to impl Into<Kit Field>.

    Compare exact argument types (including iterator Item) and retain the
    receiver, return type, header and every explicit generic constraint.
    """
    old_sig, old_params, old_header = json.loads(original)
    new_sig, new_params, new_header = json.loads(candidate)
    if old_header != new_header or old_params["where_predicates"] != new_params["where_predicates"]:
        return False
    params = old_params["params"] + new_params["params"]
    if not all(p["kind"].get("type", {}).get("is_synthetic") for p in params):
        return False
    field = {"resolved_path": {"path": "gpui_component::form::field::Field", "args": None}}

    def bound(path, args, constraints):
        return {"impl_trait": [{"trait_bound": {
            "generic_params": [], "modifier": "none",
            "trait": {"path": path, "args": {"angle_bracketed": {
                "args": args, "constraints": constraints}}},
        }}]}

    def iterator(item):
        return bound("core::iter::traits::collect::IntoIterator", [], [
            {"name": "Item", "args": None, "binding": {"equality": {"type": item}}}
        ])

    converted = bound("core::convert::Into", [{"type": field}], [])
    for previous, widened in [(field, converted), (iterator(field), iterator(converted))]:
        if old_sig["inputs"] == [{"generic": "Self"}, previous]:
            return new_sig == {**old_sig, "inputs": [{"generic": "Self"}, widened]}
    return False


def check_signatures(old, new):
    before, after = signatures(old), signatures(new)
    # cargo-semver-checks handles path removals and public re-exports.
    # Require an exact match for all other changes, including trait impls.
    changed = []
    for name, types in before.items():
        if name not in after and " as " not in name:
            continue
        candidates = after.get(name, set())
        for original in types - candidates:
            if name in {"elegant_ui::component::Form::child", "elegant_ui::component::Form::children"} and any(
                accepts_native_field(original, candidate) for candidate in candidates
            ):
                print(f"Verified native Field input retained by {name}")
                continue
            changed.append(name)
            break
    if changed:
        raise ValueError("Changed public signatures:\n" + "\n".join(sorted(changed)))
    print(f"Checked {len(before)} signature groups", flush=True)


def compare(binary, old, new):
    subprocess.run([binary, "semver-checks", "--baseline-rustdoc", old, "--current-rustdoc", new,
                    "--release-type", "patch"], cwd=ROOT, check=True)
    check_signatures(json.loads(old.read_bytes()), json.loads(new.read_bytes()))


def checker():
    return shutil.which("cargo-semver-checks") or shutil.which(
        "cargo-semver-checks", path=str(ROOT / "target/api-tools"))


def kit_changes(before, after):
    return {
        "added": sorted(after.keys() - before.keys()),
        "removed": sorted(before.keys() - after.keys()),
        "changed": sorted(k for k in before.keys() & after.keys() if before[k] != after[k]),
    }


def review_kit_upgrade(previous, work, ref):
    def version(root):
        packages = tomllib.loads((root / "Cargo.lock").read_text())["package"]
        return next((p["version"] for p in packages if p["name"] == "gpui-component"), None)

    old, new = version(previous), version(ROOT)
    if not old or old == new:
        return

    def surface(root, name):
        output = work / name
        rustdoc(root, "default", output, "gpui-component", compare_kit=True)
        return signatures(json.loads(output.read_bytes()))

    delta = kit_changes(surface(previous, "kit-old.json"), surface(ROOT, "kit-new.json"))
    path = BUILD / f"kit-{ref}.json"
    path.write_text(json.dumps(delta, indent=2), encoding="utf-8")
    for kind, members in delta.items():
        print(f"GPUI Component {old} -> {new} {kind}: {', '.join(members) or 'none'}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", help="PR base or pre-push SHA to protect a changed pin")
    parser.add_argument("--profile", choices=PROFILES, action="append")
    args = parser.parse_args()
    binary = checker()
    if not binary:
        parser.error("Install cargo-semver-checks with cargo install --locked cargo-semver-checks --version 0.52.0")
    refs = baselines(args.base)
    BUILD.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=BUILD) as temp:
        work = Path(temp)
        for ref in refs:
            root = work / ref
            root.mkdir()
            with tarfile.open(fileobj=BytesIO(git("archive", "--format=tar", ref))) as archive:
                for member in archive:
                    if member.isfile():
                        dest = root / member.name
                        if not dest.resolve().is_relative_to(root.resolve()):
                            raise ValueError(member.name)
                        dest.parent.mkdir(parents=True, exist_ok=True)
                        dest.write_bytes(archive.extractfile(member).read())
            check_manifest(manifest(root), manifest(ROOT))
            if "default" in (args.profile or PROFILES):
                review_kit_upgrade(root, work, ref)
        for profile in args.profile or PROFILES:
            print(f"Checking public API ({profile})", flush=True)
            current = work / "current.json"
            rustdoc(ROOT, profile, current)
            doc = json.loads(current.read_bytes())
            check_deprecations(doc)
            check_disabled(doc)
            for ref in refs:
                print(f"Comparing against {ref}", flush=True)
                baseline = work / "baseline.json"
                rustdoc(work / ref, profile, baseline)
                compare(binary, baseline, current)


if __name__ == "__main__":
    main()
