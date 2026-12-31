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

fn dependency(dir: &Path, registry: bool) -> io::Result<String> {
    if registry {
        // A source checkout can be ahead of the latest registry release.
        let version = include_str!("../../published.toml")
            .lines()
            .find_map(|line| line.strip_prefix("version = "))
            .ok_or_else(|| io::Error::other("missing published SDK version"))?;
        return Ok(format!("version = {version}"));
    }
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let parent = dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    let shared = sdk
        .components()
        .zip(parent.components())
        .take_while(|(a, b)| a == b)
        .count();
    // Count the new project itself. When a relative path is impossible
    // (a different Windows drive), retain a working local dependency.
    let path = if shared > 0 {
        let mut path = std::path::PathBuf::from("..");
        for _ in parent.components().skip(shared) {
            path.push("..");
        }
        path.extend(sdk.components().skip(shared));
        path
    } else {
        sdk
    };
    let path = path
        .to_str()
        .ok_or_else(|| io::Error::other("SDK path is not UTF-8"))?
        .replace('\\', "/");
    Ok(format!(
        "path = {:?}",
        path.strip_prefix("//?/").unwrap_or(&path)
    ))
}

fn create(dir: &Path, kind: &str, registry: bool) -> io::Result<()> {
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
    let source_spec = dependency(dir, registry)?;
    let note = if registry {
        "Requires the matching published elegant-ui version."
    } else {
        "This project references your local ElegantUI checkout."
    };
    let manifest = format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2024"

[workspace]

[dependencies]
elegant-ui = {{ {source_spec}, default-features = false }}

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
        format!("# {name}\n\nRun with \u{60}cargo run\u{60}. {note}\n"),
    )?;
    Ok(())
}

fn main() -> ExitCode {
    let mut args: Vec<_> = env::args().skip(1).collect();
    let local = args.iter().any(|arg| arg == "--local");
    let registry = args.iter().any(|arg| arg == "--registry");
    if local && registry {
        eprintln!("Choose either --local or --registry.");
        return ExitCode::FAILURE;
    }
    args.retain(|arg| arg != "--registry" && arg != "--local");
    if args.is_empty() || args[0] == "--help" || args.len() > 2 {
        println!("elegant-new <new-directory> [settings|themed|workbench] [--local|--registry]");
        println!("Inside the ElegantUI checkout, cargo new-ui accepts the same arguments.");
        return if args.len() > 2 {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        };
    }
    let kind = args.get(1).map_or("settings", String::as_str);
    match create(Path::new(&args[0]), kind, registry) {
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
    fn portable_templates_do_not_embed_checkout_paths() {
        let local = dependency(Path::new("sample"), false).unwrap();
        assert!(local.starts_with("path = \".."));
        let portable = dependency(Path::new("sample"), true).unwrap();
        assert!(portable.starts_with("version = "));
        for template_name in ["settings", "themed", "workbench"] {
            assert!(template(template_name).unwrap().contains("fn main()"));
        }
    }

    #[test]
    fn exclusive_destination_and_invalid_arguments() {
        let dir = env::temp_dir().join(format!("elegant-new-{}", std::process::id()));
        assert!(create(&dir, "missing", false).is_err());
        assert!(create(&dir, "settings", false).is_ok());
        assert_eq!(
            create(&dir, "themed", false).unwrap_err().kind(),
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
