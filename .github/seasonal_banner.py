"""Keep the README hero in sync with Coco's Pacific calendar."""
from datetime import datetime
from pathlib import Path
import re
from zoneinfo import ZoneInfo

START = "<!-- seasonal-hero:start -->"
END = "<!-- seasonal-hero:end -->"
ASSETS = Path("docs/assets/branding")
TAGLINE = "Enjoy your vacation. We'll handle the agents."
DEFAULT = """<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/branding/banner-light.svg">
    <img width="100%" src="docs/assets/branding/banner.svg" alt="Tropical — Coco the palm tree on a small island at sunset">
  </picture>
</p>

<h3 align="center">Enjoy your vacation. We'll&nbsp;handle&nbsp;the&nbsp;agents.</h3>"""

# Three pixels wide and five high, with a one-pixel gap on the party hat.
DIGITS = (
    "111 101 101 101 111", "010 110 010 010 111",
    "111 001 111 100 111", "111 001 111 001 111",
    "101 101 111 001 001", "111 100 111 001 111",
    "111 100 111 101 111", "111 001 010 010 010",
    "111 101 111 101 111", "111 101 111 001 111",
)


def new_year_svg(template, year):
    pixels = "".join(
        f"M{296.5 + 4 * i + x} {12 + y}h1v1h-1Z"
        for i, digit in enumerate(str(year))
        for y, row in enumerate(DIGITS[int(digit)].split())
        for x, bit in enumerate(row) if bit == "1"
    )
    svg, count = re.subn(
        r'(<g id="celebration-year"><path fill="#fff0a0" d=")[^"]+',
        lambda match: match[1] + pixels,
        template,
    )
    if count != 1 or svg.count("New Year 2027</title>") != 1:
        raise ValueError("Check the party hat and title in the reference banner")
    return svg.replace("New Year 2027</title>", f"New Year {year}</title>")


def hero(root, today):
    day = (today.month, today.day)
    if (12, 15) <= day <= (12, 26):
        file = ASSETS / "tropical-christmas.svg"
        label = "Christmas"
    elif day >= (12, 27) or day <= (1, 5):
        year = today.year + (today.month == 12)
        file = ASSETS / f"tropical-new-year-{year}.svg"
        label = f"New Year {year}"
        if not (root / file).exists():
            template = (root / ASSETS / "tropical-new-year-2027.svg").read_text()
            (root / file).write_text(new_year_svg(template, year))
    else:
        return DEFAULT
    if not (root / file).is_file():
        raise FileNotFoundError(file)
    # The holiday artwork already carries the tagline.
    return (f'<p align="center">\n  <img width="100%" src="{file.as_posix()}" '
            f'alt="Tropical — {label} Coco. {TAGLINE}">\n</p>')


def update(root, today):
    readme = root / "README.md"
    text = readme.read_text()
    if text.count(START) != 1 or text.count(END) != 1 or text.index(END) < text.index(START):
        raise ValueError("Expected one seasonal hero block in README.md")
    before, _, tail = text.partition(START)
    after = tail.partition(END)[2]
    updated = f"{before}{START}\n{hero(root, today)}\n{END}{after}"
    if updated != text:
        readme.write_text(updated)


if __name__ == "__main__":
    update(Path(__file__).resolve().parents[1], datetime.now(ZoneInfo("America/Los_Angeles")).date())
