# Landing page and GitHub Pages

The public landing page lives in `site/` and is published at https://rcmendes.github.io/orbit/. It uses static HTML, CSS, a small clipboard enhancement, and a copy of the public demo Board screenshot from `docs/images/board-view.jpg`. It has no build dependencies or third-party scripts.

Preview from the repository root:

```sh
python3 -m http.server 8000 --directory site
python3 scripts/test_site.py
```

Open http://localhost:8000. Asset URLs are relative so the same page works under `/orbit/`.

The `.github/workflows/pages.yml` workflow checks the landing page and publishes only `site/` on pushes to `main`. Project documentation, source, and Issue files are excluded. Select **Settings → Pages → Source → GitHub Actions** before the first deployment.

Keep installation snippets aligned with `docs/guides/install.md`, and use the latest-release link instead of a hardcoded version. When refreshing the Board screenshot, replace the source and published copy together. The screenshot is a demo, not a live view of the visitor’s Issues. A local browser view starts only when `orbit board view` runs.

Clipboard controls announce successful copies and denied access; commands remain selectable without JavaScript. Native disclosure controls work without scripts. Check mobile, landscape, keyboard focus, text scaling, reduced motion, clipboard denial, and the live Pages deployment after changes.

No custom domain or visitor analytics is configured. A repository administrator can configure a custom domain and DNS through Pages settings; a CNAME file, if used, belongs in `site/`.
