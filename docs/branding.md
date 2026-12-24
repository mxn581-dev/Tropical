# Tropical visual identity and verification

![Tropical at sunset](assets/branding/banner.svg)

## Design review

The terminal’s **Lagoon** version of [Coco](../crates/tropical-tui/src/coco.rs) inspired the split fronds, dark glasses and bent trunk. The eight block capitals use custom paths. Stacked emerald silhouettes give the mint and turquoise letter faces depth. All banner artwork is local, with no font files, scripts or external images.

Three compositions were rendered and compared at 920 pixels wide.

| Concept | Review |
| --- | --- |
| [A · Arcade](assets/branding/concepts/a-arcade.svg) | The deepest shadows and a large Coco make a strong standalone lockup. |
| [B · Sunset](assets/branding/concepts/b-sunset.svg) | **Selected.** The sun frames Coco, the dark sky separates the type from the waves and the island anchors the right edge. The production version lifts the letters slightly above the horizon. |
| [C · Terminal](assets/branding/concepts/c-terminal.svg) | A prompt and cursor echo the CLI. This composition works best in a short header. |

The reference review covered the banner and centered introduction in [Hermes Agent](https://github.com/NousResearch/hermes-agent), [OpenCode’s short path to installation](https://github.com/anomalyco/opencode), [Charm’s feature examples](https://github.com/charmbracelet/charm) and [Claude Code’s setup and privacy sections](https://github.com/anthropics/claude-code). The current [public Hermes banner](https://github.com/NousResearch/hermes-agent/blob/main/assets/banner.png) was available for inspection. No separate screenshot was available.

### Artwork

| Use | Files |
| --- | --- |
| README | [Dark](assets/branding/banner.svg) · [Light](assets/branding/banner-light.svg) · [Wave divider](assets/branding/divider.svg) |
| Project mark | [Coco avatar](assets/branding/coco.svg) · [Square](assets/branding/logo.svg) · [Transparent](assets/branding/logo-transparent.svg) |
| Sharing | [1280 × 640 social preview](assets/branding/social-preview.png) |
| Documentation | [Header](assets/branding/docs.svg) · [Architecture](assets/branding/architecture.svg) |
| Features | [Compass](assets/branding/icons/compass.svg) · [Chest](assets/branding/icons/chest.svg) · [Island](assets/branding/icons/island.svg) · [Currents](assets/branding/icons/current.svg) · [Terminal](assets/branding/icons/terminal.svg) · [Crab](assets/branding/icons/crab.svg) |

Use deep lagoon `#091815` and terminal charcoal `#101617` behind the lettering. Mint `#62E6BC`, turquoise `#34D5C5`, palm green `#37B879` and ocean blue `#409CCF` form the cool palette. Keep mango `#FFB454`, coral `#FF8075` and sand `#FFD580` for highlights. Terminal text uses `#E6EFED`.

### Seasonal banners

The [seasonal banner workflow](../.github/workflows/seasonal-banner.yml) uses Pacific time for the shared README. It shows Christmas from December 15 through 26 and New Year from December 27 through January 5. On January 6 it restores the original [dark](assets/branding/banner.svg) and [light](assets/branding/banner-light.svg) heroes and the separate tagline. The seasonal SVGs include the tagline. The [terminal version](terminal.md#seasonal-coco) follows each user's local calendar.

The workflow checks at 00:07 and 01:07 Pacific in December and January. It commits only changes to the marked README header and any new dated artwork. The [generator](../.github/seasonal_banner.py) draws future years on the 2027 reference hat. Keep the header markers and edit the standard header in the generator. Run `python3 -B .github/test_seasonal_banner.py` to check transitions without modifying the checkout.

Use **Actions → Seasonal README banner → Run workflow** on `main` to refresh the current date manually. [GitHub's schedule documentation](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule) covers delays and automatic deactivation after 60 days without repository activity in a public repository.

![Christmas Coco at sunset](assets/branding/tropical-christmas.svg)

![New Year 2027 Coco at sunset](assets/branding/tropical-new-year-2027.svg)

## Full-page README previews

| Viewport | Light | Dark |
| --- | --- | --- |
| Desktop · 1100 px, 900 px content | [Light desktop](assets/branding/previews/desktop-light.png) | [Dark desktop](assets/branding/previews/desktop-dark.png) |
| Phone · 375 px | [Light mobile](assets/branding/previews/mobile-light.png) | [Dark mobile](assets/branding/previews/mobile-dark.png) |

These are local Chromium 161 screenshots using cmark-gfm, HTML, GitHub-style CSS from github-markdown-css 5.8.1 and cached responses for the five Shields.io badges. GitHub’s hosted rendering, sanitization, image proxy and site navigation were outside this check.

- Inspected both themes and checked layout again at 320 px. The first mobile pass clipped a feature column. Shorter descriptions and compact titles fixed the grid. The six-column provider table scrolls within its own bounds on phones. The expandable list gives the same information in one column. The page itself fits at all three widths with details open and closed.
- Checked artwork scaling, image loading, alignment, contrast and line breaks. The browser selected the appropriate banner for each theme and the static handoff capture for reduced motion. The gallery also links to full-size stills.
- Checked local Markdown links, anchors, SVG references, PNG decoding, issue template metadata and badge labels. The [manifest](../Cargo.toml), [workflow](../.github/workflows/check.yml) and [license](../LICENSE) back the badges. The CI badge lists configured jobs. A public release and the latest remote CI result were not verified. Provider names are plain text to avoid implying vendor endorsement.
- The production SVGs are about 28 KB each. The [silent GIF](assets/branding/terminal/demo.gif) is about 291 KB with 14 frames over 24.12 seconds. Browser playback advanced, and decoded key frames were compared with their static captures.

## Local execution checks

The first checks used a clean export of `623a5eb`. After the permissions update landed, the checks and terminal captures were repeated at `3376e9d` on Linux under WSL with stable Rust 1.100.1. The following results describe that second build.

- Formatting, workspace Clippy with warnings denied, 27 Rust tests, the debug build and 36 Python integration tests passed. The integration suite used temporary provider fixtures.
- The locked release build and installer passed. The installed executable matched the build. Checked both launch commands, version, doctor, config, upgrade and removal in disposable locations. The installer suite also exercised replacement with backup, conflict refusal and symlink rejection. No macOS or native Windows runtime was tested.
- Ran the [operator guide](guide.md) shell blocks in a synthetic Rust project with temporary provider fixtures, substituting the returned session ID and approval digest. Reviewed the expected file contents and ran the project’s local Rust test command. These checks cover the example workflow. They cannot assess a model’s proposal quality.

## Demo and provider coverage

The film uses color terminal cells captured from Tropical in an 82 × 24 tmux pane. The frame title, progress strip and simulation label are presentation elements. Temporary paths and the session identifier were replaced for display. The project had two authorized fixture CLIs, context sharing and automatic routing enabled. The captures use the installed release build. The status line shows default effort. For the current effort picker, see the [terminal previews](permissions.md#terminal-previews).

1. The task asks Codex for a Python clamp function. A temporary variant of the [tour fixture](../tests/provider.py) supplies the answer.
2. The next prompt asks for three assertions. The fixture injects a weekly refusal. Tropical records the failure and switches to Claude. The receiving fixture checks for the earlier function in the conversation before replying.
3. The capture harness checks the displayed Python against a fixed expected example, copies those reviewed lines to a temporary script and runs it outside Tropical. [All three assertions passed](assets/branding/terminal/passed.png). No provider command ran the tests.

No account was exhausted or used for inference for this redesign. The [previous live audit](field-check.md) and [versioned capability matrix](provider-capabilities.md) supply the provider evidence. Checked installed CLI help and public references for [Claude Code](https://code.claude.com/docs/en/cli-reference), [Codex](https://developers.openai.com/codex/auth/), [Antigravity](https://antigravity.google/docs/cli/commands/usage/) and [Qwen Code](https://qwenlm.github.io/qwen-code-docs/en/users/configuration/auth/). A successful provider login or usage report alone cannot establish subscription billing or successful inference.
