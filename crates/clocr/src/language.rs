use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

/// Static metadata and comment syntax for a language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language {
    pub name: &'static str,
    pub extensions: &'static [&'static str],
    pub filenames: &'static [&'static str],
    pub filename_prefixes: &'static [&'static str],
    pub shebangs: &'static [&'static str],
    pub single: &'static [&'static str],
    pub multi: &'static [(&'static str, &'static str)],
    pub quotes: &'static [&'static str],
    pub nested: bool,
    /// Lines starting with this single-line comment prefix are counted even
    /// though the prefix itself begins with whitespace (used by `diff`).
    pub indented_comment: bool,
    /// A blank line following a backslash continuation belongs to the continued
    /// statement (used by `make`).
    pub backslash_continuation: bool,
}

const BASE: Language = Language {
    name: "",
    extensions: &[],
    filenames: &[],
    filename_prefixes: &[],
    shebangs: &[],
    single: &[],
    multi: &[],
    quotes: &["\"", "'"],
    nested: false,
    indented_comment: false,
    backslash_continuation: false,
};

macro_rules! lang {
    ($name:expr, $exts:expr, $single:expr, $multi:expr) => {
        Language { name: $name, extensions: $exts, single: $single, multi: $multi, ..BASE }
    };
    ($name:expr, $exts:expr, $single:expr) => {
        lang!($name, $exts, $single, &[])
    };
    ($name:expr, $exts:expr) => {
        lang!($name, $exts, &[], &[])
    };
}

macro_rules! with {
    ($name:expr, $exts:expr, $single:expr, $multi:expr $(,)?) => {
        lang!($name, $exts, $single, $multi)
    };
    ($name:expr, $exts:expr, $single:expr, $multi:expr, $($field:ident : $value:expr),+ $(,)?) => {
        Language {
            name: $name,
            extensions: $exts,
            single: $single,
            multi: $multi,
            $($field: $value,)+
            ..BASE
        }
    };
}

pub static LANGUAGES: &[Language] = &[
    lang!("ABAP", &["abap"], &["*", "\\\""]),
    lang!("ABNF", &["abnf"], &[";"]),
    lang!("ActionScript", &["as"], &["//"], &[("/*", "*/")]),
    lang!("Ada", &["ada", "adb", "ads", "pad"], &["--"]),
    lang!("Agda", &["agda"], &["--"], &[("{-", "-}")]),
    lang!("Alloy", &["als"], &["--", "//"], &[("/*", "*/")]),
    with!(
        "Autoconf",
        &[],
        &["#", "dnl"],
        &[],
        filenames: &["configure.ac", "configure.in"]
    ),
    with!("Arduino Sketch", &["ino"], &["//"], &[("/*", "*/")]),
    with!(
        "Assembly",
        &["asm", "s", "S"],
        &[";", "#", "//"],
        &[("/*", "*/")],
        quotes: &["\"", "'"]
    ),
    lang!("ASP", &["asa", "asp"], &["'", "REM"]),
    lang!(
        "ASP.NET",
        &["asax", "ascx", "asmx", "aspx", "master", "sitemap", "webinfo"],
        &[],
        &[("<!--", "-->"), ("<%--", "-->")]
    ),
    lang!("Automake", &["am"], &["#"]),
    with!(
        "Bourne Again Shell",
        &["bash"],
        &["#"],
        &[],
        shebangs: &["bash"],
    ),
    with!(
        "Bourne Shell",
        &["sh"],
        &["#"],
        &[],
        shebangs: &["sh", "dash", "ash"],
    ),
    lang!("Batch", &["bat", "btm", "cmd"], &["REM", "::"]),
    lang!("Cabal", &["cabal"], &["--"], &[("{-", "-}")]),
    lang!("C", &["c"], &["//"], &[("/*", "*/")]),
    lang!(
        "C/C++ Header",
        &["h", "hpp", "hh", "hxx", "h++", "inl", "ipp"],
        &["//"],
        &[("/*", "*/")]
    ),
    lang!("Ceylon", &["ceylon"], &["//"], &[("/*", "*/")]),
    lang!("Clojure", &["clj"], &[";"]),
    lang!("ClojureScript", &["cljs"], &[";"]),
    lang!("ClojureC", &["cljc"], &[";"]),
    with!(
        "CMake",
        &["cmake"],
        &["#"],
        &[],
        filenames: &["CMakeLists.txt"]
    ),
    with!("CoffeeScript", &["coffee", "cjsx"], &["#"], &[("###", "###")]),
    lang!("Coq", &["v"], &[], &[("(*", "*)")]),
    lang!("C++", &["cc", "cpp", "cxx", "c++", "pcc", "tpp"], &["//"], &[("/*", "*/")]),
    with!(
        "Crystal",
        &["crystal"],
        &["#"],
        &[],
        shebangs: &["crystal"]
    ),
    lang!("C#", &["cs", "csx"], &["//"], &[("/*", "*/")]),
    lang!("CSS", &["css"], &["//"], &[("/*", "*/")]),
    lang!("D", &["d"], &["//"], &[("/*", "*/")]),
    lang!("DAML", &["daml"], &["--"], &[("{-", "-}")]),
    lang!("dart", &["dart"], &["//"], &[("/*", "*/")]),
    with!(
        "diff",
        &["diff", "patch"],
        &["---", "+++", "#"],
        &[],
        indented_comment: true
    ),
    with!(
        "Dockerfile",
        &[],
        &["#"],
        &[],
        filenames: &["Dockerfile"],
        filename_prefixes: &["Dockerfile."]
    ),
    lang!("Emacs Lisp", &["el"], &[";"]),
    with!(
        "Elixir",
        &["ex", "exs"],
        &["#"],
        &[],
        shebangs: &["elixir"]
    ),
    lang!("Elm", &["elm"], &["--"], &[("{-", "-}")]),
    lang!("Erlang", &["erl", "hrl"], &["%"]),
    with!(
        "Fish Shell",
        &["fish"],
        &["#"],
        &[],
        shebangs: &["fish"],
    ),
    lang!(
        "Fortran",
        &["F", "f90", "f95", "f03", "f08", "f15", "f77", "f", "for", "ftn", "fpp"],
        &["!"]
    ),
    lang!("FreeMarker", &["ftl", "ftlh", "ftlx"], &[], &[("<#--", "-->")]),
    lang!("F#", &["fs", "fsi", "fsx", "fsscript"], &["//"], &[("(*", "*)")]),
    with!(
        "Go",
        &["go"],
        &["//"],
        &[("/*", "*/")],
        quotes: &["\"", "'"],
    ),
    with!("Go HTML", &["gohtml"], &[], &[("<!--", "-->"), ("{{/*", "*/}}")]),
    lang!("Gradle", &["gradle"], &["//"], &[("/*", "*/"), ("/**", "*/")]),
    lang!("GraphQL", &["gql", "graphql"], &["#"]),
    with!(
        "Groovy",
        &["groovy", "grt", "gtpl", "gvy"],
        &["//"],
        &[("/*", "*/")],
        filenames: &["Jenkinsfile"],
        shebangs: &["groovy"]
    ),
    lang!("Haskell", &["hs"], &["--"], &[("{-", "-}")]),
    lang!("Haxe", &["hx"], &["//"], &[("/*", "*/")]),
    lang!("HTML", &["html", "htm"], &[], &[("<!--", "-->")]),
    lang!("Idris", &["idr", "lidr"], &["--"], &[("{-", "-}")]),
    lang!("INI", &["ini", "editorconfig"], &[";"]),
    lang!("Java", &["java"], &["//"], &[("/*", "*/")]),
    with!(
        "JavaScript",
        &["js", "mjs", "cjs", "es6"],
        &["//"],
        &[("/*", "*/")],
        shebangs: &["node", "nodejs"],
        quotes: &["\"", "'"],
    ),
    lang!("JSON", &["json", "geojson", "avsc", "jsonl"]),
    with!(
        "JSX",
        &["jsx"],
        &["//"],
        &[("/*", "*/")],
        quotes: &["\"", "'"],
    ),
    lang!("Julia", &["jl"], &["#"], &[("#=", "=#")]),
    lang!("Jupyter Notebook", &["ipynb"]),
    with!(
        "Justfile",
        &["just"],
        &["#"],
        &[],
        filenames: &["Justfile", "justfile", ".justfile"],
        filename_prefixes: &[]
    ),
    lang!("Kotlin", &["kt", "kts"], &["//"], &[("/*", "*/")]),
    lang!("Less", &["less"], &["//"], &[("/*", "*/")]),
    lang!("Linker Script", &["ld", "lds"]),
    lang!("LLVM", &["ll"], &[";"]),
    with!(
        "Lua",
        &["lua"],
        &["--"],
        &[("--[[", "]]")],
        shebangs: &["lua"]
    ),
    lang!("Lucius", &["lucius"], &["//"], &[("/*", "*/")]),
    with!("Markdown", &["md", "markdown"], &[], &[("<!--", "-->")]),
    with!(
        "make",
        &["mk", "mak"],
        &["#"],
        &[],
        filenames: &["Makefile", "makefile", "GNUmakefile"],
        backslash_continuation: true
    ),
    lang!("Mint", &["mint"]),
    with!(
        "Nix",
        &["nix"],
        &["#"],
        &[("/*", "*/")],
        quotes: &["\"", "''"],
    ),
    lang!("Nim", &["nim"], &["#"]),
    lang!("Objective-C", &["m"], &["//"], &[("/*", "*/")]),
    lang!("Objective-C++", &["mm"], &["//"], &[("/*", "*/")]),
    lang!("OCaml", &["ml", "mli", "re", "rei"], &[], &[("/*", "*/")]),
    lang!("Org", &["org"], &["#"]),
    lang!("Pascal", &["pas", "pp"], &["//"], &[("{", "}"), ("(*", "*)")]),
    with!(
        "Perl",
        &["pl", "pm"],
        &["#"],
        &[("=pod", "=cut")],
        shebangs: &["perl"]
    ),
    lang!("Pest", &["pest"], &["//"]),
    lang!("Text", &["text", "txt"]),
    with!(
        "PHP",
        &["php", "php3", "php4", "php5", "phtml"],
        &["#", "//"],
        &[("/*", "*/"), ("/**", "*/")],
        shebangs: &["php"]
    ),
    lang!("PostCSS", &["pcss", "sss"], &["//"], &[("/*", "*/")]),
    lang!("Prolog", &["p", "pro"], &["%"]),
    lang!("Properties", &["properties"], &["#", "!"]),
    lang!("Protocol Buffers", &["proto"], &["//"]),
    lang!(
        "PowerShell",
        &["ps1", "psm1", "psd1", "ps1xml", "cdxml", "pssc", "psc1"],
        &["#"],
        &[("<#", "#>")]
    ),
    lang!("PureScript", &["purs"], &["--"], &[("{-", "-}")]),
    with!(
        "Python",
        &["py", "py3", "pyi", "pyw", "pyp", "pyt", "xpy"],
        &["#"],
        &[("'''", "'''"), ("\"\"\"", "\"\"\"")],
        filenames: &["SConstruct", "SConscript"],
        shebangs: &["python", "python2", "python3"]
    ),
    lang!("QCL", &["qcl"], &["//"], &[("/*", "*/")]),
    with!(
        "R",
        &["r"],
        &["#"],
        &[],
        shebangs: &["rscript"]
    ),
    lang!("Racket", &["rkt"], &[";"], &[("#|", "|#")]),
    lang!("Rakefile", &["rake"], &["#"], &[("=begin", "=end")]),
    lang!("Rakudo", &["pl6", "pm6"], &["#"], &[("=begin", "=end")]),
    lang!("ReStructuredText", &["rst"]),
    with!(
        "Rust",
        &["rs"],
        &["//"],
        &[("/*", "*/")],
        quotes: &["\""],
        nested: true
    ),
    with!(
        "Ruby",
        &["rb"],
        &["#"],
        &[("=begin", "=end")],
        filenames: &[
            "Rakefile",
            "Gemfile",
            "Vagrantfile",
            "Podfile",
            "Fastfile",
            "Appfile",
            "Deliverfile",
            "Snapfile",
            "Berksfile"
        ],
        shebangs: &["ruby"]
    ),
    lang!("Ruby HTML", &["erb", "rhtml"], &[], &[("<!--", "-->")]),
    lang!("Sass", &["sass"], &["//"], &[("/*", "*/")]),
    lang!("SCSS", &["scss"], &["//"], &[("/*", "*/")]),
    lang!("Scala", &["scala", "sc"], &["//"], &[("/*", "*/")]),
    lang!("Scheme", &["scm", "ss"], &[";"], &[("#|", "|#")]),
    lang!("Solidity", &["sol"], &["//"], &[("/*", "*/")]),
    lang!("SQL", &["sql"], &["#", "--"], &[("/*", "*/")]),
    lang!("Stylus", &["styl"], &["//"], &[("/*", "*/")]),
    lang!("SVG", &["svg"], &[], &[("<!--", "-->")]),
    lang!("Swift", &["swift"], &["//"], &[("/*", "*/")]),
    with!(
        "TCL",
        &["tcl"],
        &["#"],
        &[],
        shebangs: &["tclsh", "wish"]
    ),
    lang!("TeX", &["tex", "sty", "cls", "bib", "bst"], &["%"]),
    lang!("Terraform", &["tf", "tfvars", "hcl"], &["#", "//"], &[("/*", "*/")]),
    lang!("Thrift", &["thrift"], &["#", "//"], &[("/*", "*/")]),
    lang!("TOML", &["toml"], &["#"]),
    with!(
        "TypeScript",
        &["ts", "mts", "cts", "tsx"],
        &["//"],
        &[("/*", "*/")],
        quotes: &["\"", "'"],
    ),
    lang!("VBScript", &["vbs"], &["'", "REM"]),
    lang!("Visual Basic", &["vb"], &["'"]),
    lang!("Visual Studio Solution", &["sln"]),
    lang!("Visual Studio Project", &["vcproj", "vcxproj"], &[], &[("<!--", "-->")]),
    lang!("Vim script", &["vim"], &["\\\""], &[("\\\"", "\\\""), ("'", "'")]),
    lang!("Vue", &["vue"], &["//"], &[("<!--", "-->"), ("/*", "*/")]),
    lang!("WebAssembly", &["wat", "wast"], &[";;"]),
    lang!("XHTML", &["xhtml"], &[], &[("<!--", "-->")]),
    lang!("XML", &["xml"], &[], &[("<!--", "-->"), ("<![CDATA[", "]]>")]),
    lang!("XSD", &["xsd"], &[], &[("<!--", "-->")]),
    lang!("XSLT", &["xsl", "xslt"], &[], &[("<!--", "-->")]),
    lang!("YAML", &["yml", "yaml", "clang-format"], &["#"]),
    lang!("AppleScript", &["applescript", "scpt"], &["--"], &[("(*", "*)")]),
    lang!("AsciiDoc", &["adoc", "asciidoc"], &["//"]),
    lang!("Astro", &["astro"], &["//"], &[("<!--", "-->"), ("/*", "*/")]),
    with!(
        "Bazel",
        &["bzl"],
        &["#"],
        &[],
        filenames: &["BUILD", "BUILD.bazel", "WORKSPACE", "WORKSPACE.bazel"]
    ),
    lang!("Bicep", &["bicep"], &["//"], &[("/*", "*/")]),
    lang!("BitBake", &["bb", "bbappend", "bbclass"], &["#"]),
    lang!("C3", &["c3"], &["//"], &[("/*", "*/")]),
    lang!("Chapel", &["chpl"], &["//"], &[("/*", "*/")]),
    lang!("COBOL", &["cob", "cbl", "ccp", "cobol", "cpy"], &["*"]),
    lang!("CSV", &["csv"]),
    lang!("CUE", &["cue"], &["//"], &[("/*", "*/")]),
    lang!("Dafny", &["dfy"], &["//"], &[("/*", "*/")]),
    lang!("dhall", &["dhall"], &["--"], &[("{-", "-}")]),
    lang!("Flatbuffers", &["fbs"], &["//"], &[("/*", "*/")]),
    with!(
        "Forth",
        &["forth", "fth", "4th", "frt"],
        &["\\"],
        &[("(", ")")],
        quotes: &[]
    ),
    lang!("Futhark", &["fut"], &["--"], &[("{-", "-}")]),
    lang!("Gleam", &["gleam"], &["//"]),
    lang!(
        "GLSL",
        &["glsl", "vert", "frag", "geom", "comp", "tese", "tesc"],
        &["//"],
        &[("/*", "*/")]
    ),
    lang!("Handlebars", &["hbs", "handlebars"], &["{{!"], &[("{{!--", "--}}")]),
    lang!("HLSL", &["hlsl", "hlsli", "fx", "fxh"], &["//"], &[("/*", "*/")]),
    lang!("Jai", &["jai"], &["//"], &[("/*", "*/")]),
    lang!("Janet", &["janet"], &["#"]),
    lang!("JSON5", &["json5"], &["//"], &[("/*", "*/")]),
    lang!("Jsonnet", &["jsonnet", "libsonnet"], &["//", "#"], &[("/*", "*/")]),
    lang!("JSP", &["jsp", "jspf"], &["//"], &[("<!--", "-->"), ("<%--", "--%>")]),
    lang!("KDL", &["kdl"], &["//"], &[("/*", "*/")]),
    with!(
        "Lean",
        &["lean"],
        &["--"],
        &[("/-", "-/")],
        nested: true
    ),
    lang!("Lisp", &["lisp", "lsp"], &[";"], &[("#|", "|#")]),
    lang!("Luau", &["luau"], &["--"], &[("--[[", "]]")]),
    with!(
        "Mathematica",
        &["mathematica", "wl", "nb"],
        &[],
        &[("(*", "*)")],
        nested: true
    ),
    lang!("Nushell", &["nu"], &["#"]),
    lang!("Odin", &["odin"], &["//"], &[("/*", "*/")]),
    lang!("P4", &["p4"], &["//"], &[("/*", "*/")]),
    lang!("Prisma Schema", &["prisma"], &["//"]),
    lang!("QML", &["qml"], &["//"], &[("/*", "*/")]),
    lang!("Razor", &["cshtml"], &["//"], &[("<!--", "-->"), ("@*", "*@")]),
    lang!("ReScript", &["res", "resi"], &["//"], &[("/*", "*/")]),
    with!(
        "Standard ML",
        &["sml", "sig", "fun"],
        &[],
        &[("(*", "*)")],
        nested: true
    ),
    lang!("Svelte", &["svelte"], &["//"], &[("<!--", "-->"), ("/*", "*/")]),
    lang!("VHDL", &["vhd", "vhdl", "vhf", "vhi", "vho", "vhs", "vht", "vhw"], &["--"]),
    lang!("Verilog-SystemVerilog", &["sv", "svh"], &["//"], &[("/*", "*/")]),
    with!(
        "WGSL",
        &["wgsl"],
        &["//"],
        &[("/*", "*/")],
        nested: true
    ),
    lang!("XAML", &["xaml", "axaml"], &[], &[("<!--", "-->")]),
    with!("VSCode Workspace", &["code-workspace"], &["//"], &[("/*", "*/")]),
    lang!("Zig", &["zig"], &["//"]),
    with!(
        "zsh",
        &["zsh"],
        &["#"],
        &[],
        shebangs: &["zsh"],
    ),
];

static REGISTRY: LazyLock<LanguageRegistry> = LazyLock::new(LanguageRegistry::new);

/// Index over the built-in language definitions.
pub struct LanguageRegistry {
    names: HashMap<&'static str, &'static Language>,
    extensions: HashMap<&'static str, &'static Language>,
    extensions_lower: HashMap<String, &'static Language>,
    filenames: HashMap<&'static str, &'static Language>,
    filename_prefixes: Vec<(&'static str, &'static Language)>,
    shebangs: HashMap<&'static str, &'static Language>,
}

impl LanguageRegistry {
    pub fn builtin() -> &'static Self {
        &REGISTRY
    }

    fn new() -> Self {
        let mut registry = Self {
            names: HashMap::new(),
            extensions: HashMap::new(),
            extensions_lower: HashMap::new(),
            filenames: HashMap::new(),
            filename_prefixes: Vec::new(),
            shebangs: HashMap::new(),
        };

        for language in LANGUAGES {
            registry.names.insert(language.name, language);
            for &extension in language.extensions {
                registry.extensions.entry(extension).or_insert(language);
                let lower = extension.to_ascii_lowercase();
                registry.extensions_lower.entry(lower).or_insert(language);
            }
            for &filename in language.filenames {
                registry.filenames.entry(filename).or_insert(language);
            }
            for &prefix in language.filename_prefixes {
                registry.filename_prefixes.push((prefix, language));
            }
            for &shebang in language.shebangs {
                registry.shebangs.entry(shebang).or_insert(language);
            }
        }
        registry.filename_prefixes.sort_by_key(|(prefix, _)| std::cmp::Reverse(prefix.len()));
        registry
    }

    pub fn by_name(&self, name: &str) -> Option<&'static Language> {
        self.names.get(name).copied()
    }

    pub fn by_extension(&self, extension: &str) -> Option<&'static Language> {
        let extension = extension.strip_prefix('.').unwrap_or(extension);
        self.extensions
            .get(extension)
            .or_else(|| self.extensions_lower.get(&extension.to_ascii_lowercase()))
            .copied()
    }

    pub fn by_filename(&self, filename: &str) -> Option<&'static Language> {
        self.filenames.get(filename).copied().or_else(|| {
            self.filename_prefixes
                .iter()
                .find(|(prefix, _)| filename.starts_with(prefix))
                .map(|(_, language)| *language)
        })
    }

    /// Detect a language from the path alone (extension, filename, or filename prefix).
    pub fn by_path(&self, path: &Path) -> Option<&'static Language> {
        let filename = path.file_name()?.to_str()?;
        if let Some(language) = self.by_filename(filename) {
            return Some(language);
        }
        if let Some(extension) = path.extension().and_then(|extension| extension.to_str()) {
            return self.by_extension(extension);
        }
        if let Some(extension) = filename.strip_prefix('.') {
            return self.by_extension(extension);
        }
        None
    }

    /// Detect a language from a shebang line at the start of `content`.
    pub fn by_shebang(&self, content: &[u8]) -> Option<&'static Language> {
        if !content.starts_with(b"#!") {
            return None;
        }
        let end = content.iter().position(|&byte| byte == b'\n').unwrap_or(content.len());
        let line = std::str::from_utf8(&content[..end]).ok()?.trim_start_matches("#!").trim();
        let mut tokens = line.split_whitespace();
        let mut interpreter = tokens.next()?;
        if interpreter.rsplit('/').next() == Some("env") {
            interpreter = tokens.find(|token| !token.starts_with('-') && !token.contains('='))?;
        }
        let interpreter = interpreter.rsplit('/').next()?;
        let base = interpreter
            .split(['.', '-'])
            .next()
            .unwrap_or(interpreter)
            .trim_end_matches(|c: char| c.is_ascii_digit())
            .to_ascii_lowercase();
        self.shebangs
            .get(base.as_str())
            .copied()
            .or_else(|| if base == "nodejs" { self.by_name("JavaScript") } else { None })
    }

    /// Detect a language from the path, falling back to the shebang line.
    pub fn detect(&self, path: &Path, content: &[u8]) -> Option<&'static Language> {
        self.by_path(path).or_else(|| self.by_shebang(content))
    }

    pub fn languages(&self) -> impl Iterator<Item = &'static Language> {
        self.names.values().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_filenames_shebangs_and_missing_extensions() {
        let registry = LanguageRegistry::builtin();
        assert_eq!(registry.by_path(Path::new("Makefile")).map(|l| l.name), Some("make"));
        assert_eq!(registry.by_path(Path::new("Dockerfile")).map(|l| l.name), Some("Dockerfile"));
        assert_eq!(
            registry.by_path(Path::new("Dockerfile.build")).map(|l| l.name),
            Some("Dockerfile")
        );
        assert_eq!(registry.by_path(Path::new("justfile")).map(|l| l.name), Some("Justfile"));
        assert_eq!(registry.by_path(Path::new("a.xsd")).map(|l| l.name), Some("XSD"));
        assert_eq!(registry.by_path(Path::new("a.bib")).map(|l| l.name), Some("TeX"));
        assert_eq!(registry.by_path(Path::new("a.properties")).map(|l| l.name), Some("Properties"));
        assert_eq!(registry.by_path(Path::new("a.diff")).map(|l| l.name), Some("diff"));
        assert_eq!(
            registry.by_shebang(b"#!/usr/bin/env bash\n").map(|l| l.name),
            Some("Bourne Again Shell")
        );
        assert_eq!(
            registry.by_shebang(b"#!/usr/bin/env python3\n").map(|l| l.name),
            Some("Python")
        );
        assert_eq!(registry.by_shebang(b"#!/usr/bin/env perl\n").map(|l| l.name), Some("Perl"));
        assert_eq!(
            registry.by_path(Path::new(".code-workspace")).map(|l| l.name),
            Some("VSCode Workspace")
        );
        assert_eq!(registry.by_path(Path::new(".editorconfig")).map(|l| l.name), Some("INI"));
        assert_eq!(registry.by_path(Path::new(".clang-format")).map(|l| l.name), Some("YAML"));
        assert_eq!(
            registry.by_path(Path::new(".github/workflows/ci.yml")).map(|l| l.name),
            Some("YAML")
        );
    }

    #[test]
    fn all_languages_have_unique_names_and_no_extension_collisions() {
        let registry = LanguageRegistry::builtin();
        assert!(registry.languages().count() > 100);
        assert_eq!(registry.languages().filter(|l| l.extensions.contains(&"rs")).count(), 1);
        for language in LANGUAGES {
            for extension in language.extensions {
                assert_eq!(
                    registry.extensions.get(extension).map(|found| found.name),
                    Some(language.name),
                    "extension {extension} is registered by more than one language"
                );
            }
        }
    }
}
