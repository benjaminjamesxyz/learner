# Third-party licenses

Learner is GPL-2.0 (see `LICENSE`). It bundles the following third-party
components under their own permissive licenses. The MIT permission notice
below applies to every component marked MIT, with the copyright line listed
next to it.

| Component | Version | License | Copyright |
|---|---|---|---|
| [KaTeX](https://katex.org) | see `katex.min.js` | MIT | © 2013-2020 Khan Academy |
| KaTeX Auto-Render | see `katex-auto-render.min.js` | MIT | © 2013-2020 Khan Academy |
| KaTeX fonts | see `fonts/KaTeX_*` | SIL OFL 1.1 | © Khan Academy; derived from Computer Modern, © American Mathematical Society |
| [Mermaid](https://mermaid.js.org) | see `mermaid.min.js` | MIT | © 2014-2024 Knut Sveidqvist |
| [WaveDrom](https://wavedrom.com) | 3.7.0 | MIT | © alex.drom@gmail.com |
| [Prism](https://prismjs.com) (core, okaidia theme, language components) | see `prism*.js`, `prism-okaidia.min.css` | MIT | © 2012 Lea Verou |
| [Inter](https://rsms.me/inter/) | see `fonts/inter-*` | SIL OFL 1.1 | © 2016 The Inter Project Authors |
| [Atkinson Hyperlegible](https://brailleinstitute.org/freefont) | see `fonts/atkinson-*` | SIL OFL 1.1 | © 2020 Braille Institute of America, Inc. |

`diagram-engine.js` and `wavedrom-skin-dark.js` are authored in this repository.

## MIT license (applies to KaTeX, Mermaid, WaveDrom, Prism)

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## SIL Open Font License 1.1 (applies to KaTeX, Inter and Atkinson fonts)

Full text: <https://openfontlicense.org/open-font-license-official-text/>. The
fonts may be used, studied, modified and redistributed freely as long as they
are not sold by themselves; derivative works must use a different name and
carry the same license. The fonts and derivatives, however, cannot be released
under any other type of license.

## Rust crates

The compiled application additionally links Rust crates under MIT, Apache-2.0,
Unicode-DFS-2016 and similar permissive licenses. Each is identified by name,
version and license in `Cargo.lock`; run `cargo license` or `cargo deny list`
for a full report.
