use std::error::Error;
use std::fs;
use std::process::Command;

use tempfile::tempdir;

#[test]
fn cli_reports_table_by_language_and_file() -> Result<(), Box<dyn Error>> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::write(root.join("a.rs"), "// comment\nfn a() {}\n")?;
    fs::write(root.join("b.py"), "# comment\nprint(1)\n")?;
    fs::write(root.join("Makefile"), "# comment\nall:\n\techo hi\n")?;

    let output = Command::new(env!("CARGO_BIN_EXE_clocr")).arg(root).output()?;
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)?;
    assert!(stdout.contains("LANGUAGE"));
    assert!(stdout.contains("Rust"));
    assert!(stdout.contains("Python"));
    assert!(stdout.contains("make"));
    assert!(stdout.contains("3 files, 0 skipped"));

    let output = Command::new(env!("CARGO_BIN_EXE_clocr"))
        .args(["--by-file", "--top", "0"])
        .arg(root)
        .output()?;
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)?;
    assert!(stdout.contains("FILE"));
    assert!(stdout.contains("a.rs"));
    assert!(stdout.contains("b.py"));
    assert!(stdout.contains("Makefile"));

    let output =
        Command::new(env!("CARGO_BIN_EXE_clocr")).args(["--top", "1"]).arg(root).output()?;
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)?;
    assert!(stdout.contains("还有 2 行"));

    Ok(())
}

#[test]
fn cli_rejects_missing_paths() -> Result<(), Box<dyn Error>> {
    let output = Command::new(env!("CARGO_BIN_EXE_clocr"))
        .arg("/definitely/not/here/clocr-missing")
        .output()?;
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr)?;
    assert!(stderr.contains("路径不存在"));
    Ok(())
}
