use std::collections::HashMap;
use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::scan::{FileStat, ScanResult};

const NAME_HEADER: &str = "LANGUAGE";
const FILE_HEADER: &str = "FILE";
const FILES_HEADER: &str = "FILES";
const SIZE_HEADER: &str = "SIZE";
const BLANK_HEADER: &str = "BLANK";
const COMMENT_HEADER: &str = "COMMENT";
const CODE_HEADER: &str = "CODE";
const SHARE_HEADER: &str = "SHARE";
const TOTAL_NAME: &str = "Total";
const COLUMN_GAP: usize = 2;
const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Count(usize);

impl Count {
    pub fn new(value: usize) -> Self {
        Self(value)
    }

    pub fn value(self) -> usize {
        self.0
    }

    pub fn share_of(self, total: Self) -> f64 {
        match total.value() {
            0 => 0.0,
            total => self.0 as f64 * 100.0 / total as f64,
        }
    }
}

impl fmt::Display for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = self.0.to_string();
        let mut formatted = String::with_capacity(digits.len() + digits.len() / 3);

        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index) % 3 == 0 {
                formatted.push(',');
            }
            formatted.push(digit);
        }

        f.pad(&formatted)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Size(u64);

impl Size {
    pub fn new(bytes: u64) -> Self {
        Self(bytes)
    }

    pub fn value(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 < 1024 {
            return f.pad(&format!("{} B", Count::new(self.0 as usize)));
        }

        let mut value = self.0 as f64;
        let mut unit = 0;

        while value >= 1024.0 && unit < UNITS.len() - 1 {
            value /= 1024.0;
            unit += 1;
        }

        f.pad(&format!("{value:.1} {}", UNITS[unit]))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub files: Count,
    pub size: Size,
    pub blank: Count,
    pub comment: Count,
    pub code: Count,
}

impl Row {
    pub fn of(name: String, stat: &FileStat) -> Self {
        Self::from_parts(
            name,
            Count::new(1),
            Size::new(stat.bytes),
            Count::new(stat.blank),
            Count::new(stat.comment),
            Count::new(stat.code),
        )
    }

    pub fn from_parts(
        name: String,
        files: Count,
        size: Size,
        blank: Count,
        comment: Count,
        code: Count,
    ) -> Self {
        Self { name, files, size, blank, comment, code }
    }

    pub fn total(rows: &[Row]) -> Self {
        Self {
            name: String::from(TOTAL_NAME),
            files: Count::new(rows.iter().map(|row| row.files.value()).sum()),
            size: Size::new(rows.iter().map(|row| row.size.value()).sum()),
            blank: Count::new(rows.iter().map(|row| row.blank.value()).sum()),
            comment: Count::new(rows.iter().map(|row| row.comment.value()).sum()),
            code: Count::new(rows.iter().map(|row| row.code.value()).sum()),
        }
    }

    fn cells(&self, by_file: bool, code: Count) -> Vec<String> {
        let mut cells = Vec::with_capacity(7);
        cells.push(self.name.clone());

        if !by_file {
            cells.push(self.files.to_string());
        }

        cells.push(self.size.to_string());
        cells.push(self.blank.to_string());
        cells.push(self.comment.to_string());
        cells.push(self.code.to_string());
        cells.push(format!("{:.1}%", self.code.share_of(code)));
        cells
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportOptions {
    pub top: usize,
    pub by_file: bool,
}

impl Default for ReportOptions {
    fn default() -> Self {
        Self { top: 20, by_file: false }
    }
}

pub struct Report {
    root: PathBuf,
    scan: ScanResult,
}

impl Report {
    pub fn new(root: impl Into<PathBuf>, scan: ScanResult) -> Self {
        Self { root: root.into(), scan }
    }

    pub fn scan(&self) -> &ScanResult {
        &self.scan
    }

    /// Aggregate the scan result into rows, sorted by code lines descending.
    pub fn rows(&self, by_file: bool) -> Vec<Row> {
        let mut rows = if by_file {
            self.scan
                .stats()
                .iter()
                .map(|stat| Row::of(relative_to(&stat.path, &self.root), stat))
                .collect::<Vec<_>>()
        } else {
            let mut grouped = HashMap::<&'static str, Aggregated>::new();
            for stat in self.scan.stats() {
                grouped
                    .entry(stat.language)
                    .and_modify(|total| total.add(stat))
                    .or_insert_with(|| Aggregated::from_stat(stat));
            }
            grouped
                .into_iter()
                .map(|(language, total)| {
                    Row::from_parts(
                        language.to_owned(),
                        total.files,
                        total.size,
                        total.blank,
                        total.comment,
                        total.code,
                    )
                })
                .collect()
        };

        rows.sort_by(|prev, next| {
            next.code.cmp(&prev.code).then_with(|| prev.name.cmp(&next.name))
        });
        rows
    }

    pub fn render_table<W: Write>(
        &self,
        options: &ReportOptions,
        writer: &mut W,
    ) -> io::Result<()> {
        let view = self.view(options);
        let header = view.header.iter().map(ToString::to_string).collect::<Vec<_>>();
        let widths = Self::widths(&header, &view);

        writeln!(writer, "{}", Self::line(&header, &widths))?;
        for row in &view.rows {
            writeln!(writer, "{}", Self::line(row, &widths))?;
        }
        if view.hidden > 0 {
            writeln!(writer, "… 还有 {} 行", view.hidden)?;
        }
        writeln!(writer, "{}", "-".repeat(Self::line_width(&widths)))?;
        writeln!(writer, "{}", Self::line(&view.total, &widths))?;
        writeln!(writer, "{}", Self::summary(&view))?;
        Ok(())
    }

    fn view(&self, options: &ReportOptions) -> View {
        let rows = self.rows(options.by_file);
        let total = Row::total(&rows);
        let lines = rows.len();
        let shown = match options.top {
            0 => lines,
            top => lines.min(top),
        };
        let code = total.code;

        View {
            header: Self::header(options.by_file),
            rows: rows[..shown].iter().map(|row| row.cells(options.by_file, code)).collect(),
            total: total.cells(options.by_file, code),
            hidden: lines - shown,
            files: self.scan.files(),
            skipped: self.scan.skipped(),
            dir_errors: self.scan.dir_errors(),
        }
    }

    fn header(by_file: bool) -> Vec<&'static str> {
        let mut header = Vec::with_capacity(7);
        header.push(if by_file { FILE_HEADER } else { NAME_HEADER });

        if !by_file {
            header.push(FILES_HEADER);
        }

        header.extend([SIZE_HEADER, BLANK_HEADER, COMMENT_HEADER, CODE_HEADER, SHARE_HEADER]);
        header
    }

    fn widths(header: &[String], view: &View) -> Vec<usize> {
        header
            .iter()
            .enumerate()
            .map(|(index, title)| {
                let rows =
                    view.rows.iter().map(|row| row[index].chars().count()).max().unwrap_or(0);

                title.chars().count().max(rows).max(view.total[index].chars().count())
            })
            .collect()
    }

    fn line(cells: &[String], widths: &[usize]) -> String {
        let mut line = String::new();

        for (index, (cell, width)) in cells.iter().zip(widths).enumerate() {
            if index > 0 {
                line.push_str(&" ".repeat(COLUMN_GAP));
            }

            if index == 0 {
                line.push_str(&format!("{cell:<width$}"));
            } else {
                line.push_str(&format!("{cell:>width$}"));
            }
        }

        line.trim_end().to_string()
    }

    fn line_width(widths: &[usize]) -> usize {
        widths.iter().sum::<usize>() + COLUMN_GAP * widths.len().saturating_sub(1)
    }

    fn summary(view: &View) -> String {
        let mut summary = format!("{} files, {} skipped", view.files, view.skipped);

        if view.dir_errors > 0 {
            summary.push_str(&format!(", {} dir errors", view.dir_errors));
        }

        summary
    }
}

fn relative_to(path: &Path, root: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(stripped) if !stripped.as_os_str().is_empty() => stripped.display().to_string(),
        _ => path.display().to_string(),
    }
}

struct Aggregated {
    files: Count,
    size: Size,
    blank: Count,
    comment: Count,
    code: Count,
}

impl Aggregated {
    fn from_stat(stat: &FileStat) -> Self {
        Self {
            files: Count::new(1),
            size: Size::new(stat.bytes),
            blank: Count::new(stat.blank),
            comment: Count::new(stat.comment),
            code: Count::new(stat.code),
        }
    }

    fn add(&mut self, stat: &FileStat) {
        self.files = Count::new(self.files.value() + 1);
        self.size = Size::new(self.size.value() + stat.bytes);
        self.blank = Count::new(self.blank.value() + stat.blank);
        self.comment = Count::new(self.comment.value() + stat.comment);
        self.code = Count::new(self.code.value() + stat.code);
    }
}

struct View {
    header: Vec<&'static str>,
    rows: Vec<Vec<String>>,
    total: Vec<String>,
    hidden: usize,
    files: usize,
    skipped: usize,
    dir_errors: usize,
}
