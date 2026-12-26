use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    let (output, forwarded) = options(args)?;
    let args = serde_json::to_string(&forwarded).map_err(|e| e.to_string())?;
    let base = std::path::absolute(root.join(output)).map_err(|e| e.to_string())?;
    fs::create_dir_all(&base).map_err(|e| format!("{}: {e}", base.display()))?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let out = base.join(format!("run-{nanos}-{}", std::process::id()));
    fs::create_dir(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let home = out.join("home");
    fs::create_dir(&home).map_err(|e| format!("{}: {e}", home.display()))?;
    println!("GUI preview: {}", out.display());

    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut test = Command::new(cargo);
    test.current_dir(root)
        .args(["test", "--offline", "--locked", "-p", "rustyard", "--bin", "rustyard"]);
    for package in [
        "tiny-skia",
        "tiny-skia-path",
        "iced_tiny_skia",
        "iced_graphics",
        "cosmic-text",
        "fdeflate",
        "png",
    ] {
        test.arg("--config")
            .arg(format!("profile.test.package.{package}.opt-level=2"));
    }
    let status = test
        .args([
            "--",
            "gui::flow_tests::preview::run",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env_remove("RUSTYARD_INDEX")
        .env_remove("RUSTYARD_LANG")
        .env("RUSTYARD_HOME", &home)
        .env("RUSTYARD_PREVIEW_OUT", &out)
        .env("RUSTYARD_PREVIEW_ARGS", args)
        .status();
    fs::remove_dir_all(&home).map_err(|e| format!("{}: {e}", home.display()))?;
    let status = status.map_err(|e| format!("cargo test: {e}"))?;
    if !status.success() {
        return Err(format!("GUI preview failed ({status}): {}", out.display()));
    }
    if !out.join("success.json").is_file() {
        return Err(format!("GUI preview did not finish: {}", out.display()));
    }
    Ok(())
}

fn options<'a>(args: &[&'a str]) -> Result<(&'a str, Vec<&'a str>), String> {
    let mut out = None;
    let mut forwarded = Vec::new();
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        let value = if arg == "--out" {
            args.next()
                .filter(|v| !v.starts_with('-'))
                .ok_or("--out needs a directory")?
        } else if let Some(value) = arg.strip_prefix("--out=") {
            value
        } else {
            forwarded.push(arg);
            continue;
        };
        if value.is_empty() || out.replace(value).is_some() {
            return Err("give --out a single nonempty directory".into());
        }
    }
    Ok((out.unwrap_or("target/gui-preview"), forwarded))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_output_directory_is_consumed() {
        let args = [
            "--scenario",
            "language-switch",
            "--out",
            "my previews",
            "--theme",
            "dark",
        ];
        let (out, forwarded) = options(&args).unwrap();
        assert_eq!(out, "my previews");
        assert_eq!(forwarded, ["--scenario", "language-switch", "--theme", "dark"]);
        assert_eq!(options(&["--out=кадры"]).unwrap().0, "кадры");
        assert_eq!(options(&[]).unwrap().0, "target/gui-preview");
        assert!(options(&["--out", "--matrix"]).is_err());
        assert!(options(&["--out="]).is_err());
        assert!(options(&["--out", "a", "--out=b"]).is_err());
    }
}
