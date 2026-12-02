# Security policy

## Supported versions

Only the latest release receives security fixes.

## Reporting a vulnerability

Please **do not** open a public issue for security problems.

Email security concerns to the maintainer (see the GitHub profile for contact)
or use GitHub's private vulnerability reporting: **Security → Report a
vulnerability** on this repository. You will get an initial response within a
week. If a fix is warranted, a patch release is issued and the reporter is
credited in the release notes unless they prefer otherwise.

## Scope notes

- AI credentials (Google Antigravity / Z.AI / OpenAI-compatible keys) are
  stored locally under the app data directory with `0600` permissions. A
  credential written to disk is in scope; the contents of lesson prompts sent
  to the AI provider are governed by that provider's terms, not this project.
- Lessons are rendered in an embedded WebView with Mermaid/WaveDrom diagrams.
  Reports of script injection through AI-generated lesson content are
  especially welcome.
