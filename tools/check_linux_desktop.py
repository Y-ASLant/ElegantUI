"""Run the accessibility example in a private Xvfb, D-Bus and Orca session.

This is an optional Linux integration test, independent of the Windows build.
It never types into an existing display or uses the user's speech settings.
"""

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
import time
from contextlib import ExitStack
from pathlib import Path


def command(*args):
    return subprocess.check_output(args, text=True, timeout=15).strip()


def wait_for(label, check, timeout=18):
    print(f"Checking {label}", flush=True)
    deadline = time.monotonic() + timeout
    last = None
    while time.monotonic() < deadline:
        try:
            last = check()
            if last:
                return last
        except (subprocess.CalledProcessError, OSError) as error:
            last = str(error)
        time.sleep(0.25)
    raise RuntimeError(f"Timeout waiting for {label} (last observation {last!r})")


def isolated(binary, scale, ime, nested=False):
    if sys.platform != "linux":
        raise RuntimeError("Use a Linux test environment for X11 and AT-SPI")
    required = [
        "xvfb-run",
        "Xvfb",
        "xauth",
        "openbox",
        "xdotool",
        "dbus-run-session",
        "orca",
        "speech-dispatcher",
    ]
    if ime:
        required.extend(["ibus", "ibus-daemon"])
    if nested:
        required.append("weston")
    missing = [name for name in required if not shutil.which(name)]
    if missing:
        raise SystemExit("Missing desktop packages: " + ", ".join(missing))
    if not binary.is_file():
        raise SystemExit(f"Missing {binary}. Build the accessibility example first.")
    with tempfile.TemporaryDirectory(prefix="elegant-desktop-") as work:
        home = Path(work)
        env = {
            key: v
            for key, v in os.environ.items()
            if key
            not in {
                "DISPLAY",
                "WAYLAND_DISPLAY",
                "DBUS_SESSION_BUS_ADDRESS",
                "AT_SPI_BUS_ADDRESS",
                "IBUS_ADDRESS",
                "SPEECHD_ADDRESS",
                "XAUTHORITY",
                "PULSE_SERVER",
                "XDG_SESSION_ID",
            }
        }
        env.update(
            HOME=work,
            XDG_RUNTIME_DIR=str(home / "runtime"),
            XDG_CACHE_HOME=str(home / "cache"),
            XDG_CONFIG_HOME=str(home / "config"),
            XDG_DATA_HOME=str(home / "data"),
            LANG="en_US.UTF-8",
            LC_ALL="en_US.UTF-8",
            GDK_BACKEND="x11",
            XDG_SESSION_TYPE="x11",
            GSETTINGS_BACKEND="memory",
            NO_AT_BRIDGE="0",
            GPUI_X11_SCALE_FACTOR=str(scale),
        )
        for d in ("runtime", "config", "cache", "data"):
            (home / d).mkdir(mode=0o700)
        # No physical speaker is necessary. Send synthesized audio into the
        # private session and check both the utterances and the PCM signal.
        config = home / "config/speech-dispatcher"
        shutil.copytree("/etc/speech-dispatcher", config, symlinks=False)
        with (config / "speechd.conf").open("a", encoding="utf8") as f:
            f.write(
                '\nAudioOutputMethod "alsa"\nAudioALSADevice "capture"\nDefaultModule espeak-ng\n'
            )
        (home / ".asoundrc").write_text(
            f'pcm.capture {{ type file slave.pcm "null" file "{home}/speech.raw" format "raw" }}\n',
            encoding="utf8",
        )
        if ime:
            env.update(XMODIFIERS="@im=ibus", GTK_IM_MODULE="ibus", QT_IM_MODULE="ibus")
        invocation = [
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1600x1100x24 -nolisten tcp",
            "dbus-run-session",
            "--",
            sys.executable,
            str(Path(__file__).resolve()),
            str(binary),
            "--scale",
            str(scale),
            "--session",
            work,
        ]
        if ime:
            invocation.append("--ime")
        if nested:
            invocation.append("--nested-wayland")
        try:
            subprocess.run(
                invocation,
                cwd=work,
                env=env,
                check=True,
                timeout=180,
                stderr=subprocess.STDOUT,
            )
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired):
            debug = home / "orca-debug.log"
            if debug.exists():
                for row in debug.read_text("utf8", errors="replace").splitlines():
                    if "SPEECH OUTPUT:" in row or "Changing locus of focus" in row:
                        print(row.split("{", 1)[0].strip(), file=sys.stderr)
            for output in sorted(home.glob("*.log")):
                if output.stat().st_size:
                    print(
                        output.name,
                        output.read_text(encoding="utf8", errors="replace")[-560:],
                        file=sys.stderr,
                    )
            raise


def participants(stack):
    def launch(*args, env=None):
        with Path(Path(args[0]).name + ".log").open("w", encoding="utf8") as output:
            child = subprocess.Popen(args, stdout=output, stderr=subprocess.STDOUT, env=env)

        def finish():
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(3)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(3)

        stack.callback(finish)
        return child

    return launch


def run_session(binary, scale, ime, directory, nested=False):
    import pyatspi
    from gi.repository import GLib

    if not (
        directory == Path.cwd() == Path.home()
        and directory.name.startswith("elegant-desktop-")
        and os.environ.get("DISPLAY", "").startswith(":")
        and "xvfb-run" in os.environ.get("XAUTHORITY", "")
    ):
        raise RuntimeError("Only the disposable Xvfb session can send test inputs")
    with ExitStack() as stack:
        launch = participants(stack)
        launch("openbox")
        launch("/usr/libexec/at-spi-bus-launcher", "--launch-immediately")
        time.sleep(0.8)
        client = os.environ.copy()
        if nested:
            # Only the compositor receives the Xvfb seat. The client cannot
            # fall back to X11, and its protocol log must show real commits.
            socket = "wayland-elegant"
            launch("weston", "--no-config", "--backend=x11", "--renderer=pixman",
                   "--width=1300", "--height=860", "--idle-time=0", f"--socket={socket}")
            wait_for("private Wayland socket", (directory / "runtime" / socket).is_socket)
            for name in ("DISPLAY", "XAUTHORITY", "GPUI_X11_SCALE_FACTOR"):
                client.pop(name, None)
            client.update(WAYLAND_DISPLAY=socket, GDK_BACKEND="wayland",
                          XDG_SESSION_TYPE="wayland", WAYLAND_DEBUG="client")
        if ime:
            launch("ibus-daemon", "-rx", "--panel=disable", "--emoji-extension=disable")
            time.sleep(2)
            wait_for("IBus", lambda: command("ibus", "address").startswith("unix:"))
            wait_for(
                "pinyin registration",
                lambda: "libpinyin" in command("ibus", "list-engine"),
            )
            launch("/usr/libexec/ibus-engine-libpinyin", "--ibus", "--verbose")
            time.sleep(3)

            def set_engine(engine):
                result = subprocess.run(
                    ["ibus", "engine", engine],
                    capture_output=True,
                    check=False,
                    text=True,
                    timeout=10,
                )
                # The CLI may return a keyboard-layout warning even after the engine switches.
                time.sleep(0.8)
                current = command("ibus", "engine")
                if current != engine and result.returncode:
                    print(result.stderr[-250:], flush=True)
                return current == engine

        log = directory / "orca-debug.log"
        reader = launch("orca", "--debug-file=" + str(log), "-d", "braille")

        def speech():
            return "\n".join(
                line.split("SPEECH OUTPUT:", 1)[-1].split("{", 1)[0]
                for line in log.read_text("utf8", errors="replace").splitlines()
                if "SPEECH OUTPUT:" in line
            )

        wait_for("Orca startup", lambda: "Screen reader on" in speech())
        time.sleep(2)
        owner = launch(str(binary), "--english", env=client)

        def app_window():
            if owner.poll() is not None:
                raise RuntimeError(
                    (directory / (binary.name + ".log")).read_text(encoding="utf8")[
                        -900:
                    ]
                )
            if nested:
                # Weston sets _NET_WM_NAME. Older xdotool search --name
                # checks WM_NAME, so inspect the active private window.
                active = command("xdotool", "getactivewindow")
                title = command("xdotool", "getwindowname", active)
                return active if title == "Weston Compositor - screen0" else None
            ids = command(
                "xdotool",
                "search",
                "--onlyvisible",
                "--name",
                "^ElegantUI .*Document settings$",
            ).splitlines()
            return ids[0] if len(ids) == 1 else None

        win = wait_for("test window", app_window)
        command("xdotool", "windowactivate", "--sync", win)
        geometry = dict(
            item.split("=", 1)
            for item in command(
                "xdotool", "getwindowgeometry", "--shell", win
            ).splitlines()
        )
        width, height = (1300, 860) if nested else (600, 516)
        for prop, logical in [("WIDTH", width), ("HEIGHT", height)]:
            if abs(int(geometry[prop]) - scale * logical) > 1:
                raise RuntimeError(f"Wrong scaled size: {geometry}")
        if nested:
            def committed():
                wire = (directory / (binary.name + ".log")).read_text("utf8", errors="replace")
                return all(token in wire for token in (
                    "wl_keyboard", "Document settings", ".ack_configure(", "wl_surface", ".commit("))

            wait_for("Wayland keyboard and surface", committed)

        def nodes():
            ctx = GLib.MainContext.default()
            while ctx.pending():
                ctx.iteration(False)
            desk = pyatspi.Registry.getDesktop(0)

            def walk(root):
                yield root
                for child in root:
                    if child:
                        yield from walk(child)

            return [node for a in desk if a.name == "accessibility" for node in walk(a)]

        def focused(label):
            return any(
                n.name == label and n.getState().contains(pyatspi.STATE_FOCUSED)
                for n in nodes()
            )

        def keys(*args):
            # Keep distinct announcements apart when the speech backend queues events.
            time.sleep(2.8)
            if command("xdotool", "getactivewindow") != win:
                raise RuntimeError("Focus left the isolated test app")
            command("xdotool", *args)

        # Orca buffers its diagnostic output. Check the recorded phrases
        # after shutdown, not between keystrokes when a block may be pending.
        expected = []

        def listen(phrase):
            expected.append(phrase)

        def focus(key, label):
            keys("key", key)
            wait_for("focus: " + label, lambda: focused(label))

        wait_for("name input", lambda: focused("Document name"))
        listen("Document name")
        if ime:
            wait_for("active input engine", lambda: set_engine("libpinyin"))
            keys("type", "--delay", "160", "nihao")
            time.sleep(0.6)
            keys("key", "space")
            text = "你好"
        else:
            keys("type", "--delay", "80", "Report")
            text = "Report"
        wait_for(
            "committed text",
            lambda: any(
                n.name == "Document name" and n.queryText().getText(0, -1) == text
                for n in nodes()
            ),
        )
        if ime:
            wait_for("English input engine", lambda: set_engine("xkb:us::eng"))
        focus("Tab", "File format")
        listen("File format")
        focus("Return", "PNG")
        listen("PNG")
        focus("Down", "SVG")
        listen("SVG")
        if not any(
            n.name == "PNG" and n.getState().contains(pyatspi.STATE_SELECTED)
            for n in nodes()
        ):
            raise RuntimeError("Moving the cursor committed a selection")
        focus("Escape", "File format")
        focus("Return", "PNG")
        focus("Down", "SVG")
        focus("Return", "File format")
        focus("Tab", "Notify after saving")
        listen("Notify after saving")
        keys("key", "space")
        listen("not pressed")
        focus("Tab", "Resize panes")
        listen("Resize panes")
        keys("key", "Left")
        focus("Tab", "Save")
        listen("Save push button")
        keys("key", "Return")
        result = f"Saved · 1 · {text} · SVG"
        wait_for(result, lambda: any(n.name == result for n in nodes()))
        listen(result)
        time.sleep(3)
        if reader.poll() is not None:
            raise RuntimeError("Orca exited unexpectedly")
        reader.terminate()
        # Closing the private window also wakes libatspi on hosts where a
        # signal alone leaves Orca blocked in its native event loop.
        owner.terminate()
        owner.wait(timeout=8)
        reader.wait(timeout=12)
        output = speech()
        missing = [phrase for phrase in expected if phrase not in output]
        if missing:
            raise RuntimeError(f"Missing Orca utterances: {missing!r}")
        pcm = directory / "speech.raw"
        if not pcm.is_file() or not any(pcm.read_bytes()):
            raise RuntimeError("No synthesized audio in the isolated output")
        backend = "nested Wayland" if nested else "X11"
        print(f"PASS {backend} {scale:g}x · AT-SPI focus, Escape, Orca, input and save · {result}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--scale", type=float, choices=[1, 1.25, 1.5, 2], default=1.25)
    parser.add_argument("--ime", action="store_true")
    parser.add_argument("--nested-wayland", action="store_true", help="Weston inside Xvfb at --scale 1")
    parser.add_argument("--session", type=Path, help=argparse.SUPPRESS)
    opts = parser.parse_args()
    if opts.nested_wayland and (opts.scale != 1 or opts.ime):
        parser.error("Use --nested-wayland --scale 1 without --ime for the isolated Weston seat")
    if opts.session:
        run_session(opts.binary.resolve(), opts.scale, opts.ime, opts.session, opts.nested_wayland)
    else:
        isolated(opts.binary.resolve(), opts.scale, opts.ime, opts.nested_wayland)
