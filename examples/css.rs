use kiki_style::{LIGHT, Palette, dark, rules};

fn block(selector: &str, palette: Palette) -> String {
    let tokens = [
        ("surface", palette.surface),
        ("frame", palette.frame),
        ("popup", palette.popup),
        ("soft", palette.soft),
        ("hover", palette.hover),
        ("selected", palette.selected),
        ("code", palette.code),
        ("ink", palette.ink),
        ("body", palette.body),
        ("mute", palette.mute),
        ("line", palette.line),
        ("boxline", palette.boxline),
        ("accent", palette.accent),
        ("accent-hover", palette.accent_hover),
        ("on-accent", palette.on_accent),
        ("link", palette.link),
        ("blue", palette.blue),
        ("green", palette.add_ink),
        ("amber", palette.warn),
        ("purple", palette.purple),
    ];
    let body: String = tokens
        .iter()
        .map(|(name, color)| format!("  --{name}: #{:06x};\n", color.0))
        .collect();
    format!("{selector} {{\n{body}}}\n")
}

fn main() {
    print!("{}", block(":root", LIGHT));
    print!("{}", block(":root[data-theme=\"dark\"]", dark()));
    println!(
        ":root {{\n  --radius-control: {}px;\n  --radius-button: {}px;\n  --radius-menu: {}px;\n  --radius-card: {}px;\n}}",
        rules::radius::CONTROL,
        rules::radius::BUTTON,
        rules::radius::MENU,
        rules::radius::CARD,
    );
}
