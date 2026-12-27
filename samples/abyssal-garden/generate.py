"""Create credited sample pairs in a new directory. Requires PyMuPDF."""

from pathlib import Path
import subprocess
import sys

import fitz

HERE = Path(__file__).resolve().parent
EXE = HERE.parents[1] / "target/release/paperware.exe"
SOURCE = HERE / "Abyssal Garden.html"
LICENSE = (HERE / "LICENSE").read_text(encoding="ascii")
MM = 72 / 25.4
BLUE = (0.055, 0.19, 0.65)
CREDIT = "Abyssal Garden by Maksymilian Dendura (Noniv)  /  MIT"


def credit(path, card):
    with fitz.open(path) as pdf:
        for page in pdf:
            if card:
                page.insert_text((10*MM, 145*MM), CREDIT, fontsize=8, color=BLUE)
                page.insert_text((10*MM, 171*MM), "Abyssal Garden", fontname="hebo",
                                 fontsize=17, color=BLUE)
                page.insert_text((10*MM, 179*MM), "https://github.com/Noniv/abyssal-garden",
                                 fontsize=10)
                page.insert_text((10*MM, 190*MM), LICENSE, fontname="cour",
                                 fontsize=9.5, lineheight=1.25)
            else:
                page.insert_text((97*MM, 285*MM), "by Maksymilian Dendura / MIT",
                                 fontsize=7.8)
            assert "Maksymilian Dendura" in page.get_text()
            if card:
                assert " ".join(LICENSE.split()) in " ".join(page.get_text().split())
        result = pdf.tobytes(garbage=4, deflate=True)
    path.write_bytes(result)


def main(output):
    output.mkdir()
    for density in ("75", "100", "150", "200"):
        edition = output / density
        subprocess.run([EXE, "issue", SOURCE, edition, density], check=True)
        credit(edition / "data.pdf", False)
        credit(edition / "key-card.pdf", True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
