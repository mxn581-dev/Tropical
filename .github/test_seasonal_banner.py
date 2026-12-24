"""Exercise date changes in an isolated copy of the README and banner assets."""
from datetime import date
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
import unittest
from xml.etree import ElementTree

from seasonal_banner import ASSETS, DEFAULT, END, START, TAGLINE, new_year_svg, update


class SeasonalBanner(unittest.TestCase):
    def setUp(self):
        root = Path(__file__).resolve().parents[1]
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.readme = self.root / "README.md"
        self.readme.write_text(f"{START}\n{DEFAULT}\n{END}\n\nUnrelated content\n")
        assets = self.root / ASSETS
        assets.mkdir(parents=True)
        for name in ("tropical-christmas.svg", "tropical-new-year-2027.svg"):
            shutil.copy(root / ASSETS / name, assets)

    def test_calendar(self):
        original = self.readme.read_bytes()
        for day, name in [
            ("2026-12-14", "banner-light.svg"),
            ("2026-12-15", "tropical-christmas.svg"),
            ("2026-12-25", "tropical-christmas.svg"),
            ("2026-12-26", "tropical-christmas.svg"),
            ("2026-12-27", "tropical-new-year-2027.svg"),
            ("2026-12-31", "tropical-new-year-2027.svg"),
            ("2027-01-01", "tropical-new-year-2027.svg"),
            ("2027-01-05", "tropical-new-year-2027.svg"),
            ("2027-01-06", "banner-light.svg"),
        ]:
            with self.subTest(day=day):
                update(self.root, date.fromisoformat(day))
                result = self.readme.read_text()
                self.assertIn(name, result)
                self.assertEqual(result.replace("&nbsp;", " ").count(TAGLINE), 1)
                self.assertTrue(result.endswith("\n\nUnrelated content\n"))
                update(self.root, date.fromisoformat(day))
                self.assertEqual(result, self.readme.read_text())
        self.assertEqual(original, self.readme.read_bytes())

    def test_future_year_and_original_pixels(self):
        assets = self.root / ASSETS
        template = (assets / "tropical-new-year-2027.svg").read_text()
        self.assertEqual(new_year_svg(template, 2027), template)
        update(self.root, date(2039, 12, 27))
        art = assets / "tropical-new-year-2040.svg"
        self.assertIn(art.name, self.readme.read_text())
        svg = art.read_text()
        self.assertIn("New Year 2040", svg)
        self.assertNotEqual(template.replace("2027", "2040"), svg)
        ElementTree.fromstring(svg)
        update(self.root, date(2040, 1, 5))
        self.assertIn(art.name, self.readme.read_text())
        self.assertEqual(svg, art.read_text())

    def test_missing_markers(self):
        self.readme.write_text("Custom README")
        with self.assertRaises(ValueError):
            update(self.root, date(2030, 12, 31))
        self.assertEqual(self.readme.read_text(), "Custom README")


if __name__ == "__main__":
    unittest.main()
