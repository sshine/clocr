mod args;
mod progress;

use clap::Parser;

use crate::args::Args;
use crate::progress::Progress;
use clocr::{Error, Report, ReportOptions, ScanOptions, Scanner};

#[cfg(not(target_env = "musl"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<(), Error> {
    let args = Args::parse();
    let root = args.path();

    if !root.exists() {
        return Err(Error::missing(&root));
    }

    let progress = Progress::new();
    let scanner = Scanner::new(ScanOptions::default());
    let scan = scanner.scan_with(&root, |path| {
        progress.report(path);
        progress.advance();
    })?;

    progress.finish(scan.files());

    let report = Report::new(root, scan);
    let options = ReportOptions { top: args.top, by_file: args.by_file };
    let mut stdout = std::io::stdout().lock();
    report.render_table(&options, &mut stdout).map_err(Error::write)?;

    Ok(())
}
