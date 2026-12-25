use std::error::Error;
use std::fs;
use std::path::Path;

use clocr::{Report, ReportOptions, ScanOptions, Scanner};
use tempfile::tempdir;

#[test]
fn default_scanning_matches_cloc_accounting() -> Result<(), Box<dyn Error>> {
    let dir = tempdir()?;
    let root = dir.path();

    fs::create_dir_all(root.join(".github"))?;
    fs::write(root.join(".github/ci.rs"), "// hidden count\nfn main() {}\n")?;

    fs::create_dir_all(root.join(".git"))?;
    fs::write(root.join(".git/internal.rs"), "fn ignored() {}\n")?;

    fs::write(root.join(".gitignore"), "ignored.rs\n")?;
    fs::write(root.join("ignored.rs"), "fn listed_in_gitignore() {}\n")?;

    fs::create_dir_all(root.join("dup"))?;
    fs::write(root.join("dup/a.rs"), "fn duplicate() {}\n")?;
    fs::write(root.join("dup/b.rs"), "fn duplicate() {}\n")?;

    fs::write(root.join("empty.py"), "")?;
    fs::write(root.join("Makefile"), "# note\nall:\n\techo hi\n")?;
    fs::write(root.join("Dockerfile"), "# note\nFROM scratch\n")?;
    fs::write(root.join("justfile"), "# note\ndemo:\n\techo hi\n")?;
    fs::write(root.join(".code-workspace"), "{\"folders\": []}\n")?;
    fs::write(root.join(".editorconfig"), "# comment\nroot = true\n")?;
    fs::write(root.join(".clang-format"), "# comment\nColumnLimit: 80\n")?;
    fs::write(root.join("script"), "#!/usr/bin/env bash\n# note\necho hi\n")?;
    fs::write(root.join("binary.rs"), b"fn main() {}\0")?;

    let result = Scanner::new(ScanOptions::default()).scan(root)?;

    assert_eq!(result.skipped(), 1, "binary file should be skipped");
    assert_eq!(result.empty(), 1, "empty file should be omitted by default");
    assert_eq!(result.duplicates(), 1, "identical file should be deduplicated");
    assert_eq!(result.unsupported(), 1, ".gitignore has no language");

    let languages = result.stats().iter().map(|stat| stat.language).collect::<Vec<_>>();
    for expected in [
        "Rust",
        "make",
        "Dockerfile",
        "Justfile",
        "VSCode Workspace",
        "INI",
        "YAML",
        "Bourne Again Shell",
    ] {
        assert!(languages.contains(&expected), "missing language {expected}");
    }
    assert_eq!(languages.iter().filter(|language| **language == "Rust").count(), 3);
    assert!(!result.stats().iter().any(|stat| stat.path.ends_with(".git/internal.rs")));
    assert_eq!(
        result.stats().iter().find(|stat| stat.path.ends_with("Makefile")).map(|stat| (
            stat.blank,
            stat.comment,
            stat.code
        )),
        Some((0, 1, 2))
    );

    Ok(())
}

#[test]
fn scan_options_can_toggle_hidden_gitignore_empty_and_duplicate_rules() -> Result<(), Box<dyn Error>>
{
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir_all(root.join(".github"))?;
    fs::write(root.join(".github/ci.rs"), "fn main() {}\n")?;
    fs::write(root.join(".gitignore"), "ignored.rs\n")?;
    fs::write(root.join("ignored.rs"), "fn listed() {}\n")?;
    fs::write(root.join("empty.py"), "")?;
    fs::write(root.join("a.rs"), "fn duplicate() {}\n")?;
    fs::write(root.join("b.rs"), "fn duplicate() {}\n")?;

    let options = ScanOptions {
        include_hidden: false,
        respect_gitignore: true,
        skip_empty: false,
        deduplicate: false,
        ..ScanOptions::default()
    };
    let result = Scanner::new(options).scan(root)?;

    assert_eq!(result.files(), 3, "a.rs, b.rs, and empty.py");
    assert_eq!(result.empty(), 0);
    assert_eq!(result.duplicates(), 0);
    assert!(result.stats().iter().any(|stat| stat.path.ends_with("empty.py")));
    assert_eq!(result.stats().iter().filter(|stat| stat.language == "Rust").count(), 2);
    assert!(!result.stats().iter().any(|stat| stat.path.ends_with(".github/ci.rs")));

    Ok(())
}

#[test]
fn report_renders_deterministic_table_and_by_file() -> Result<(), Box<dyn Error>> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::write(root.join("a.rs"), "// comment\nfn a() {}\n")?;
    fs::write(root.join("b.py"), "# comment\nprint(1)\n")?;

    let scan = Scanner::new(ScanOptions::default()).scan(root)?;
    let report = Report::new(root, scan);

    let mut by_language = Vec::new();
    report.render_table(&ReportOptions::default(), &mut by_language)?;
    let text = String::from_utf8(by_language)?;
    assert!(text.contains("LANGUAGE"));
    assert!(text.contains("Rust"));
    assert!(text.contains("Python"));
    assert!(text.contains("2 files, 0 skipped"));

    let mut by_file = Vec::new();
    report.render_table(&ReportOptions { top: 0, by_file: true }, &mut by_file)?;
    let text = String::from_utf8(by_file)?;
    assert!(text.contains("FILE"));
    assert!(text.contains("a.rs"));
    assert!(text.contains("b.py"));
    assert!(text.contains("Total"));

    assert_eq!(report.rows(false).len(), 2);
    assert_eq!(report.rows(true).len(), 2);

    Ok(())
}

#[test]
fn scans_a_single_file_and_missing_path_errors() -> Result<(), Box<dyn Error>> {
    let dir = tempdir()?;
    let file = dir.path().join("one.rs");
    fs::write(&file, "fn main() {}\n")?;

    let result = Scanner::new(ScanOptions::default()).scan(&file)?;
    assert_eq!(result.files(), 1);
    assert_eq!(result.stats()[0].language, "Rust");

    let missing = Path::new("/definitely/not/here/clocr-missing");
    assert!(Scanner::new(ScanOptions::default()).scan(missing).is_err());
    Ok(())
}
