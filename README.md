# Learner (desktop)

A Dioxus 0.7 desktop app (Linux) that teaches systems topics through AI-generated
lessons: diagrams, quizzes, flashcards, progress tracking, and an AI tutor that
sees the current lesson.

![Domain picker](docs/screenshots/01-domain-picker.png)

Eight learning domains ship behind one UI: **Embedded Systems**, **Systems Design
& Architecture**, **Computer Architecture**, **Networking & Protocols**,
**Database Internals**, **Security & Cryptography**, **OS Internals**, and
**ML & AI Systems** (switchable from the sidebar). Each domain keeps its own
lesson library, core curriculum, generation prompt, and AI-tutor persona.

| | |
|---|---|
| ![Library](docs/screenshots/02-library.png) | ![Lesson with diagram](docs/screenshots/03-lesson.png) |
| ![Flashcards](docs/screenshots/04-flashcards.png) | ![AI tutor](docs/screenshots/05-tutor.png) |

## Install

### From a release — AppImage (any distro)

Download `learner-v*-x86_64.AppImage`, make it executable and run:

```bash
chmod +x learner-v*-x86_64.AppImage
./learner-v*-x86_64.AppImage
```

Bundles WebKit/GTK runtime libraries (built on an Ubuntu 22.04 base); no
installation needed.

### From a release — tarball

Download `learner-v*-x86_64-linux.tar.gz` from
[Releases](../../releases), then:

```bash
tar xzf learner-v*-x86_64-linux.tar.gz
cd dist/learner-v*
./install-linux.sh
```

Installs to `~/.local`: binary, hicolor icons, and a `.desktop` launcher.

### From source

Prereqs: Rust toolchain, `webkit2gtk-4.1`, `libxdo`, `libayatana-appindicator3`,
`librsvg` (on Arch: `webkit2gtk-4.1`, `xdo`, `libayatana-appindicator`, `librsvg`).

```bash
./install-linux.sh   # builds release and installs
```

## AI tutor setup — Antigravity (Google login)

**If omp is installed and logged into Antigravity (provider `antigravity-cli`,
formerly `google-antigravity`), the app needs no setup**: it borrows omp's live
Antigravity credential read-only from `~/.omp/agent/agent.db` (settings shows
"Antigravity via omp — no login needed"). When omp renews its token, the app picks
up the new one automatically. Otherwise, log in once in the app's settings modal
(stored in the app data dir).

![AI settings — Antigravity via omp](docs/screenshots/06-settings.png)

Available models are the Gemini 4 Hydrogen tiers (`gemini-4-hydrogen-low` default,
`medium`, `high`, `xhigh`) — exactly what `agy models` serves; retired ids fall
back to the default on startup.

### Alternative: Z.AI

Pick **Z.AI** in the provider dropdown and paste a Z.AI API key; models follow
the GLM line (`glm-5.3-flash` default). Everything else (lessons, quizzes,
flashcards, tutor persona) works the same.

## Data

SQLite database and state live in `~/.local/share/com.benjaminjamesxyz.learner` on Linux.
`LEARNER_DATA_DIR` overrides the whole dir; `LEARNER_DB_PATH` overrides the
database path.

## Development

```bash
cargo build           # debug build
dx serve              # hot-reload dev server (Dioxus CLI)
cargo test            # unit tests (no network, no real library touched)
```

CI runs `cargo fmt --check` and `cargo clippy -D warnings` on every push/PR.
Pushing a `v*` tag equal to the `Cargo.toml` version triggers a release build and
GitHub Release with a packaged tarball.

## Note on Wayland

If the window freezes on the first frame, launch with
`WEBKIT_DISABLE_DMABUF_RENDERER=1` (the bundled `.desktop` launcher already sets it).
