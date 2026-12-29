# kiki-style

KiKi modern is a desktop design system: two chrome layers, soft borders, shadows only on
floating elements, and a full interaction-state set for every clickable element. This crate
packages the color math, the canonical tokens, and the state rules so every app shares one
look without copying theme files around.

Zero dependencies. Pure Rust. `cargo test` verifies contrast.

## Layers

- **Frame** — outer chrome (top bar, sidebar, tab bar, status bar) sits on `frame`
  (`#f6f7f9` family). Flat. Layers separate by tone and spacing, not by drawing a border
  everywhere.
- **Surface** — content sits on `surface` (`#ffffff`). Popups, menus, dialogs, and cards
  float above it on `popup` with a shadow.
- **Depth rule** — shadow only on floating elements. Flat elements inside the frame get no
  shadow.

## Tokens (LIGHT)

| Token | Value | Use |
|---|---|---|
| surface | `#ffffff` | content, popup |
| frame | `#f6f7f9` | outer chrome |
| soft | `#edf0f4` | secondary hover, pills |
| hover | `#e0e5ec` | row/button hover |
| selected | `#e0e7ff` | selected row (accent tint) |
| bubble | `#f2f6ff` | agent/message bubbles |
| code | `#f6f8fa` | code block background |
| ink | `#1a1c20` | primary text |
| body | `#3c414c` | content text |
| mute | `#667085` | secondary text, timestamps |
| line | `#dce0e7` | soft border (rows, dividers) |
| boxline | `#c2c8d2` | box/card border, unchecked controls |
| check | `#8b94a6` | unchecked checkbox/radio border |
| accent | `#4263eb` | primary button, links, focus |
| accent_hover | `#3450c4` | primary hover (hand-tuned token) |
| on_accent | `#ffffff` | text/glyph on accent |
| link | `#3b5bdb` | link text |
| blue / green / amber / purple / orange / red | primer hues | badges, status, icons |
| danger `#c92a2a`, warn `#e67700`, needs `#e8590d` | | attention badges |
| add_ink `#2b8a3e`, add_soft `#e6f4e8` | | diff added |
| del_soft `#fbe9e9` | | diff removed, danger button background |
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
| control, input, row, tool | `radius::CONTROL` 6 |
| checkbox | `radius::CHECKBOX` 4 |
| menu, popup | `radius::MENU` 8 |
| dialog, card | `radius::DIALOG` / `radius::CARD` 12 |

Control heights 26–29 px, input 29 px. Shadows: `shadow_md` on cards and composer,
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
| Checkbox / radio | `check` border 1.5px | — | — | `accent` bg + `on_accent` glyph |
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
| `kiki-ui` | GPUI widgets built on the tokens: buttons, icon buttons, toggles, pills, checkboxes, radios, input boxes, cards, links, spinner, shortcut labels, and the `Fit` element. |

`kiki-ui` reads its colors from one `Style` value. Map your theme to it once at startup:

```rust
kiki_ui::set_style(my_style);
```

To use the crates from another project, add them as git dependencies:

```toml
kiki-style = { git = "https://github.com/vuongpa/kiki-style" }
kiki-ui = { git = "https://github.com/vuongpa/kiki-style" }
```

## License

Apache 2.0. See [LICENSE](LICENSE).

## Verification

`cargo test` checks: ink contrast ≥ 7.0 and mute ≥ 4.0 against surface/frame/popup/code,
ink ≥ 4.5 on selected and bubble, hover ≠ surface, state derivations monotonically darken
(light) or lighten (dark), and the dark frame sits below the surface in luminance.
