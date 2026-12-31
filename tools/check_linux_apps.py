"""Smoke-test the three packaged SDK consumers in disposable Linux display sessions."""
import argparse
from contextlib import contextmanager, suppress
import os
from pathlib import Path
import re
import signal
import struct
import subprocess
import sys
import tempfile
import time


@contextmanager
def wayland(env, directory):
    name = "elegant-test"
    path = Path(env["XDG_RUNTIME_DIR"]) / name
    log = directory / "weston.log"
    # Weston headless has no wl_seat. Only Weston gets the private X display
    # and input seat. The three GPUI clients receive just the Wayland socket.
    command = ["xvfb-run", "-a", "-s", f"-screen 0 1750x1200x24 -nolisten tcp -fbdir {env['HOME']}",
               "weston", "--no-config", "--backend=x11", "--renderer=pixman",
               "--width=1600", "--height=1100", "--idle-time=0", f"--socket={name}"]
    with log.open("wb") as out:
        compositor = subprocess.Popen(command, env=env, cwd=directory, stdout=out,
                                      stderr=subprocess.STDOUT, start_new_session=True)
        try:
            deadline = time.monotonic() + 15
            while not path.is_socket():
                if compositor.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError(f"Weston did not create its private socket. See {log}")
                time.sleep(0.1)
            yield dict(env, WAYLAND_DISPLAY=name, WAYLAND_DEBUG="client")
        finally:
            with suppress(ProcessLookupError):
                os.killpg(compositor.pid, signal.SIGTERM)
            try:
                compositor.wait(5)
            except subprocess.TimeoutExpired:
                with suppress(ProcessLookupError):
                    os.killpg(compositor.pid, signal.SIGKILL)
                compositor.wait()


def pixels(snapshot):
    """Sample a private Xvfb ZPixmap, excluding its XWD header and color map."""
    header = struct.unpack(">25I", snapshot[:100])
    start, width, height, stride = header[0] + 12 * header[19], header[4], header[5], header[12]
    if (header[1:3] != (7, 2) or header[11] != 32 or min(width, height) < 200
            or stride < width * 4 or len(snapshot) < start + height * stride):
        raise ValueError("Unexpected Xvfb framebuffer format")
    return [snapshot[p:p + 4] for row in range(0, height, 5)
            for p in range(start + row * stride, start + row * stride + 4 * width, 20)]


def probe(binary, output, session, env):
    image = output / f"{session}-{binary.name}.xwd"
    log = image.with_suffix(".log")
    args = ["dbus-run-session", "--", str(binary), "settings.bin", "--smoke", "--inspect-display"]
    baseline = None
    if session == "x11":
        fb_dir = Path(tempfile.mkdtemp(dir=env["HOME"]))
        args = ["xvfb-run", "-a", "-s", f"-screen 0 1600x1100x24 -nolisten tcp -fbdir {fb_dir}", *args]
    else:
        fb_dir = Path(env["HOME"])
        time.sleep(0.6)  # let Weston clear the previous surface
        baseline = pixels((fb_dir / "Xvfb_screen0").read_bytes())
    framebuffer = fb_dir / "Xvfb_screen0"
    with log.open("wb") as out, subprocess.Popen(
            args, cwd=env["HOME"], stdout=out, stderr=subprocess.STDOUT,
            env=env, start_new_session=True) as process:
        try:
            deadline = time.monotonic() + 60
            while process.poll() is None and time.monotonic() < deadline:
                time.sleep(0.15)
                if not framebuffer.is_file() or not re.search(rb"ELEGANT_FRAME quads=[1-9]", log.read_bytes()):
                    continue
                frame = framebuffer.read_bytes()
                actual = pixels(frame)
                changed = actual if baseline is None else [
                    a for a, b in zip(actual, baseline, strict=True) if a != b]
                if len(changed) >= 1000 and len(set(changed)) >= 16:
                    image.write_bytes(frame)
                    break
            process.wait(timeout=8)
        finally:
            if process.poll() is None:
                with suppress(ProcessLookupError):
                    os.killpg(process.pid, signal.SIGKILL)
                process.wait()
    if process.returncode or not image.is_file():
        raise RuntimeError(f"{binary.name} failed to produce a frame. See {log}")
    if session == "wayland":
        protocol = log.read_text(encoding="utf-8", errors="replace")
        if not re.search(r"wl_surface[@#]\d+\.commit\(", protocol) or ".ack_configure(" not in protocol:
            raise RuntimeError(f"Missing Wayland surface commit in {log}")
    print(f"PASS {session} {binary.name} {len(set(changed))} sampled colors", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binaries", type=Path, help="directory containing ui-tests consumer binaries")
    parser.add_argument("--output", required=True, type=Path, help="new directory for logs and screenshots")
    parser.add_argument("--session", choices=("x11", "wayland", "both"), default="both")
    args = parser.parse_args()
    if sys.platform != "linux":
        parser.error("Run inside Linux")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    apps = [args.binaries.resolve() / name for name in ("settings", "inventory", "monitor")]
    for session in (["x11", "wayland"] if args.session == "both" else [args.session]):
        with tempfile.TemporaryDirectory(prefix="elegant-apps-", dir="/tmp") as tmp:
            env = {key: os.environ[key] for key in ("PATH", "VK_DRIVER_FILES", "LP_NUM_THREADS") if key in os.environ}
            env.update(HOME=tmp, TMPDIR=tmp, LANG="C.UTF-8", XDG_SESSION_TYPE=session,
                       GDK_BACKEND=session, XDG_RUNTIME_DIR=tmp, LIBGL_ALWAYS_SOFTWARE="1")
            if session == "wayland":
                with wayland(env, output) as private:
                    for app in apps:
                        probe(app, output, session, private)
            else:
                for app in apps:
                    probe(app, output, session, env)


if __name__ == "__main__":
    main()
