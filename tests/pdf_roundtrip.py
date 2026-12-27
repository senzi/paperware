"""Run from the checkout after cargo build --release. Requires PyMuPDF."""

from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

import fitz

ROOT = Path(__file__).resolve().parents[1]
EXE = ROOT / "target/release/paperware.exe"


def render(path, folder, dpi):
    images = []
    with fitz.open(path) as doc:
        for i, page in enumerate(doc):
            image = folder / f"{path.stem}-{i}.png"
            page.get_pixmap(dpi=dpi, colorspace=fitz.csGRAY).save(image)
            images.append(image)
    return images


def check(source, edition, folder, dpi, card_name):
    pages = render(edition / "data.pdf", folder, dpi)
    (card,) = render(edition / card_name, folder, dpi)
    output = folder / "restored.html"
    subprocess.run([EXE, "recover", output, card, *reversed(pages)], check=True)
    if output.read_bytes() != source.read_bytes():
        raise ValueError(f"HTML mismatch for {edition}")
    label = edition.relative_to(ROOT) if edition.is_relative_to(ROOT) else edition.name
    print(label, card_name, "byte-for-byte OK")


def main():
    light = ROOT / "samples/star-voyage/星海漫游·轻量版.html"
    full = ROOT / "samples/star-voyage/星海漫游.html"
    for density in (75, 100, 150, 200):
        dpi = 300 if density <= 100 else 600
        edition = ROOT / "samples/star-voyage" / str(density)
        with TemporaryDirectory() as tmp:
            check(light if dpi == 300 else full, edition, Path(tmp), dpi,
                  "key-card-dual.pdf" if density == 75 else "key-card.pdf")

        garden = ROOT / "samples/abyssal-garden"
        with TemporaryDirectory() as tmp:
            check(garden / "Abyssal Garden.html", garden / str(density),
                  Path(tmp), dpi, "key-card.pdf")

    # Exercise the current renderer too. The samples above are frozen fixtures.
    with TemporaryDirectory() as tmp:
        folder = Path(tmp)
        edition = folder / "fresh"
        subprocess.run([EXE, "issue", light, edition, "75"], check=True)
        check(light, edition, folder, 300, "key-card.pdf")


if __name__ == "__main__":
    main()
