//! Lightweight syntax highlighting for the ILYAN IDE editor.
//! Produces an `egui::text::LayoutJob` for use as a `TextEdit` layouter.
//! Covers Java, Rust, Kotlin/C-family, JS/TS, Python, HTML, CSS and JSON.

use eframe::egui;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontId};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lang {
    Java,
    Rust,
    CLike,
    Script, // JS / TS
    Python,
    Html,
    Css,
    Json,
    Shell,
    Plain,
}

pub fn lang_for_path(path: &Path) -> Lang {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    match ext.as_str() {
        "java" => Lang::Java,
        "rs" => Lang::Rust,
        "kt" | "kts" | "c" | "h" | "cpp" | "hpp" | "cc" | "cs" | "go" | "swift" => Lang::CLike,
        "js" | "ts" | "jsx" | "tsx" | "mjs" => Lang::Script,
        "py" => Lang::Python,
        "html" | "htm" | "xml" | "vue" => Lang::Html,
        "css" | "scss" => Lang::Css,
        "json" => Lang::Json,
        "sh" | "bash" => Lang::Shell,
        _ => {
            if name == "Cargo.toml" || name == "AndroidManifest.xml" && ext == "toml" {
                Lang::Plain
            } else if ext == "toml" {
                Lang::Plain
            } else {
                Lang::Plain
            }
        }
    }
}

const C_KEYWORDS: &[&str] = &[
    "public", "private", "protected", "class", "interface", "enum", "extends", "implements",
    "static", "final", "abstract", "void", "int", "long", "double", "float", "boolean", "char",
    "byte", "short", "new", "return", "if", "else", "for", "while", "do", "switch", "case",
    "break", "continue", "default", "throw", "throws", "try", "catch", "finally", "this",
    "super", "instanceof", "import", "package", "var", "val", "fun", "object", "data", "sealed",
    "when", "is", "in", "out", "typealias", "companion", "init", "get", "set", "suspend",
    "inline", "operator", "override", "lateinit", "const", "volatile", "synchronized",
    "transient", "native", "goto", "sizeof", "typedef", "struct", "union", "unsigned", "signed",
    "extern", "register", "true", "false", "null", "nullptr", "func", "package", "defer", "go",
    "chan", "map", "range", "fallthrough", "select",
];
const RUST_KEYWORDS: &[&str] = &[
    "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "use", "mod", "crate", "self",
    "Self", "super", "const", "static", "ref", "move", "loop", "for", "while", "in", "if", "else",
    "match", "return", "break", "continue", "type", "where", "dyn", "async", "await", "unsafe",
    "extern", "true", "false", "gen", "macro_rules", "as", "box",
];
const JS_KEYWORDS: &[&str] = &[
    "const", "let", "var", "function", "return", "if", "else", "for", "while", "do", "switch",
    "case", "break", "continue", "new", "class", "extends", "super", "this", "typeof",
    "instanceof", "in", "of", "try", "catch", "finally", "throw", "async", "await", "yield",
    "static", "get", "set", "delete", "void", "from", "import", "export", "default", "null",
    "undefined", "true", "false",
];
const PY_KEYWORDS: &[&str] = &[
    "def", "class", "return", "if", "elif", "else", "for", "while", "in", "is", "not", "and",
    "or", "import", "from", "as", "try", "except", "finally", "raise", "with", "lambda", "pass",
    "break", "continue", "yield", "async", "await", "global", "nonlocal", "assert", "del",
    "True", "False", "None",
];

fn keywords_for(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Java | Lang::CLike => C_KEYWORDS,
        Lang::Rust => RUST_KEYWORDS,
        Lang::Script => JS_KEYWORDS,
        Lang::Python => PY_KEYWORDS,
        _ => &[],
    }
}

// Futuristic palette on dark background.
const COL_DEFAULT: Color32 = Color32::from_rgb(0xD6, 0xDE, 0xEB);
const COL_KEYWORD: Color32 = Color32::from_rgb(0xC7, 0x92, 0xEA);
const COL_STRING: Color32 = Color32::from_rgb(0xC3, 0xE8, 0x8A);
const COL_NUMBER: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x6B);
const COL_COMMENT: Color32 = Color32::from_rgb(0x6B, 0x7A, 0x90);
const COL_TYPE: Color32 = Color32::from_rgb(0x4E, 0xC9, 0xE8);
const COL_FUNCTION: Color32 = Color32::from_rgb(0xFF, 0xE0, 0x7A);
const COL_TAG: Color32 = Color32::from_rgb(0x4E, 0xC9, 0xE8);
const COL_ATTR: Color32 = Color32::from_rgb(0x8A, 0xC9, 0xFF);
const COL_PREPROC: Color32 = Color32::from_rgb(0x7F, 0xDB, 0xDA);

#[derive(Clone, Copy, PartialEq)]
enum Tok {
    Plain,
    Keyword,
    Str,
    Number,
    Comment,
    Type,
    Function,
    Tag,
    Attr,
    Preproc,
}

fn color_of(t: Tok) -> Color32 {
    match t {
        Tok::Plain => COL_DEFAULT,
        Tok::Keyword => COL_KEYWORD,
        Tok::Str => COL_STRING,
        Tok::Number => COL_NUMBER,
        Tok::Comment => COL_COMMENT,
        Tok::Type => COL_TYPE,
        Tok::Function => COL_FUNCTION,
        Tok::Tag => COL_TAG,
        Tok::Attr => COL_ATTR,
        Tok::Preproc => COL_PREPROC,
    }
}

fn push_sec(job: &mut LayoutJob, range: std::ops::Range<usize>, tok: Tok, font_id: &FontId) {
    if range.start >= range.end {
        return;
    }
    job.sections.push(egui::text::LayoutSection {
        leading_space: 0.0,
        byte_range: range,
        format: TextFormat {
            font_id: font_id.clone(),
            color: color_of(tok),
            ..Default::default()
        },
    });
}

pub fn highlight(text: &str, lang: Lang, font_size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font_id = FontId::monospace(font_size);

    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let n = chars.len();
    let byte_at = |i: usize| -> usize {
        if i < n {
            chars[i].0
        } else {
            text.len()
        }
    };
    let ch = |i: usize| -> char {
        if i < n {
            chars[i].1
        } else {
            '\0'
        }
    };

    let keywords = keywords_for(lang);
    let mut i = 0usize;
    let mut plain_start = 0usize;


    while i < n {
        let c = ch(i);
        let start_byte = byte_at(i);

        // Comments
        let is_line_comment = (lang != Lang::Python
            && lang != Lang::Html
            && lang != Lang::Css
            && c == '/'
            && ch(i + 1) == '/')
            || ((lang == Lang::Python || lang == Lang::Shell) && c == '#');
        if is_line_comment {
            if plain_start < start_byte {
                push_sec(&mut job, plain_start..start_byte, Tok::Plain, &font_id);
            }
            let mut j = i;
            while j < n && ch(j) != '\n' {
                j += 1;
            }
            push_sec(&mut job, start_byte..byte_at(j), Tok::Comment, &font_id);
            i = j;
            plain_start = byte_at(i);
            continue;
        }
        if lang != Lang::Python && lang != Lang::Html && c == '/' && ch(i + 1) == '*' {
            if plain_start < start_byte {
                push_sec(&mut job, plain_start..start_byte, Tok::Plain, &font_id);
            }
            let mut j = i + 2;
            while j < n && !(ch(j) == '*' && ch(j + 1) == '/') {
                j += 1;
            }
            j = (j + 2).min(n);
            push_sec(&mut job, start_byte..byte_at(j), Tok::Comment, &font_id);
            i = j;
            plain_start = byte_at(i);
            continue;
        }
        if lang == Lang::Html && c == '<' && ch(i + 1) == '!' && ch(i + 2) == '-' && ch(i + 3) == '-' {
            if plain_start < start_byte {
                push_sec(&mut job, plain_start..start_byte, Tok::Plain, &font_id);
            }
            let mut j = i + 4;
            while j < n && !(ch(j) == '-' && ch(j + 1) == '-' && ch(j + 2) == '>') {
                j += 1;
            }
            j = (j + 3).min(n);
            push_sec(&mut job, start_byte..byte_at(j), Tok::Comment, &font_id);
            i = j;
            plain_start = byte_at(i);
            continue;
        }

        // Strings
        if c == '"' || c == '\'' || (c == '`' && lang == Lang::Script) {
            if plain_start < start_byte {
                push_sec(&mut job, plain_start..start_byte, Tok::Plain, &font_id);
            }
            // Rust raw strings r#"..."# — handled by identifier logic below.
            let quote = c;
            let mut j = i + 1;
            while j < n {
                if ch(j) == '\\' {
                    j += 2;
                    continue;
                }
                if ch(j) == quote {
                    j += 1;
                    break;
                }
                if ch(j) == '\n' && quote != '`' {
                    break;
                }
                j += 1;
            }
            push_sec(&mut job, start_byte..byte_at(j.min(n)), Tok::Str, &font_id);
            i = j.min(n);
            plain_start = byte_at(i);
            continue;
        }

        // Rust raw string prefix r"..." / r#"..."#
        if lang == Lang::Rust && c == 'r' && (ch(i + 1) == '"' || ch(i + 1) == '#') {
            let prev_is_ident = i > 0 && (ch(i - 1).is_alphanumeric() || ch(i - 1) == '_');
            if !prev_is_ident {
                if plain_start < start_byte {
                    push_sec(&mut job, plain_start..start_byte, Tok::Plain, &font_id);
                }
                let mut j = i + 1;
                let mut hashes = 0;
                while ch(j) == '#' {
                    hashes += 1;
                    j += 1;
                }
                if ch(j) == '"' {
                    j += 1;
                    while j < n {
                        if ch(j) == '"' {
                            let mut ok = true;
                            for k in 0..hashes {
                                if ch(j + 1 + k) != '#' {
                                    ok = false;
                                    break;
                                }
                            }
                            if ok {
                                j += 1 + hashes;
                                break;
                            }
                        }
                        j += 1;
                    }
                }
                push_sec(&mut job, start_byte..byte_at(j.min(n)), Tok::Str, &font_id);
                i = j.min(n);
                plain_start = byte_at(i);
                continue;
            }
        }

        // Preprocessor (#include, #[derive], #define) — Rust attributes & C
        if c == '#' && matches!(lang, Lang::CLike | Lang::Java | Lang::Rust) {
            let next = ch(i + 1);
            if next.is_ascii_alphabetic() || next == '[' {
                if plain_start < start_byte {
                    push_sec(&mut job, plain_start..start_byte, Tok::Plain, &font_id);
                }
                let mut j = i + 1;
                while j < n && (ch(j).is_alphanumeric() || ch(j) == '_' || ch(j) == '[' || ch(j) == ']' || ch(j) == '(' || ch(j) == ')' || ch(j) == ' ' || ch(j) == ',' || ch(j) == ':') {
                    j += 1;
                    if ch(j) == '\n' {
                        break;
                    }
                    if j - i > 60 {
                        break;
                    }
                }
                push_sec(&mut job, start_byte..byte_at(j), Tok::Preproc, &font_id);
                i = j;
                plain_start = byte_at(i);
                continue;
            }
        }

        // HTML tags
        if lang == Lang::Html && c == '<' {
            if plain_start < start_byte {
                push_sec(&mut job, plain_start..start_byte, Tok::Plain, &font_id);
            }
            let mut j = i + 1;
            // tag name / closing
            let tag_start = j;
            if ch(j) == '/' {
                j += 1;
            }
            while j < n && (ch(j).is_alphanumeric() || ch(j) == '-' || ch(j) == '!') {
                j += 1;
            }
            if tag_start < j {
                push_sec(&mut job, byte_at(i)..byte_at(j), Tok::Tag, &font_id);
            }
            // attributes until '>' — handled in plain flow by scanning here
            let mut k = j;
            while k < n && ch(k) != '>' && ch(k) != '\n' {
                k += 1;
            }
            // attr names inside (i..k) get Attr color via mini-scan
            let mut m = j;
            let mut last = byte_at(j);
            while m < k {
                if ch(m).is_alphabetic() || ch(m) == '-' {
                    let s = m;
                    while m < k && (ch(m).is_alphanumeric() || ch(m) == '-' || ch(m) == '_') {
                        m += 1;
                    }
                    if s > j || byte_at(s) > last {
                        if last < byte_at(s) {
                            push_sec(&mut job, last..byte_at(s), Tok::Plain, &font_id);
                        }
                    }
                    push_sec(&mut job, byte_at(s)..byte_at(m), Tok::Attr, &font_id);
                    last = byte_at(m);
                } else {
                    m += 1;
                }
            }
            if last < byte_at(k.min(n)) {
                push_sec(&mut job, last..byte_at(k.min(n)), Tok::Plain, &font_id);
            }
            i = k;
            plain_start = byte_at(i);
            continue;
        }

        // Numbers
        if c.is_ascii_digit() {
            if plain_start < start_byte {
                push_sec(&mut job, plain_start..start_byte, Tok::Plain, &font_id);
            }
            let mut j = i;
            while j < n && (ch(j).is_ascii_alphanumeric() || ch(j) == '.' || ch(j) == '_') {
                // stop '.' if not followed by digit (e.g. method call)
                if ch(j) == '.' && !ch(j + 1).is_ascii_digit() {
                    break;
                }
                j += 1;
            }
            push_sec(&mut job, start_byte..byte_at(j), Tok::Number, &font_id);
            i = j;
            plain_start = byte_at(i);
            continue;
        }

        // Identifiers / keywords / types / function calls
        if c.is_alphabetic() || c == '_' || c == '$' {
            let mut j = i;
            while j < n && (ch(j).is_alphanumeric() || ch(j) == '_' || ch(j) == '$') {
                j += 1;
            }
            let word = &text[start_byte..byte_at(j)];
            let is_keyword = keywords.contains(&word);
            let is_type = word.chars().next().map(|f| f.is_uppercase()).unwrap_or(false);
            let is_func = {
                let mut k = j;
                while k < n && (ch(k) == ' ' || ch(k) == '\t') {
                    k += 1;
                }
                ch(k) == '('
            };
            let tok = if is_keyword {
                if lang == Lang::Json {
                    Tok::Attr
                } else {
                    Tok::Keyword
                }
            } else if is_type {
                Tok::Type
            } else if is_func {
                Tok::Function
            } else {
                Tok::Plain
            };
            if plain_start < start_byte {
                push_sec(&mut job, plain_start..start_byte, Tok::Plain, &font_id);
            } else if tok == Tok::Plain {
                // extend plain run
                i = j;
                continue;
            }
            push_sec(&mut job, start_byte..byte_at(j), tok, &font_id);
            i = j;
            plain_start = byte_at(i);
            continue;
        }

        i += 1;
    }
    if plain_start < text.len() {
        push_sec(&mut job, plain_start..text.len(), Tok::Plain, &font_id);
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_and_strings_tagged() {
        let job = highlight("fn main() { let s = \"hi\"; }", Lang::Rust, 14.0);
        let text_for = |job: &LayoutJob, idx: usize| {
            let s = &job.sections[idx];
            s.format.color
        };
        // At least one keyword-colored and one string-colored section.
        assert!(job.sections.iter().any(|s| s.format.color == COL_KEYWORD));
        assert!(job.sections.iter().any(|s| s.format.color == COL_STRING));
        let _ = text_for;
    }

    #[test]
    fn html_tag_colored() {
        let job = highlight("<div class=\"x\">hi</div>", Lang::Html, 14.0);
        assert!(job.sections.iter().any(|s| s.format.color == COL_TAG));
        assert!(job.sections.iter().any(|s| s.format.color == COL_ATTR));
    }
}
