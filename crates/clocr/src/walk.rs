use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crossbeam_channel::{Receiver, Sender, bounded};
use ignore::{WalkBuilder, WalkParallel, WalkState};

pub struct Walker {
    inner: WalkParallel,
    tx: Sender<PathBuf>,
    rx: Receiver<PathBuf>,
}

impl Walker {
    pub fn new(
        path: impl AsRef<Path>,
        include_hidden: bool,
        respect_gitignore: bool,
        follow_links: bool,
    ) -> Self {
        let mut builder = WalkBuilder::new(path.as_ref());
        builder.hidden(!include_hidden);
        builder.ignore(respect_gitignore);
        builder.git_ignore(respect_gitignore);
        builder.git_global(respect_gitignore);
        builder.git_exclude(respect_gitignore);
        builder.require_git(false);
        builder.parents(respect_gitignore);
        builder.follow_links(follow_links);
        builder.threads(2);
        builder.filter_entry(|entry| {
            if let Some(name) = entry.file_name().to_str() {
                if matches!(name, ".git" | ".hg" | ".svn" | ".bzr" | "_darcs") {
                    return false;
                }
            }
            true
        });
        let inner = builder.build_parallel();
        let (tx, rx) = bounded(256);

        Self { inner, tx, rx }
    }

    pub fn files(&self) -> Receiver<PathBuf> {
        self.rx.clone()
    }

    pub fn run(self) -> usize {
        let Self { inner, tx, rx: _ } = self;
        let failed = AtomicUsize::new(0);
        let failed_ref = &failed;

        inner.run(|| {
            Box::new(|entry| {
                let Ok(entry) = entry else {
                    failed_ref.fetch_add(1, Ordering::Relaxed);
                    return WalkState::Continue;
                };

                if !entry.file_type().is_some_and(|file_type| file_type.is_file()) {
                    return WalkState::Continue;
                }

                match tx.send(entry.path().to_path_buf()) {
                    Ok(_) => WalkState::Continue,
                    Err(_) => WalkState::Quit,
                }
            })
        });

        failed.into_inner()
    }
}
