"""Check the public landing page and the Pages publication boundary."""
import unittest
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parent.parent


class Page(HTMLParser):
    def __init__(self, source):
        super().__init__()
        self.ids = set()
        self.links = []
        self.feed(source)

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if "id" in attrs:
            self.ids.add(attrs["id"])
        for key in ("href", "src", "poster"):
            if key in attrs:
                self.links.append(attrs[key])


class LandingPageTests(unittest.TestCase):
    def test_visitors_can_install_and_explore_orbit(self):
        source = (ROOT / "site/index.html").read_text()
        page = Page(source)
        self.assertTrue({"install", "board", "workflow", "features"} <= page.ids)
        self.assertIn("npm install -g @rcmendes/orbit", source)
        self.assertIn('role="status"', source)
        self.assertIn('name="viewport"', source)
        for link in page.links:
            url = urlsplit(link)
            if url.scheme or url.netloc:
                continue
            if url.path:
                target = (ROOT / "site" / url.path).resolve()
                self.assertTrue(target.is_relative_to(ROOT / "site"), link)
                self.assertTrue(target.is_file(), link)
            elif url.fragment:
                self.assertIn(url.fragment, page.ids, link)

    def test_publication_excludes_project_docs_and_issues(self):
        workflow = (ROOT / ".github/workflows/pages.yml").read_text()
        self.assertIn("branches: [main]", workflow)
        self.assertIn("path: site", workflow)
        self.assertIn("actions/deploy-pages@v4", workflow)
        for path in (ROOT / "site").rglob("*"):
            self.assertFalse(path.is_symlink(), str(path))
            self.assertNotIn(path.suffix, (".md", ".py", ".toml", ".yaml", ".yml"))


if __name__ == "__main__":
    unittest.main()
