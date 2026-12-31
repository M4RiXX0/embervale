"""Package the native release build without copying player data."""
import platform
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
META = ROOT / 'packaging'
OUT = ROOT / 'target' / 'packages'
VERSION = tomllib.loads((ROOT / 'Cargo.toml').read_text('utf-8'))['package']['version']


def deb(bundle):
    work = bundle.parent
    package = work / 'debian/embervale'
    app = package / 'usr/lib/embervale'
    app.parent.mkdir(parents=True)
    bundle.rename(app)
    binary = app / 'embervale'
    link = package / 'usr/bin/embervale'
    link.parent.mkdir()
    link.symlink_to('../lib/embervale/embervale')
    desktop = package / 'usr/share/applications/embervale.desktop'
    desktop.parent.mkdir(parents=True)
    shutil.copyfile(META / desktop.name, desktop)
    subprocess.run(['desktop-file-validate', desktop], check=True)
    icon = package / 'usr/share/icons/hicolor/256x256/apps/embervale.png'
    icon.parent.mkdir(parents=True)
    shutil.copyfile(META / icon.name, icon)

    # dpkg-shlibdeps locates the package root by looking for DEBIAN.
    control = package / 'DEBIAN/control'
    control.parent.mkdir()
    (work / 'debian/control').write_text('Source: embervale\n\nPackage: embervale\nArchitecture: any\n')
    deps = subprocess.check_output(['dpkg-shlibdeps', '-O', binary.relative_to(work)], cwd=work, text=True)
    deps = deps.strip().removeprefix('shlibs:Depends=')
    arch = subprocess.check_output(['dpkg', '--print-architecture'], text=True).strip()
    size = subprocess.check_output(['du', '-sk', package], text=True).split()[0]
    control.write_text(f'''Package: embervale
Version: {VERSION.replace('-', '~', 1)}
Architecture: {arch}
Maintainer: Embervale Team <embervale@users.noreply.github.com>
Section: games
Priority: optional
Installed-Size: {size}
Depends: {deps}, libvulkan1, libxkbcommon0, libx11-6, libxi6, libxrandr2, libxcursor1, libxkbcommon-x11-0
Description: Single-player voxel fantasy RPG
 Explore, build and craft in Embervale. Requires a Vulkan-capable GPU.
''', encoding='utf-8')
    # Do not inherit group-writable or private modes from the build machine.
    package.chmod(0o755)
    for path in package.rglob('*'):
        if not path.is_symlink():
            path.chmod(0o755 if path.is_dir() or path == binary else 0o644)
    output = OUT / f'embervale_{VERSION}_{arch}.deb'
    subprocess.run(['dpkg-deb', '--root-owner-group', '-Zxz', '-z3', '--build', package, output], check=True)
    extracted = work / 'verify'
    subprocess.run(['dpkg-deb', '-x', output, extracted], check=True)
    installed = (extracted / 'usr/bin/embervale').resolve(strict=True)
    for asset in (ROOT / 'assets').rglob('*'):
        if asset.is_file() and (installed.parent / asset.relative_to(ROOT)).read_bytes() != asset.read_bytes():
            raise RuntimeError(f'Packaged asset differs: {asset}')


def windows(bundle):
    compiler = shutil.which('ISCC.exe') or r'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
    subprocess.run([compiler, '/Qp', f'/DGameVersion={VERSION}', f'/DBundle={bundle}',
                    f'/O{OUT}', f'/FEmbervale-{VERSION}-Windows-x64-Setup',
                    META / 'embervale.iss'], check=True)


def main():
    system = platform.system()
    win = system == 'Windows'
    if win and platform.machine().lower() not in ('amd64', 'x86_64'):
        sys.exit('Windows installer requires an x64 build')
    binary = ROOT / 'target/release' / ('embervale.exe' if win else 'embervale')
    if not binary.is_file():
        sys.exit('Run cargo build --locked --release first')
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        bundle = Path(tmp) / 'Embervale'
        shutil.copytree(ROOT / 'assets', bundle / 'assets')
        for name in ('README.md', 'CONTRIBUTING.md', 'DESIGN.md'):
            shutil.copy(ROOT / name, bundle)
        (bundle / 'docs').mkdir()
        for doc in (ROOT / 'docs').glob('*.md'):
            shutil.copy(doc, bundle / 'docs')
        shutil.copy(binary, bundle)
        if system == 'Linux':
            subprocess.run(['strip', '--strip-unneeded', bundle / binary.name], check=True)
        label = 'macOS' if system == 'Darwin' else system
        name = f'Embervale-{VERSION}-{label}-{platform.machine()}-portable'
        shutil.make_archive(str(OUT / name), 'zip' if win else 'gztar', tmp, bundle.name)
        if system == 'Linux':
            deb(bundle)
        elif win:
            windows(bundle)


if __name__ == '__main__':
    main()
