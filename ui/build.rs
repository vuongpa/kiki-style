use std::env;
use std::fs;
use std::path::PathBuf;

const STYLES: [&str; 4] = ["regular", "bold", "fill", "duotone"];
const SPINNERS: [&str; 2] = ["arc", "ring"];

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    println!("cargo::rerun-if-changed=icons.txt");
    println!("cargo::rerun-if-changed=assets/icons");
    let table = fs::read_to_string(root.join("icons.txt")).expect("icons.txt");
    let mut icons: Vec<(&str, &str, &str)> = table
        .lines()
        .map(|line| {
            let mut columns = line.split(' ');
            let name = columns.next().expect("icon name");
            let source = columns.next().expect("icon source");
            (name, source, columns.next().unwrap_or("regular"))
        })
        .collect();
    icons.sort_unstable();

    let mut code = String::from("const NAMES: &[&str] = &[\n");
    for (name, _, _) in &icons {
        code.push_str(&format!("    {name:?},\n"));
    }
    code.push_str("];\n\nconst ICONS: &[(&str, &[u8])] = &[\n");
    icons.extend(SPINNERS.map(|name| (name, name, "regular")));
    for style in STYLES {
        for &(name, source, weight) in &icons {
            let key = match style {
                "regular" => name.to_owned(),
                _ => format!("{style}/{name}"),
            };
            let folder = if SPINNERS.contains(&name) {
                "spinner"
            } else if style == "regular" {
                weight
            } else {
                style
            };
            let file = root.join(format!("assets/icons/{folder}/{source}.svg"));
            code.push_str(&format!("    ({key:?}, include_bytes!({file:?})),\n"));
        }
    }
    code.push_str("];\n");

    let out = PathBuf::from(env::var("OUT_DIR").expect("out dir"));
    fs::write(out.join("icons.rs"), code).expect("write icons.rs");
}
