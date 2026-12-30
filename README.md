# kiki-style

KiKi modern is a desktop design system: two chrome layers, soft borders, shadows only on
floating elements, and a full interaction-state set for every clickable element. This crate
packages the color math, the canonical tokens, and the state rules so every app shares one
look without copying theme files around.

`kiki-style` has zero dependencies and is pure Rust; `cargo test` verifies contrast.
`kiki-ui` turns the tokens into GPUI components.

Live components and docs: <https://vuongpa.github.io/kiki-style/>

## Layers

- **Frame** — outer chrome (top bar, sidebar, tab bar, status bar) sits on `frame`
  (`#eef0f4` family). Flat. Layers separate by tone and spacing, not by drawing a border
  everywhere.
- **Surface** — content sits on `surface` (`#ffffff`). Popups, menus, dialogs, and cards
  float above it on `popup` with a shadow.
- **Depth rule** — shadow only on floating elements. Flat elements inside the frame get no
  shadow.

## Tokens (LIGHT)

| Token | Value | Use |
|---|---|---|
| surface | `#ffffff` | content, popup |
| frame | `#eef0f4` | outer chrome |
| soft | `#edf0f4` | secondary hover, pills |
| hover | `#e4e8ef` | row/button hover |
| selected | `#dbe3ff` | selected row (accent tint) |
| bubble | `#f2f6ff` | agent/message bubbles |
| code | `#f6f8fa` | code block background |
| ink | `#121418` | primary text |
| body | `#353a45` | content text |
| mute | `#555d6d` | secondary text, timestamps |
| line | `#dde1e8` | soft border (rows, dividers) |
| boxline | `#b9c0cd` | box/card border, unchecked controls |
| check | `#8b94a6` | unchecked checkbox/radio border |
| accent | `#3451d1` | primary button, links, focus |
| accent_hover | `#2a42ad` | primary hover (hand-tuned token) |
| on_accent | `#ffffff` | text/glyph on accent |
| link | `#2f49bd` | link text |
| blue / green / amber / purple / orange / red | primer hues | badges, status, icons |
| danger `#b42318`, warn `#e67700`, needs `#e8590d` | | attention badges |
| add_ink `#2b8a3e`, add_soft `#e6f4e8` | | diff added |
| del_soft `#fde8e6` | | diff removed, danger button background |
| warn_soft `#fff4d6`, warn_ink `#7a5200` | | warning surfaces |
| banner / banner_ink / banner_line / danger_line | | error banners |
| toast / toast_error / toast_ink / toast_link / toast_mute | | toast set |

`accent_hover` in the table is the canonical indigo token. For other accents use
`rules::accent_hover(accent)`, which lands within a few points of the token for indigo.

## Typography

- `text::UI` 14 — chrome: bars, sidebar rows, tabs, buttons.
- `text::CONTENT` 13 — reading surfaces: timeline, composer, tables.
- `text::CODE` 12 — code, diffs, logs.
- `text::SECTION_LABEL` 11 — UPPERCASE, `mute`, tracking `SECTION_LABEL_TRACKING` (0.06).
- Fonts: system UI. Meslo Wide 105 for code only.

## Radius and depth

| Element | Radius |
|---|---|
| button, icon button | `radius::BUTTON` 7 |
| input, select, segmented | `radius::INPUT` / `radius::BUTTON` 7 |
| control, row, tool | `radius::CONTROL` 6 |
| checkbox | `radius::CHECKBOX` 4 |
| menu, popup | `radius::MENU` 8 |
| dialog, card | `radius::DIALOG` / `radius::CARD` 12 |

Buttons, inputs, selects and menu items are `size::CONTROL` 34 px tall, 28 px in the
compact density, with 14 px text. Checkbox and radio are `size::CHECK` 20 px. Shadows: `shadow_md` on cards and composer,
`shadow_lg` on menus and dialogs. No shadow on anything flat in the frame.

## Interaction states

Every clickable element has distinct **rest / hover / press / on (selected) / disabled**
states. Disabled is uniform: `opacity(0.45)`, no hover.

| Element | Rest | Hover | Press | On |
|---|---|---|---|---|
| Primary button | `accent` bg, `on_accent` text | `accent_hover` | `rules::accent_press` | — |
| Secondary button | `surface` bg + 1px `boxline` border, `ink` text | `hover` bg + `line` border | `selected` bg | — |
| Danger button | `del_soft` bg, `danger` text | `rules::danger_hover` | `rules::danger_press` | — |
| Ghost / icon button | `body` icon | `hover` bg + `ink` icon | `selected` bg | `selected` bg + `accent` icon, semibold |
| Pill / toggle | `soft` bg, `body` text | `hover` bg + `ink` text | `selected` bg | `selected` bg + `accent` text, semibold |
| Sidebar row / tab | transparent, `ink` text | `hover` bg | — | `selected` bg + `ink` semibold + 2px `accent` left bar |
| Checkbox / radio | `boxline` border 1.5px | — | — | `accent` bg + `on_accent` glyph |
| Input | `boxline` border 1px | — | — | focus: `accent` border 1.5px |

Hover on an already-selected row must not flatten it: use
`rules::selected_hover(selected, accent)` or gate hover on `!selected`.

## Spacing

`spacing::XS|SM|MD|LG|XL` = 4/6/8/10/12 px. Gaps come from this scale; no odd numbers.
Row padding and inter-row gaps carry the breathing room, not borders.

## Dark treatment

Dark palettes derive from a `Tint` (11 base colors) through fixed ratios, so any tint
stays readable:

- `hover` = surface stepped toward ink at luminance ratio 1.11
- `selected` = ratio 1.245, `line` = 1.2, `boxline` = 1.5
- `body` = ink mixed 0.4 toward mute
- `accent_hover` = accent mixed 0.14 toward white
- soft surfaces = surface mixed 0.16–0.18 toward the semantic hue
- frame sits darker than surface (chrome recedes, content lifts)

`DARK_TINT` is the canonical neutral dark. Apps may define their own `Tint` values;
`Tint::palette()` does the rest.

## Usage

```rust
use kiki_style::{rules, LIGHT};

let rest = LIGHT.accent;
let hover = rules::accent_hover(LIGHT.accent);
let press = rules::accent_press(LIGHT.accent);
```

## Crates

| Crate | Contents |
|---|---|
| `kiki-style` | Color math, tokens and state rules. No dependencies. |
| `kiki-ui` | GPUI components built on the tokens. |
| `gallery` | The demos shown on the site, compiled to WebAssembly. Not published. |

To use the crates from another project, add them as git dependencies:

```toml
kiki-style = { git = "https://github.com/vuongpa/kiki-style" }
kiki-ui = { git = "https://github.com/vuongpa/kiki-style" }
```

## Components

| Group | Components |
|---|---|
| General | button, icon button, tool, pill, link, icon, section label, ellipsis, `Fit` |
| Layout | card, divider |
| Navigation | tabs, segmented, menu |
| Data entry | checkbox, radio, switch, text input, input box, select |
| Data display | tag, badge, dot, kbd, tooltip, empty |
| Feedback | alert, progress, spinner, toast, dialog |

Components are plain functions returning GPUI elements that you chain on:

```rust
kiki_ui::init(cx);
kiki_ui::set_theme(&kiki_style::LIGHT);

button("save", ButtonKind::Primary, Sizes::default())
    .child("Save")
    .on_click(cx.listener(|this, _, _, cx| this.save(cx)));
```

Colors come from two global values, `Style` and `Tones`. `set_theme` fills both from a
`Palette`; an app with its own theme can call `set_style` and `set_tones` instead.
Icons are served by `kiki_ui::Assets`; an app with its own `AssetSource` can delegate to it.

On the web GPUI has no system fonts and resolves the default UI font to IBM Plex Sans. A web
host has to load that family with `add_fonts`, or text drawn outside its root view, such as a
tooltip, cannot find a font.

## Site

The site in `site/` documents every component with live demos. Each demo is one file under
`gallery/demos/<component>/<name>.rs`, shown on the page exactly as compiled, and listed in
`site/pages.json`. The build fails when the two disagree.

To run it locally you need a nightly toolchain with the `wasm32-unknown-unknown` target and
`wasm-bindgen-cli` 0.2.131:

```sh
rustup toolchain install nightly --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
python3 -I site/build.py
python3 -I -m http.server 8000 --bind 127.0.0.1 --directory site/dist
```

Set `KIKI_WASM_TOOLCHAIN` to use a specific nightly. CI builds with `nightly-2026-12-24`.

## License

Apache 2.0. See [LICENSE](LICENSE).

## Verification

`cargo test` checks: ink contrast ≥ 7.0 and mute ≥ 4.0 against surface/frame/popup/code,
ink ≥ 4.5 on selected and bubble, hover ≠ surface, state derivations monotonically darken
(light) or lighten (dark), and the dark frame sits below the surface in luminance.
