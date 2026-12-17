# Landing page and GitHub Pages

The public landing page lives in `site/` and is published at https://rcmendes.github.io/orbit/. It uses static HTML, CSS, and small JavaScript enhancements for copying commands, selecting a product preview, and enlarging images. Screenshots are captured from a demo Board; the page never connects to a visitor’s Board. It has no build dependencies or third-party scripts.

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


## Product previews

The product section follows the compact hero directly. Columns and Queue share
one large preview; both layout buttons have equal prominence. The preview
starts light regardless of system theme. The explicit Preview theme control
selects a matching light/dark screenshot, including in the enlarged view.
Feature examples below it use light captures, labelled as such, and explain
outcomes: finding relevant work and understanding Issue relationships.

Filters use a CSS crop of the original screenshot, leaving the original image
available for inspection. Image links progressively enhance to a native modal
with Close, Escape, keyboard containment and focus restoration. The modal has
an original-image link for browser zoom. Without JavaScript, image links remain
direct links, and a separate Queue screenshot link remains visible.

`dependencies.webm` is a nine-second, 1096×650 VP9 recording converted from the
six full captured frames in `docs/images/card-hover.png`. It retains their
0.9/1.8/1.8/1.8/1.8/0.9-second timing, cropped to the relevant lanes. The old
APNG declared zero frames; the published page now uses native video controls,
no autoplay or looping, and `preload="none"`. Its still poster is a lossless
WebP extracted at 4.5 seconds. Captions and the adjacent description explain the
silent recording. The old public `card-hover.png` path is a static still, so
old links remain safe to open. The README uses a still and a demo link rather
than uncontrolled animation. Replace the source captures and corresponding
published assets together when refreshing them. Media conversion is an asset
preparation step, not a website build dependency.

The initial page does not fetch the video; it loads only the selected primary
screenshot. Screenshot images, including the main preview, remain lazy loaded. The shorter hero and tighter
product/install spacing bring the real interface and installation closer.

Run `node scripts/site-browser.cjs` with Playwright available through
`NODE_PATH` to check layouts, themes, enlargement, Close/Escape/focus behavior,
actual playback/pause/replay, reduced motion, mobile targets and no-JavaScript
fallbacks. Set `PLAYWRIGHT_CHROMIUM_EXECUTABLE` to an existing Chromium binary
when Playwright’s default browser is unavailable. The script starts its own
local server, installs nothing, and saves screenshots under `target/site-review/`.
