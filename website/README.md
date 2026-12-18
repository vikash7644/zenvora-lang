# QORVYNT Website

A responsive, dependency-free static website for the QORVYNT project.

## Pages
- `index.html` — ecosystem overview and project status.
- `language.html` — dedicated QORVYNT Lang introduction, current capabilities, prototype download and launch status.
- `learn-qorvynt.html` — beginner language guide.
- `playground.html` — limited browser syntax demo; it is not the canonical compiler or QVM.
- `developers.html` — developer resources.

## Local preview
Open `index.html` in a browser, or serve this directory with any static HTTP server. No package manager, framework build, API key or database is required.

## GitHub Pages
The repository's `.github/workflows/pages.yml` workflow publishes the `website/` directory from the default branch. A change on a feature branch is not live until it is merged to the default branch and the Pages deployment succeeds. Verify the production URL in a logged-out/private browser window.

## Accuracy and safety
The language is an early-stage prototype. Keep implemented, experimental and planned features clearly separated. Do not describe the browser syntax demo as the canonical compiler. Never put private keys, API secrets or wallet seed phrases in this directory.
