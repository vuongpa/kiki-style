use std::env;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir")).join("demos");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    for folder in fs::read_dir(&root).expect("demos folder") {
        let folder = folder.expect("demo folder").path();
        println!("cargo:rerun-if-changed={}", folder.display());
        for file in fs::read_dir(&folder).expect("component folder") {
            files.push(file.expect("demo file").path());
        }
    }
    files.sort();
    let mut modules = String::new();
    let mut entries = String::new();
    for path in files {
        let name = path.file_stem().expect("file name").to_string_lossy();
        let component = path
            .parent()
            .and_then(|folder| folder.file_name())
            .expect("component name")
            .to_string_lossy();
        let module = format!("{component}__{name}").replace('-', "_");
        writeln!(modules, "#[path = {path:?}]\nmod {module};").expect("write module");
        writeln!(
            entries,
            "    (\"{component}/{name}\", |cx| cx.new(|_| -> {module}::Demo {{ Default::default() }}).into()),"
        )
        .expect("write entry");
    }
    let source = format!(
        "{modules}\ntype Build = fn(&mut App) -> AnyView;\n\npub const DEMOS: &[(&str, Build)] = &[\n{entries}];\n"
    );
    let out = PathBuf::from(env::var("OUT_DIR").expect("out dir")).join("registry.rs");
    fs::write(out, source).expect("write registry");
}
