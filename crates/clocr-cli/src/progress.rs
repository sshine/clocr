use std::path::Path;
use std::time::Duration;

use indicatif::{ProgressBar, ProgressStyle};

const TEMPLATE: &str = "{spinner} {pos} files {per_sec} {wide_msg}";
const TICK_INTERVAL: Duration = Duration::from_millis(100);

pub struct Progress {
    bar: ProgressBar,
}

impl Progress {
    pub fn new() -> Self {
        let bar = ProgressBar::new_spinner();
        let style = ProgressStyle::with_template(TEMPLATE)
            .unwrap_or_else(|_| ProgressStyle::default_spinner());
        bar.set_style(style);
        bar.enable_steady_tick(TICK_INTERVAL);

        Self { bar }
    }

    pub fn report(&self, path: &Path) {
        self.bar.set_message(path.display().to_string());
    }

    pub fn advance(&self) {
        self.bar.inc(1);
    }

    pub fn finish(&self, files: usize) {
        self.bar.finish_with_message(format!("{files} files"));
    }
}
