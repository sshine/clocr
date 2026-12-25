use crate::language::Language;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineCount {
    pub blank: usize,
    pub comment: usize,
    pub code: usize,
}

impl LineCount {
    pub fn total(self) -> usize {
        self.blank + self.comment + self.code
    }
}

#[derive(Clone, Copy, Debug)]
struct BlockState {
    index: usize,
    depth: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineKind {
    #[default]
    Blank,
    Comment,
    Code,
}

/// Count blank, comment, and code lines for a language.
///
/// The scanner understands line comments, block comments that begin or end in the
/// middle of a line, same-delimiter blocks such as Python triple-quoted strings,
/// nested block comments where a language allows them, and quoted strings on a
/// single line. A block-comment opener with no matching closer later in the file is
/// treated as source text, matching `cloc`, which strips only closed comments.
pub fn count_lines(content: &str, language: &Language) -> LineCount {
    let mut stats = LineCount::default();
    for kind in classify_lines(content, language) {
        match kind {
            LineKind::Blank => stats.blank += 1,
            LineKind::Comment => stats.comment += 1,
            LineKind::Code => stats.code += 1,
        }
    }
    stats
}

/// Classify every line in `content` for `language`.
pub fn classify_lines(content: &str, language: &Language) -> Vec<LineKind> {
    let mut kinds = Vec::new();
    let mut block: Option<BlockState> = None;
    let last_ends = language.multi.iter().map(|(_, end)| content.rfind(end)).collect::<Vec<_>>();
    let mut offset = 0usize;
    let mut continued = false;

    for (line_index, raw_line) in content.split_inclusive('\n').enumerate() {
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let line_offset = offset;
        offset += raw_line.len();

        if line_index == 0 && line.starts_with("#!") {
            kinds.push(LineKind::Code);
            continue;
        }
        if line.trim().is_empty() {
            if language.backslash_continuation && continued {
                kinds.push(LineKind::Code);
            } else {
                kinds.push(LineKind::Blank);
            }
            continued = ends_with_continuation(line);
            continue;
        }
        if block.is_none() && language.indented_comment && line.starts_with(' ') {
            kinds.push(LineKind::Comment);
            continued = ends_with_continuation(line);
            continue;
        }

        let bytes = line.as_bytes();
        let mut i = 0;
        let mut has_code = false;
        let mut has_comment = block.is_some();
        let started_in_block = block.is_some();
        let mut same_delimiter_closed = false;

        while i < bytes.len() {
            if let Some(mut active) = block {
                let (start, end) = language.multi[active.index];
                if language.nested && matches_at(bytes, i, start) {
                    active.depth += 1;
                    i += start.len();
                    block = Some(active);
                    continue;
                }
                if matches_at(bytes, i, end) {
                    active.depth = active.depth.saturating_sub(1);
                    if active.depth == 0 {
                        block = None;
                        if started_in_block && start == end {
                            same_delimiter_closed = true;
                        }
                    } else {
                        block = Some(active);
                    }
                    i += end.len();
                    continue;
                }
                i += 1;
                continue;
            }

            if bytes[i].is_ascii_whitespace() {
                i += 1;
                continue;
            }

            if let Some(index) = match_multi(language, bytes, i) {
                let (start, end) = language.multi[index];
                let after_start = line_offset + i + start.len();
                let closes = if language.nested {
                    nested_closes(content, after_start, start, end)
                } else {
                    last_ends[index].is_some_and(|end_position| end_position >= after_start)
                };
                if closes {
                    has_comment = true;
                    i += start.len();
                    block = Some(BlockState { index, depth: 1 });
                    continue;
                }
            }

            if language.single.iter().any(|prefix| matches_at(bytes, i, prefix)) {
                has_comment = true;
                break;
            }

            if let Some(quote) = match_quote(language, bytes, i) {
                if let Some(next) = closing_quote(bytes, i + quote.len(), quote) {
                    has_code = true;
                    i = next;
                    continue;
                }
            }

            has_code = true;
            i += 1;
        }

        if has_code && !(started_in_block && same_delimiter_closed) {
            kinds.push(LineKind::Code);
        } else if has_comment {
            kinds.push(LineKind::Comment);
        } else {
            kinds.push(LineKind::Blank);
        }
        continued = ends_with_continuation(line);
    }

    kinds
}

fn ends_with_continuation(line: &str) -> bool {
    line.trim_end().ends_with('\\')
}

fn matches_at(bytes: &[u8], position: usize, needle: &str) -> bool {
    !needle.is_empty() && bytes[position..].starts_with(needle.as_bytes())
}

fn match_multi(language: &Language, bytes: &[u8], position: usize) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (index, (start, _)) in language.multi.iter().enumerate() {
        if !matches_at(bytes, position, start) {
            continue;
        }
        if best.is_none_or(|current| start.len() > language.multi[current].0.len()) {
            best = Some(index);
        }
    }
    best
}

fn match_quote<'a>(language: &Language, bytes: &[u8], position: usize) -> Option<&'a str> {
    let mut best: Option<&str> = None;
    for &quote in language.quotes {
        if !matches_at(bytes, position, quote) {
            continue;
        }
        if best.is_none_or(|current| quote.len() > current.len()) {
            best = Some(quote);
        }
    }
    best
}

fn closing_quote(bytes: &[u8], mut position: usize, quote: &str) -> Option<usize> {
    let needle = quote.as_bytes();
    while position < bytes.len() {
        if bytes[position] == b'\\' {
            position += 2;
            continue;
        }
        if bytes[position..].starts_with(needle) {
            return Some(position + needle.len());
        }
        position += 1;
    }
    None
}

fn nested_closes(content: &str, mut position: usize, start: &str, end: &str) -> bool {
    let bytes = content.as_bytes();
    let mut depth = 1usize;
    while position < bytes.len() {
        if matches_at(bytes, position, start) {
            depth += 1;
            position += start.len();
            continue;
        }
        if matches_at(bytes, position, end) {
            depth -= 1;
            if depth == 0 {
                return true;
            }
            position += end.len();
            continue;
        }
        position += 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::LanguageRegistry;

    fn lang(name: &str) -> &'static Language {
        LanguageRegistry::builtin()
            .by_name(name)
            .unwrap_or_else(|| panic!("unknown language {name}"))
    }

    #[test]
    fn block_comment_may_start_after_code() {
        let source = "\
// line comment
/// doc comment
let x = 1; /* block starts after code
still comment
ends here */
let y = 2;
/* block comment */
let z = 3; // trailing comment
";
        assert_eq!(count_lines(source, lang("Rust")), LineCount { blank: 0, comment: 5, code: 3 });
    }

    #[test]
    fn nix_counts_hash_and_block_comments() {
        let source = "\
# comment
{ pkgs ? import <nixpkgs> {} }:
let
  /* block comment
     still comment */
  x = 1;
in x
";
        assert_eq!(count_lines(source, lang("Nix")), LineCount { blank: 0, comment: 3, code: 4 });
    }

    #[test]
    fn unmatched_block_opener_is_code() {
        let source = "cp foo/* bar\nstill after\n";
        assert_eq!(count_lines(source, lang("Nix")), LineCount { blank: 0, comment: 0, code: 2 });
    }

    #[test]
    fn python_triple_quotes_match_cloc_style_accounting() {
        let source = "\
# comment
x = 1
\"\"\"
docstring or string
\"\"\"
y = \"\"\"
multi-line string
\"\"\"
";
        assert_eq!(
            count_lines(source, lang("Python")),
            LineCount { blank: 0, comment: 6, code: 2 }
        );

        let inline = "x = \"\"\"inline\nmore\n\"\"\"\ny=1\n";
        assert_eq!(
            count_lines(inline, lang("Python")),
            LineCount { blank: 0, comment: 2, code: 2 }
        );
    }

    #[test]
    fn strings_hide_comment_markers_and_blank_lines_stay_blank() {
        let source = "const URL: &str = \"/* not a comment\";\n/* c\n\n still c */\nint x;\n";
        assert_eq!(count_lines(source, lang("Rust")), LineCount { blank: 1, comment: 2, code: 2 });
    }

    #[test]
    fn nested_rust_block_comments() {
        let source = "/* outer /* inner */ still outer */\nlet x = 1;\n";
        assert_eq!(count_lines(source, lang("Rust")), LineCount { blank: 0, comment: 1, code: 1 });
    }

    #[test]
    fn diff_context_lines_are_comments() {
        let source = "--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new\n context\n# note\n";
        assert_eq!(count_lines(source, lang("diff")), LineCount { blank: 0, comment: 4, code: 3 });
    }

    #[test]
    fn markdown_html_comments_and_make_continuations() {
        let markdown = "text\n<!-- note\nstill note -->\nmore\n";
        assert_eq!(
            count_lines(markdown, lang("Markdown")),
            LineCount { blank: 0, comment: 2, code: 2 }
        );

        let make = "SUBDIRS := \\\n\tdemo \\\n\ninclude common.mk\n";
        assert_eq!(count_lines(make, lang("make")), LineCount { blank: 0, comment: 0, code: 4 });
    }

    #[test]
    fn python_closing_triple_quote_line_is_comment() {
        let source = "def f():\n    cur = db.execute(\"\"\"\n        SELECT 1\n    \"\"\", (cutoff,))\n    return cur\n";
        assert_eq!(
            count_lines(source, lang("Python")),
            LineCount { blank: 0, comment: 2, code: 3 }
        );
    }

    #[test]
    fn shebang_line_is_code() {
        let source = "#!/usr/bin/env bash\n# c\necho hi\n";
        assert_eq!(
            count_lines(source, lang("Bourne Again Shell")),
            LineCount { blank: 0, comment: 1, code: 2 }
        );
    }
}
