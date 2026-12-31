use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, root: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect(&path, root, files);
        } else {
            files.push(path);
        }
    }
    let _ = root;
}

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let assets = manifest_dir.join("../ui/assets");
    let mut files = Vec::new();
    for sub in ["cards", "symbols", "table"] {
        let dir = assets.join(sub);
        println!("cargo:rerun-if-changed={}", dir.display());
        collect(&dir, &assets, &mut files);
    }
    files.sort_by_key(|path| {
        path.strip_prefix(&assets).map_or_default(|rel| rel.to_string_lossy().into_owned())
    });
    let mut text = String::from("pub(super) static FILES: &[(&str, &[u8])] = &[\n");
    for file in &files {
        println!("cargo:rerun-if-changed={}", file.display());
        let Ok(rel) = file.strip_prefix(&assets) else {
            continue;
        };
        let key = rel.to_string_lossy().replace('\\', "/");
        let _ = writeln!(
            text,
            "({key:?}, include_bytes!({:?})),",
            file.to_string_lossy()
        );
    }
    text.push_str("];\n");
    let Ok(out_dir) = std::env::var("OUT_DIR") else {
        return;
    };
    let _ = fs::write(Path::new(&out_dir).join("embedded_files.rs"), text);
}
