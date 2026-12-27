//! Dependency-free generator. The tested examples are the source of truth.
use std::{env, fs, io, path::Path, process::ExitCode};

fn template(kind: &str) -> Option<&'static str> {
    match kind {
        "settings" => Some(include_str!("../../../examples/minimal.rs")),
        "themed" => Some(include_str!("../../../examples/themed.rs")),
        "workbench" => Some(include_str!("../../../examples/workbench.rs")),
        _ => None,
    }
}

fn create(dir: &Path, kind: &str) -> io::Result<()> {
    let name = dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| io::Error::other("missing project name"))?;
    let source = template(kind).ok_or_else(|| io::Error::other("unknown template"))?;
    if !name.starts_with(|c: char| c.is_ascii_alphabetic())
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(io::Error::other(
            "use an ASCII project name beginning with a letter",
        ));
    }
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let sdk = sdk
        .to_str()
        .ok_or_else(|| io::Error::other("SDK path is not UTF-8"))?
        .replace('\\', "/");
    let manifest = format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2024"

[workspace]

[dependencies]
elegant-ui = {{ path = {sdk:?}, default-features = false }}

[profile.dev]
debug = 0
"#
    );
    // Do not open any file until an exclusive directory creation succeeds.
    fs::create_dir(dir)?;
    fs::create_dir(dir.join("src"))?;
    fs::write(dir.join("Cargo.toml"), manifest)?;
    fs::write(dir.join("src/main.rs"), source)?;
    fs::write(dir.join(".gitignore"), "/target/\n")?;
    fs::write(
        dir.join("README.md"),
        format!(
            "# {name}\n\nRun with \u{60}cargo run\u{60}. This project references your local ElegantUI checkout.\n"
        ),
    )?;
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args.len() > 2 {
        println!("cargo new-ui <new-directory> [settings|themed|workbench]");
        return if args.len() > 2 {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        };
    }
    let kind = args.get(1).map_or("settings", String::as_str);
    match create(Path::new(&args[0]), kind) {
        Ok(()) => {
            println!(
                "Created {} ({kind}). Run cargo run --manifest-path \"{}/Cargo.toml\"",
                args[0], args[0]
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Could not create {}: {e}", args[0]);
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusive_destination_and_invalid_arguments() {
        let dir = env::temp_dir().join(format!("elegant-new-{}", std::process::id()));
        assert!(create(&dir, "missing").is_err());
        assert!(create(&dir, "settings").is_ok());
        assert_eq!(
            create(&dir, "themed").unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(
            fs::read_to_string(dir.join("src/main.rs")).unwrap(),
            template("settings").unwrap()
        );
        for file in ["src/main.rs", "Cargo.toml", ".gitignore", "README.md"] {
            fs::remove_file(dir.join(file)).unwrap();
        }
        fs::remove_dir(dir.join("src")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
