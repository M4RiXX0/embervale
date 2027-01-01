"""Codzienne zadania Embervale. Uruchom z --help, aby zobaczyć polecenia."""

import argparse
import os
from pathlib import Path
import re
from statistics import median
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target"
VIEWS = ("hurt", "death", "return", "revival", "sprint", "fixed", "stream", "grove", "sun", "lantern", "oak", "species", "windfall",
         "body", "crouch", "behind", "front", "clean", "wall", "stance", "level", "block", "item", "tool", "portrait", "outfit", "armor",
         "editor", "features", "styles", "settings", "dropdown", "reskin", "rear", "training", "inventory", "tooltip", "meal", "chest", "cooking",
         "energy", "bindings", "drink", "spellbook", "hud", "welcome", "lake", "meadow", "panorama", "cabin", "map", "dive",
         "swim", "forage", "workshop", "campcraft", "hearth", "weapons", "ranges", "cliffs", "cave", "bedrock", "hollow", "wildlife",
         "display", "world", "shadows", "sky", "nature", "fullscreen", "clouds", "mist", "above", "valley",
         "shade", "sunset", "night", "midnight", "nightcamp", "dawn", "impact", "benches", "workbench", "armorer", "leather", "hunter", "stations", "parts",
         "wolf", "bear", "predators", "flight", "charge", "shoal", "herring", "hunt")


def run(*cmd, env=None, log=None):
    print("+", *cmd, flush=True)
    if log is None:
        subprocess.run(cmd, cwd=ROOT, env=env, check=True)
        return
    print(f"Log: {log}", flush=True)
    with log.open("wb") as out:
        result = subprocess.run(cmd, cwd=ROOT, env=env, stdout=out, stderr=subprocess.STDOUT)
    output = log.read_text(encoding="utf-8", errors="replace")
    if result.returncode:
        print(output, file=sys.stderr)
        result.check_returncode()
    return output


def status(args):
    print(f"Katalog projektu: {ROOT}", flush=True)
    run("git", "status", "--short", "--branch")
    run("git", "log", "-1", "--oneline")
    run("git", "worktree", "list")


def check(args):
    run("cargo", "fmt", *([] if args.fix else ["--check"]))
    if args.quick:
        run("cargo", "check", "--locked", "--all-targets")
        return
    run(sys.executable, "-m", "unittest", "discover", "-s", "tools")
    run("cargo", "test", "--locked", "--quiet")
    run("cargo", "clippy", "--locked", "--all-targets", "--", "-D", "warnings")


def benchmark_env(highlands):
    env = os.environ.copy()
    if highlands:
        env["EMBERVALE_BENCH_HIGHLANDS"] = "1"
    else:
        env.pop("EMBERVALE_BENCH_HIGHLANDS", None)
    return env


def game_env(data, highlands=False):
    data.mkdir(parents=True, exist_ok=True)
    env = dict(benchmark_env(highlands), EMBERVALE_DATA=str(data))
    env.pop("BLOCKCRAFT_SCREENSHOT", None)
    return env


def play(args):
    data = TARGET / "dev-data"
    print(f"Dane testowe: {data}")
    run("cargo", "run", "--locked", *args.profile, env=game_env(data))


def lan(args):
    """Run the actual browser and server with independent profiles."""
    from contextlib import ExitStack
    import secrets

    run("cargo", "build", "--locked")
    base = TARGET / "smoke"
    base.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="lan-", dir=base))
    title = "LAN " + secrets.token_hex(5)
    print(f"Test LAN: {root}", flush=True)
    binary = TARGET / "debug" / ("embervale.exe" if os.name == "nt" else "embervale")
    processes = []
    with ExitStack() as stack:
        try:
            for role, language in (("host", "pl"), ("guest", "en")):
                data = root / role
                env = game_env(data)
                env["EMBERVALE_LAN_TRIAL"] = title
                (data / "language.ron").write_text(language, encoding="utf-8")
                log = stack.enter_context((data / "run.log").open("wb"))
                processes.append(subprocess.Popen(
                    [binary, f"--lan-trial-{role}"], cwd=ROOT, env=env,
                    stdout=log, stderr=subprocess.STDOUT))
            for process in reversed(processes):
                if process.wait(timeout=90):
                    sys.exit(f"Test LAN nie powiódł się. Sprawdź logi w {root}")
        except subprocess.TimeoutExpired:
            sys.exit(f"Przekroczono czas testu LAN. Sprawdź logi w {root}")
        finally:
            for process in processes:
                if process.poll() is None:
                    process.kill()
                process.wait()
    for role, shots in (("host", ("home", "create", "pause", "private", "inventory", "fallen")),
                        ("guest", ("home", "list", "joined", "disconnected"))):
        log = (root / role / "run.log").read_text(encoding="utf-8", errors="replace")
        if "LAN trial completed" not in log or any(
                not (root / role / f"{name}.png").is_file() for name in shots):
            sys.exit(f"Niepełny test LAN w {root / role}")
    worlds = list((root / "host" / "saves-v18").glob("*.ron"))
    saved = worlds[0].read_text(encoding="utf-8") if len(worlds) == 1 else ""
    if ("guests:" not in saved or "shared:true" in saved
            or (root / "guest" / "saves-v18").exists()):
        sys.exit(f"Błąd zapisu LAN w {root}")
    # A private save must stay private. Use an earlier, explicitly shared
    # snapshot of the same disposable world for the headless round trip.
    server = root / "dedicated"
    env = game_env(server)
    dest = server / "saves-v18" / worlds[0].name
    dest.parent.mkdir()
    dest.write_bytes(worlds[0].read_bytes())
    command = [binary, "--dedicated", "1"]
    rejected = subprocess.run(command, env=env, cwd=ROOT, timeout=10,
                              capture_output=True, stdin=subprocess.DEVNULL)
    if not rejected.returncode or b"LAN" not in rejected.stderr:
        sys.exit(f"Serwer nie odrzucił prywatnego świata w {server}")
    shared = next(p for p in worlds[0].parent.glob("*.bak") if b"shared:true" in p.read_bytes())
    dest.write_bytes(shared.read_bytes())
    solo = root / "solo"
    client_env = game_env(solo)
    client_env["EMBERVALE_LAN_TRIAL"] = title
    with (server / "run.log").open("wb") as log, (solo / "run.log").open("wb") as client_log:
        with subprocess.Popen(command, cwd=ROOT, env=env, stdin=subprocess.PIPE,
                              stdout=log, stderr=subprocess.STDOUT) as process:
            try:
                subprocess.run([binary, "--lan-trial-solo"], cwd=ROOT, env=client_env,
                               stdout=client_log, stderr=subprocess.STDOUT, timeout=90, check=True)
                process.communicate(b"stop\n", timeout=10)
            finally:
                if process.poll() is None:
                    process.kill()
    if (process.returncode or not (solo / "running.png").is_file()
            or "LAN trial completed" not in (solo / "run.log").read_text(errors="replace")
            or b"guests:" not in dest.read_bytes() or (solo / "saves-v18").exists()):
        sys.exit(f"Błąd serwera dedykowanego w {root}")
    print("Test LAN i serwera dedykowanego zakończony pomyślnie")


def smoke(args):
    base = TARGET / "smoke"
    base.mkdir(parents=True, exist_ok=True)
    for view in args.views or ["fixed"]:
        out = Path(tempfile.mkdtemp(prefix=f"{view}-", dir=base))
        env = game_env(out / "data", args.highlands)
        env["RUST_LOG"] = "info,wgpu=warn,naga=warn"
        if args.language:
            (out / "data/language.ron").write_text(args.language, encoding="utf-8")
        if args.graphics:
            (out / "data/graphics.ron").write_bytes(args.graphics.read_bytes())
        shot = out / "view.png"
        if args.shot:
            env["BLOCKCRAFT_SCREENSHOT"] = str(shot)
        flags = ["--smoke-test"]
        if args.hidden:
            flags.append("--hidden")
            if sys.platform.startswith("linux") and env.get("DISPLAY"):
                # Winit cannot hide a Wayland surface. Use X11 or XWayland.
                env.pop("WAYLAND_DISPLAY", None)
                env.pop("WAYLAND_SOCKET", None)
        if view != "stream":
            flags.append("--fixed-view")
        if view != "fixed":
            flags.append(f"--{view}-view")
        if args.profiler:
            flags.append("--profile-render")
        output = run("cargo", "run", "--locked", *args.profile, "--", *flags,
                     env=env, log=out / "run.log")
        plain = re.sub(r"\x1b\[[0-9;]*m", "", output)
        for line in plain.splitlines():
            if "embervale::smoke:" in line or " ERROR " in line:
                print(line.split("embervale::smoke: ")[-1])
        if "Smoke test: zakonczono" not in plain or " ERROR " in plain:
            sys.exit(f"Test {view} nie zakończył się poprawnie. Sprawdź {out / 'run.log'}")
        if args.shot and (not shot.is_file() or not shot.stat().st_size):
            sys.exit(f"Brak zrzutu: {shot}")


def bench_summary(output):
    meshes = [list(map(int, row.split())) for row in
              re.findall(r"sample (\d+ \d+ \d+ \d+ \d+ \d+)", output)]
    reads = re.findall(r"local_reads (\d+) (\d+)", output)
    if not meshes or not reads:
        raise ValueError("Brak wyników jednego z pomiarów CPU")
    print("Mediany w µs:")
    for seed in sorted({row[0] for row in meshes}):
        rows = [row for row in meshes if row[0] == seed]
        if len({row[1] for row in rows}) != 1:
            raise ValueError(f"Różne liczby wierzchołków dla ziarna {seed}")
        print(f"  {seed} ({rows[0][1]} wierzchołków): "
              f"full16={median(r[2] for r in rows)}, edit16={median(r[4] for r in rows)}")
    if len({count for count, _ in reads}) != 1:
        raise ValueError("Różne liczby niepustych odczytów")
    print(f"  local_reads ({reads[0][0]} niepustych): {median(int(t) for _, t in reads)}")


def bench(args):
    TARGET.mkdir(exist_ok=True)
    output = run("cargo", "test", "--locked", "--release", "--", "compare_sizes",
                 "local_read_benchmark", "--ignored", "--nocapture", "--test-threads=1",
                 env=benchmark_env(args.highlands), log=TARGET / "bench.log")
    bench_summary(output)


def package(args):
    # package.py looks specifically in the repository's target/release.
    run("cargo", "build", "--locked", "--release", "--target-dir", "target")
    run(sys.executable, "tools/package.py")
    print(f"Paczki: {TARGET / 'packages'}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True)

    def command(fn, help_text):
        sub = commands.add_parser(fn.__name__, help=help_text, description=help_text)
        sub.set_defaults(action=fn)
        return sub

    command(status, "katalog, gałąź, stan zmian, ostatni commit i kopie robocze")
    checks = command(check, "formatowanie, testy i Clippy jak w CI")
    checks.add_argument("--quick", action="store_true", help="tylko format i cargo check")
    checks.add_argument("--fix", action="store_true", help="najpierw zastosuj cargo fmt")
    command(lan, "test LAN z dwoma oknami i osobnymi zapisami")
    game = command(play, "gra z osobnymi zapisami w target/dev-data")
    smoke_test = command(smoke, "testy graficzne w osobnych katalogach target/smoke")
    for sub in (game, smoke_test):
        sub.add_argument("--release", dest="profile", action="store_const",
                         const=["--release"], default=[], help="kompilacja zoptymalizowana")
    smoke_test.add_argument("views", nargs="*", metavar="SCENA",
                            help="domyślnie fixed, dostępne: " + ", ".join(VIEWS))
    smoke_test.add_argument("--language", choices=["pl", "en"], help="język sceny (pl lub en)")
    smoke_test.add_argument("--graphics", type=Path, help="skopiuj wskazany plik graphics.ron")
    smoke_test.add_argument("--hidden", action="store_true", help="ukryj okno testów na X11 lub Windows")
    smoke_test.add_argument("--shot", action="store_true", help="zapisz PNG każdej sceny")
    smoke_test.add_argument("--profiler", action="store_true", help="włącz diagnostykę Bevy")
    measure = command(bench, "oba pomiary CPU w release z medianami")
    for sub in (smoke_test, measure):
        sub.add_argument("--highlands", action="store_true", help="poprzedni generator do porównań wydajności")
    command(package, "zbuduj i spakuj grę dla bieżącego systemu")
    args = parser.parse_args()
    if args.action is smoke:
        for view in args.views:
            if view not in VIEWS:
                smoke_test.error(f"nieznana scena: {view}. Dostępne: {', '.join(VIEWS)}")
    args.action(args)


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
    except (OSError, ValueError) as error:
        sys.exit(str(error))
