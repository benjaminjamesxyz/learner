# Learner (desktop)

A Dioxus 0.7 desktop app (Linux) that teaches systems topics through AI-generated
lessons: diagrams, quizzes, flashcards, progress tracking, and an AI tutor that
sees the current lesson.

![Domain picker](docs/screenshots/01-domain-picker.png)

Fourteen learning domains ship behind one UI: **Embedded Systems**, **Systems Design
& Architecture**, **Computer Architecture**, **Networking & Protocols**,
**Database Internals**, **Security & Cryptography**, **OS Internals**,
**ML & AI Systems**, **Compilers & Runtimes**, **DSP & Audio**, **Control
Systems**, **Digital Electronics**, **Analog Electronics**, and **Basic
Electrical** (switchable from the sidebar). Each domain keeps its own lesson
library, core curriculum, generation prompt, and AI-tutor persona.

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
cd learner-v*
./install-linux.sh
```

Installs to `~/.local`: binary, hicolor icons, and a `.desktop` launcher.

### Arch Linux — native package (`pacman`)

Build a system package from the release tarball, checksum-verified against the
release (no AUR needed):

```bash
curl -O https://raw.githubusercontent.com/benjaminjamesxyz/learner/master/packaging/arch/PKGBUILD
makepkg -si
```

### From source

Prereqs: Rust toolchain, `webkit2gtk-4.1`, `libxdo`, `libayatana-appindicator3`,
`librsvg` (on Arch: `webkit2gtk-4.1`, `xdotool`, `libayatana-appindicator`, `librsvg`).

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

The Google login uses OAuth client credentials that are **not in this repo**.
Official release builds get them from GitHub Actions secrets. If you build from
source, either rely on the omp path above, or put your own client in
`~/.config/learner/oauth.env` (`LEARNER_OAUTH_CLIENT_ID`, …_CLIENT_SECRET;
`install-linux.sh` loads it) — without them a build has no Google login and
cannot refresh an expired borrowed token until omp renews it.

![AI settings — Antigravity via omp](docs/screenshots/06-settings.png)

Available models are the Gemini 4 Hydrogen tiers (`gemini-4-hydrogen-low` default,
`medium`, `high`, `xhigh`) — exactly what `agy models` serves; retired ids fall
back to the default on startup.

### Alternative: Z.AI

Pick **Z.AI** in the provider dropdown and paste a Z.AI API key; models follow
the GLM line (`glm-5.3-flash` default). Everything else (lessons, quizzes,
flashcards, tutor persona) works the same.

### Alternative: OpenAI-compatible endpoint (fully local)

Pick **OpenAI-compatible endpoint**, set the base URL and model name, and any
server speaking the OpenAI chat API works — including one on your own machine,
which keeps every prompt offline:

```bash
ollama serve                      # or LM Studio, llama.cpp's server, vLLM, …
# base URL: http://localhost:11484   → appends /v1/chat/completions
# model:    llama3.1
```

A URL ending in `/v1` or `/v4` gets `/chat/completions` appended; anything else
gets `/v1/chat/completions`. Leave the API key empty for local servers.

## Privacy

No telemetry, no analytics, no crash reporting. Everything you do — lessons,
progress, flashcard scheduling, settings — stays in a local SQLite database.
The only network traffic is to the AI provider you configure: the current
lesson text and your tutor messages are sent there to generate lessons and
answers. AI credentials are stored locally with `0600` permissions (or borrowed
read-only from omp, never copied). Use the OpenAI-compatible provider with a
local server if nothing should leave your machine.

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

CI runs `cargo fmt --check`, `cargo clippy -D warnings` and `cargo audit` on every
push/PR.

### Extending

Both axes are registries — one entry per item, nothing else to touch:

- **Learning domain** — add `src/domain_content/<name>.rs` exposing
  `LESSON_SYSTEM_PROMPT`, `SUGGEST_SYSTEM_PROMPT`, `TUTOR_PROMPT` (each an
  `include_str!` of a file under `prompts/domains/<id>/`) and `TOPICS`, then add
  one variant to `Domain` in `src/state.rs` (and `Domain::ALL`) and one entry
  in `src/domains.rs`. A test fails if an entry is incomplete or its
  persistence key drifts from its serde name.
- **Prompts** — all system prompts and prompt templates are plain text files
  under `prompts/`, embedded at compile time with `include_str!`: the 42
  per-domain system prompts, plus the `lesson_user`, `suggest_user` and
  `tutor_context` templates (`{placeholder}` syntax). Edit the files; no Rust
  quoting to fight. The only prompt text still in Rust is the short
  `TopicCard.prompt` of each core-curriculum card in `domain_content/*.rs`.
- **AI provider** — add one `ProviderDef` to `PROVIDERS` in `src/ai.rs`. The
  settings panel, request dispatch, model sanitisation and error hints all
  follow from it. OpenAI-compatible servers need only an id, endpoint, model
  list and texts; a new protocol needs a `ProviderKind` variant and one arm in
  `complete()`.

### Cutting a release

1. Bump `version` in `Cargo.toml` and `Dioxus.toml`.
2. Update `pkgver` and the tarball `sha256sums` in `packaging/arch/PKGBUILD`, then
   regenerate `.SRCINFO` (`makepkg --printsrcinfo > .SRCINFO`).
3. Tag and push: `git tag -a vX.Y.Z && git push origin master vX.Y.Z`. The tag must
   equal the `Cargo.toml` version; the workflow builds the tarball and AppImage,
   attaches `.sha256` siblings and the license files to the GitHub Release.
4. If the package is on the AUR, update it with the same `PKGBUILD`.

## Note on Wayland

If the window freezes on the first frame, launch with
`WEBKIT_DISABLE_DMABUF_RENDERER=1` (the bundled `.desktop` launcher already sets it).
