import pathlib
import shutil
import subprocess
import tarfile
import tempfile

PACKAGE = "@phosphor-icons/core@2.1.1"
STYLES = ["regular", "bold", "fill", "duotone"]
HERE = pathlib.Path(__file__).resolve().parent
ICONS = HERE / "assets" / "icons"


def sources():
    lines = (HERE / "icons.txt").read_text().split("\n")
    return sorted({line.split()[1] for line in lines if line})


def main():
    with tempfile.TemporaryDirectory() as temp:
        subprocess.run(["npm", "pack", PACKAGE, "--silent"], cwd=temp, check=True)
        archive = next(pathlib.Path(temp).glob("*.tgz"))
        with tarfile.open(archive) as tar:
            tar.extractall(temp, filter="data")
        package = pathlib.Path(temp) / "package"
        for style in STYLES:
            shutil.rmtree(ICONS / style, ignore_errors=True)
            (ICONS / style).mkdir(parents=True)
            suffix = "" if style == "regular" else f"-{style}"
            for name in sources():
                shutil.copyfile(package / "assets" / style / f"{name}{suffix}.svg", ICONS / style / f"{name}.svg")
        shutil.copyfile(package / "LICENSE", HERE / "assets" / "LICENSE-PHOSPHOR")


if __name__ == "__main__":
    main()
