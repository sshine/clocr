pub mod content;
pub mod count;
pub mod error;
pub mod language;
pub mod report;
pub mod scan;
pub mod walk;

pub use content::{decode_text, is_binary};
pub use count::{LineCount, LineKind, classify_lines, count_lines};
pub use error::Error;
pub use language::{Language, LanguageRegistry};
pub use report::{Count, Report, ReportOptions, Row, Size};
pub use scan::{FileStat, ScanOptions, ScanResult, Scanner};
