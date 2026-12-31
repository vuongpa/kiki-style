<img src="site/logo.svg" width="96" alt="KiKi logo">

# kiki-style

KiKi modern is a desktop design system: neutral black and white, two chrome layers, 1px dividers,
shadows only on floating elements, and a full interaction-state set for every clickable element.
This crate packages the color math, the canonical tokens, and the state rules so every app shares
one look without copying theme files around.

`kiki-style` has zero dependencies and is pure Rust; `cargo test` verifies contrast.
`kiki-ui` turns the tokens into GPUI components.

Live components and docs: <https://vuongpa.github.io/kiki-style/>

## Look

- **Neutral** - background and text have no hue. The accent is black in light and white in dark.
- **Colour carries meaning** - errors, work that needs an answer, connecting states, diffs,
  syntax and charts. Nothing else is tinted.
- **Icons** - Phosphor in regular weight, drawn in the text colour. The active one is filled.
  Model and vendor logos keep their brand colour.
- **Flat** - no gradients on the interface, no washed-out grey text or icons.
- **Weight** - buttons, tabs and selected rows are not bold.
- **Dialogs** - anchored near the top of the window, so a change of content height never moves
  their top edge. Give a dialog whose content changes a fixed height.

## Layers

- **Frame** - outer chrome (top bar, sidebar, tab bar, status bar) sits on `frame`
  (`#f4f4f5`). Flat, with a visible 1px `line` between areas.
- **Surface** - content sits on `surface` (`#ffffff`). Popups, menus, dialogs, and cards
  float above it on `popup` with a shadow.
- **Depth rule** - shadow only on floating elements. Flat elements inside the frame get no
  shadow.

## Tokens

| Token | Light | Dark | Use |
|---|---|---|---|
| surface | `#ffffff` | `#1d1e22` | content |
| frame | `#f4f4f5` | `#141518` | outer chrome |
| popup | `#ffffff` | `#25262b` | menus, dialogs, cards |
| soft | `#f0f0f1` | `#27292f` | pills, tracks |
| hover | `#e9e9eb` | `#2d2f36` | row and button hover |
| selected | `#e2e2e5` | `#35353b` | selected row |
| bubble | `#f4f4f5` | `#2a2a2f` | message bubbles |
| code | `#f7f7f8` | `#17181b` | code block background |
| ink, body | `#141416` | `#f0f1f3` | text and icons |
| mute | `#3f3f46` | `#e4e4e7` | secondary text, timestamps |
| line | `#dedee2` | `#33353c` | dividers |
| boxline | `#c0c0c6` | `#4a4d57` | input and card border |
| check | `#6b6b73` | `#9a9ea8` | unchecked checkbox and radio border |
| accent | `#1f1f23` | `#e4e4e7` | primary button, focus, active tab |
| accent_hover | `#3c3c42` | `#fafafa` | primary hover |
| on_accent | `#ffffff` | `#18181b` | text and glyph on accent |
| link | `#1f1f23` | `#fafafa` | underlined link text |
| blue, green, amber, purple, orange, red | | | syntax, charts, status |
| danger | `#c92a2a` | `#ff8f85` | errors and destructive actions |
| warn, needs | `#e67700`, `#e8590d` | `#ffd43b`, `#ff922b` | needs attention |
| add_ink, add_soft, del_soft | | | diffs; `del_soft` also backs danger buttons |
| warn_soft, warn_ink | | | warning surfaces |
| banner, banner_ink, banner_line, danger_line | | | error banners |
| toast, toast_error, toast_ink, toast_link, toast_mute | | | toasts |

## Typography

- `text::UI` 14 - chrome: bars, sidebar rows, tabs, buttons.
- `text::CONTENT` 13 - reading surfaces: timeline, composer, tables.
- `text::CODE` 12 - code, diffs, logs.
- `text::SECTION_LABEL` 11 - UPPERCASE, `mute`, tracking `SECTION_LABEL_TRACKING` (0.06).
- Fonts: system UI. Meslo Wide 105 for code only.

## Radius and depth

| Element | Radius |
|---|---|
| button, icon button, segmented | `radius::BUTTON` 7 |
| input, select, tool | `radius::INPUT` 7 |
| control, row | `radius::CONTROL` 6 |
| checkbox | `radius::CHECKBOX` 4 |
| menu, popup | `radius::MENU` 8 |
| dialog, card | `radius::DIALOG` / `radius::CARD` 12 |

Buttons, inputs, selects and menu items are `size::CONTROL` 31 px tall, 25 px in the
compact density, with 14 px text. Checkbox and radio are `size::CHECK` 18 px. A dialog sits
`size::DIALOG_TOP` 72 px below the top, or a tenth of a short window. Shadows: `shadow_md`
on cards, `shadow_lg` on menus and dialogs. No shadow on anything flat in the frame.

## Interaction states

Every clickable element has distinct **rest / hover / press / on (selected) / disabled**
states. Disabled is uniform: `opacity(0.45)`, no hover.

| Element | Rest | Hover | Press | On |
|---|---|---|---|---|
| Primary button | `accent` bg, `on_accent` text | `accent_hover` | accent mixed toward `on_accent` | - |
| Secondary button | `surface` bg + 1px `boxline` border, `ink` text | `hover` bg + `line` border | `selected` bg | - |
| Danger button | `del_soft` bg, `danger` text | `rules::danger_hover` | `rules::danger_press` | - |
| Ghost / icon button | `ink` icon | `hover` bg | `selected` bg | `selected` bg + filled icon |
| Pill / toggle | `soft` bg, `body` text | `hover` bg + `ink` text | `selected` bg | `selected` bg + `accent` text |
| Sidebar row | transparent, `ink` text | `hover` bg | - | `selected` bg |
| Tab | `mute` text | `hover` bg + `ink` text | `selected` bg | `ink` text + 3px `accent` underline |
| Checkbox / radio | 1.5px border | - | - | `accent` bg + `on_accent` glyph |
| Input | 1px `boxline` border | - | - | focus: `accent` border |

Hover on an already-selected row must not flatten it: use
`rules::selected_hover(selected, accent)` or gate hover on `!selected`.

## Spacing

`spacing::XS|SM|MD|LG|XL` = 4/6/8/10/12 px. Gaps come from this scale; no odd numbers.
Row padding and inter-row gaps carry the breathing room, not borders.

## Dark

`dark()` is a fixed neutral palette, not a filter over the light one. The frame sits darker
than the surface, so chrome recedes and content lifts, and the accent turns white.

## Usage

```rust
use kiki_style::{rules, LIGHT};

let rest = LIGHT.accent;
let hover = rules::accent_hover(LIGHT.accent);
let press = rules::accent_press(LIGHT.accent);
```

Both darken a coloured accent and lighten a near-black one.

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
ink ≥ 4.5 on selected and bubble, `on_accent` ≥ 4.5 on accent, hover ≠ surface, hover and press
move away from the accent in order, and the dark frame sits below the surface in luminance.
