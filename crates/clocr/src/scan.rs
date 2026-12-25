use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;

use crossbeam_channel::Receiver;

use crate::content::decode_text;
use crate::count::count_lines;
use crate::error::Error;
use crate::language::LanguageRegistry;
use crate::walk::Walker;

/// Options controlling which files are visited and counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanOptions {
    /// Number of worker threads. Zero is treated as one.
    pub threads: usize,
    /// Include dotfiles and dot-directories (VCS metadata is always excluded).
    pub include_hidden: bool,
    /// Honor `.gitignore`, `.ignore`, and related ignore files.
    pub respect_gitignore: bool,
    /// Omit zero-byte files, as `cloc` does.
    pub skip_empty: bool,
    /// Omit files whose content is identical to an earlier file, as `cloc` does.
    pub deduplicate: bool,
    /// Follow symbolic links while walking.
    pub follow_links: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            threads: thread::available_parallelism().map_or(1, |count| count.get()),
            include_hidden: true,
            respect_gitignore: false,
            skip_empty: true,
            deduplicate: true,
            follow_links: false,
        }
    }
}

/// Statistics for a single source file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStat {
    pub path: PathBuf,
    pub language: &'static str,
    pub bytes: u64,
    pub blank: usize,
    pub comment: usize,
    pub code: usize,
}

/// Aggregate result of scanning a path.
#[derive(Clone, Debug, Default)]
pub struct ScanResult {
    stats: Vec<FileStat>,
    skipped: usize,
    unsupported: usize,
    empty: usize,
    duplicates: usize,
    dir_errors: usize,
}

impl ScanResult {
    pub fn stats(&self) -> &[FileStat] {
        &self.stats
    }

    pub fn files(&self) -> usize {
        self.stats.len()
    }

    pub fn skipped(&self) -> usize {
        self.skipped
    }

    pub fn unsupported(&self) -> usize {
        self.unsupported
    }

    pub fn empty(&self) -> usize {
        self.empty
    }

    pub fn duplicates(&self) -> usize {
        self.duplicates
    }

    pub fn dir_errors(&self) -> usize {
        self.dir_errors
    }

    fn absorb(&mut self, worker: WorkerTotals) {
        self.stats.extend(worker.stats);
        self.skipped += worker.skipped;
        self.unsupported += worker.unsupported;
        self.empty += worker.empty;
        self.duplicates += worker.duplicates;
    }

    fn with_dir_errors(mut self, dir_errors: usize) -> Self {
        self.dir_errors = dir_errors;
        self
    }
}

#[derive(Default)]
struct WorkerTotals {
    stats: Vec<FileStat>,
    skipped: usize,
    unsupported: usize,
    empty: usize,
    duplicates: usize,
}

pub struct Scanner {
    options: ScanOptions,
}

impl Scanner {
    pub fn new(options: ScanOptions) -> Self {
        Self { options }
    }

    pub fn options(&self) -> &ScanOptions {
        &self.options
    }

    pub fn scan(&self, root: impl AsRef<Path>) -> Result<ScanResult, Error> {
        self.scan_with(root, |_| {})
    }

    /// Scan `root`, invoking `on_file` for every discovered path.
    pub fn scan_with<F>(&self, root: impl AsRef<Path>, on_file: F) -> Result<ScanResult, Error>
    where
        F: Fn(&Path) + Sync,
    {
        let root = root.as_ref();
        if !root.exists() {
            return Err(Error::missing(root));
        }

        let walker = Walker::new(
            root,
            self.options.include_hidden,
            self.options.respect_gitignore,
            self.options.follow_links,
        );
        let files = walker.files();
        let threads = self.options.threads.max(1);
        let dedupe = self.options.deduplicate.then(|| Mutex::new(HashSet::<[u8; 32]>::new()));
        let dedupe_ref = dedupe.as_ref();

        thread::scope(|scope| -> Result<ScanResult, Error> {
            let walker = scope.spawn(move || walker.run());
            let handles = (0..threads)
                .map(|_| {
                    let files = files.clone();
                    let on_file = &on_file;
                    scope.spawn(move || self.consume(files, on_file, dedupe_ref))
                })
                .collect::<Vec<_>>();

            let mut result = ScanResult::default();
            for handle in handles {
                let worker = handle.join().map_err(|_| Error::thread())?;
                result.absorb(worker);
            }

            let dir_errors = walker.join().map_err(|_| Error::thread())?;
            Ok(result.with_dir_errors(dir_errors))
        })
    }

    fn consume<F>(
        &self,
        files: Receiver<PathBuf>,
        on_file: &F,
        dedupe: Option<&Mutex<HashSet<[u8; 32]>>>,
    ) -> WorkerTotals
    where
        F: Fn(&Path) + Sync,
    {
        let mut totals = WorkerTotals::default();

        for path in files.iter() {
            on_file(&path);

            match read_file(&path, self.options.skip_empty, dedupe.is_some()) {
                Ok(FileRead::Empty) => totals.empty += 1,
                Ok(FileRead::Stat { stat, hash }) => {
                    if let Some((seen, hash)) = dedupe.zip(hash) {
                        let mut seen = seen.lock().unwrap_or_else(|poison| poison.into_inner());
                        if !seen.insert(hash) {
                            totals.duplicates += 1;
                            continue;
                        }
                    }
                    totals.stats.push(stat);
                },
                Err(Error::Unsupported { .. }) => totals.unsupported += 1,
                Err(_) => totals.skipped += 1,
            }
        }

        totals
    }
}

enum FileRead {
    Empty,
    Stat { stat: FileStat, hash: Option<[u8; 32]> },
}

fn read_file(path: &Path, skip_empty: bool, dedupe: bool) -> Result<FileRead, Error> {
    let registry = LanguageRegistry::builtin();
    let language = match registry.by_path(path) {
        Some(language) => language,
        None => {
            let prefix = read_prefix(path)?;
            registry.by_shebang(&prefix).ok_or_else(|| Error::unsupported(path))?
        },
    };

    let bytes = fs::read(path).map_err(|source| Error::read_file(path, source))?;
    if bytes.is_empty() && skip_empty {
        return Ok(FileRead::Empty);
    }

    let content = decode_text(&bytes).ok_or_else(|| Error::not_text(path))?;
    let stats = count_lines(&content, language);
    let hash = dedupe.then(|| *blake3::hash(&bytes).as_bytes());

    Ok(FileRead::Stat {
        stat: FileStat {
            path: path.to_path_buf(),
            language: language.name,
            bytes: bytes.len() as u64,
            blank: stats.blank,
            comment: stats.comment,
            code: stats.code,
        },
        hash,
    })
}

fn read_prefix(path: &Path) -> Result<Vec<u8>, Error> {
    let mut file = fs::File::open(path).map_err(|source| Error::read_file(path, source))?;
    let mut buffer = [0u8; 512];
    let read = file.read(&mut buffer).map_err(|source| Error::read_file(path, source))?;
    Ok(buffer[..read].to_vec())
}
