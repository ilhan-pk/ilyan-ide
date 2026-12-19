//! Project scaffolding, templates, file search, basic formatting and
//! ZIP (stored / no compression) export + import for ILYAN IDE projects.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectKind {
    Java,
    Rust,
    Web,
    Python,
    Blank,
}

impl ProjectKind {
    pub fn label(&self) -> &'static str {
        match self {
            ProjectKind::Java => "Java",
            ProjectKind::Rust => "Rust",
            ProjectKind::Web => "Web (HTML/CSS/JS)",
            ProjectKind::Python => "Python",
            ProjectKind::Blank => "Blank",
        }
    }
    /// Lucide icon name (see icons.rs / assets/icons).
    pub fn icon_name(&self) -> &'static str {
        match self {
            ProjectKind::Java => "coffee",
            ProjectKind::Rust => "cog",
            ProjectKind::Web => "globe",
            ProjectKind::Python => "file-code",
            ProjectKind::Blank => "file-text",
        }
    }
    pub fn blurb(&self) -> &'static str {
        match self {
            ProjectKind::Java => "Single-file Java app. Run on Android with the bundled Java engine.",
            ProjectKind::Rust => "Cargo project. Edit here, run on desktop or export ZIP to build anywhere.",
            ProjectKind::Web => "index.html + style.css + app.js. Run opens it in your browser.",
            ProjectKind::Python => "Python script project. Run on desktop with python3.",
            ProjectKind::Blank => "Empty project with a README. Add any files you like.",
        }
    }
    pub fn run_hint(&self) -> &'static str {
        match self {
            ProjectKind::Java => "Runs on Android & desktop",
            ProjectKind::Rust => "Runs on desktop; on Android use Export ZIP / GitHub Actions",
            ProjectKind::Web => "Runs in browser on Android & desktop",
            ProjectKind::Python => "Runs on desktop with python3",
            ProjectKind::Blank => "Add code files, then press Run",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub name: String,
    pub kind: ProjectKind,
    pub created_unix: u64,
}

#[derive(Debug, Clone)]
pub struct ProjectInfo {
    pub root: PathBuf,
    pub manifest: ProjectManifest,
}

pub fn sanitize_name(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.trim().chars() {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else if ch.is_whitespace() {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "my_project".to_string()
    } else {
        trimmed
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Create a new project under `base_dir/<name>` from a template.
pub fn create_project(base_dir: &Path, raw_name: &str, kind: ProjectKind) -> std::io::Result<PathBuf> {
    let name = sanitize_name(raw_name);
    let root = base_dir.join(&name);
    fs::create_dir_all(root.join(".ilyan"))?;
    let manifest = ProjectManifest {
        name: name.clone(),
        kind,
        created_unix: now_unix(),
    };
    fs::write(
        root.join(".ilyan").join("project.json"),
        serde_json::to_string_pretty(&manifest).unwrap_or_default(),
    )?;

    let cargo_name = name.replace('_', "-").to_lowercase();
    match kind {
        ProjectKind::Java => {
            write_if_absent(
                &root,
                "Main.java",
                "public class Main {\n    public static void main(String[] args) {\n        System.out.println(\"Hello from ILYAN IDE!\");\n        int total = add(20, 22);\n        System.out.println(\"20 + 22 = \" + total);\n    }\n\n    static int add(int a, int b) {\n        return a + b;\n    }\n}\n",
            )?;
            write_if_absent(&root, "README.md", &format!("# {name}\n\nCreated with ILYAN IDE (Java).\n\nPress **Run** in ILYAN IDE to compile and run `Main.java`.\n"))?;
        }
        ProjectKind::Rust => {
            write_if_absent(
                &root,
                "Cargo.toml",
                &format!("[package]\nname = \"{cargo_name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n"),
            )?;
            fs::create_dir_all(root.join("src"))?;
            write_if_absent(
                &root,
                "src/main.rs",
                "fn main() {\n    println!(\"Hello from ILYAN IDE!\");\n    println!(\"20 + 22 = {}\", add(20, 22));\n}\n\nfn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
            )?;
            write_if_absent(&root, "README.md", &format!("# {name}\n\nCreated with ILYAN IDE (Rust).\n\nOn desktop: press **Run** (uses `cargo run`).\nOn Android this toolchain is not bundled: use **Tools → Export ZIP**, then build anywhere with `cargo build`.\n"))?;
        }
        ProjectKind::Web => {
            write_if_absent(
                &root,
                "index.html",
                "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"UTF-8\" />\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\" />\n  <title>Hello from ILYAN IDE</title>\n  <link rel=\"stylesheet\" href=\"style.css\" />\n</head>\n<body>\n  <main class=\"card\">\n    <h1>Hello from ILYAN IDE</h1>\n    <p id=\"msg\">Press the button:</p>\n    <button id=\"btn\" onclick=\"greet()\">Click me</button>\n  </main>\n  <script src=\"app.js\"></script>\n</body>\n</html>\n",
            )?;
            write_if_absent(
                &root,
                "style.css",
                "body {\n  font-family: system-ui, sans-serif;\n  background: linear-gradient(135deg, #0b1020, #12294d);\n  color: #e8f4ff;\n  display: grid;\n  place-items: center;\n  min-height: 100vh;\n  margin: 0;\n}\n.card {\n  text-align: center;\n  padding: 2rem 3rem;\n  border-radius: 16px;\n  background: rgba(255, 255, 255, 0.06);\n}\nbutton {\n  padding: 0.6rem 1.4rem;\n  border: 0;\n  border-radius: 999px;\n  background: #22d3ee;\n  font-weight: 700;\n  cursor: pointer;\n}\n",
            )?;
            write_if_absent(
                &root,
                "app.js",
                "function greet() {\n  const el = document.getElementById('msg');\n  el.textContent = 'Hello from ILYAN IDE JavaScript!';\n}\n",
            )?;
            write_if_absent(&root, "README.md", &format!("# {name}\n\nCreated with ILYAN IDE (Web).\n\nPress **Run** to open `index.html` in your browser.\n"))?;
        }
        ProjectKind::Python => {
            write_if_absent(
                &root,
                "main.py",
                "def add(a, b):\n    return a + b\n\n\ndef main():\n    print('Hello from ILYAN IDE!')\n    print('20 + 22 =', add(20, 22))\n\n\nif __name__ == '__main__':\n    main()\n",
            )?;
            write_if_absent(&root, "README.md", &format!("# {name}\n\nCreated with ILYAN IDE (Python).\n\nOn desktop press **Run** (python3). On Android export the ZIP and run anywhere.\n"))?;
        }
        ProjectKind::Blank => {
            write_if_absent(&root, "README.md", &format!("# {name}\n\nCreated with ILYAN IDE.\n"))?;
            write_if_absent(&root, "main.txt", "Start writing here...\n")?;
        }
    }
    Ok(root)
}

fn write_if_absent(root: &Path, rel: &str, contents: &str) -> std::io::Result<()> {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if !path.exists() {
        fs::write(&path, contents)?;
    }
    Ok(())
}

pub fn detect_kind(root: &Path) -> ProjectKind {
    if root.join("Cargo.toml").exists() {
        ProjectKind::Rust
    } else if root.join("index.html").exists() {
        ProjectKind::Web
    } else if root.join("main.py").exists() || root.join("Main.java").exists() {
        if root.join("Main.java").exists() {
            ProjectKind::Java
        } else {
            ProjectKind::Python
        }
    } else {
        ProjectKind::Blank
    }
}

/// List projects directly under `base_dir`.
pub fn list_projects(base_dir: &Path) -> Vec<ProjectInfo> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(base_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let root = entry.path();
        if !root.is_dir() {
            continue;
        }
        let manifest_path = root.join(".ilyan").join("project.json");
        let manifest = fs::read_to_string(&manifest_path)
            .ok()
            .and_then(|s| serde_json::from_str::<ProjectManifest>(&s).ok())
            .unwrap_or_else(|| ProjectManifest {
                name: entry.file_name().to_string_lossy().into_owned(),
                kind: detect_kind(&root),
                created_unix: 0,
            });
        out.push(ProjectInfo { root, manifest });
    }
    out.sort_by(|a, b| b.manifest.created_unix.cmp(&a.manifest.created_unix));
    out
}

/// Recursively list files under root (relative ordering stable, dirs first per level).
pub fn list_tree(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        let mut items: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        items.sort();
        // Files and folders interleaved alphabetically, but skip heavy dirs.
        for p in items {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if matches!(name.as_str(), "target" | ".git" | "node_modules" | "__pycache__") {
                continue;
            }
            if name == ".ilyen" {
                continue;
            }
            out.push(p.clone());
            if p.is_dir() {
                walk(&p, root, out);
            }
        }
        let _ = root;
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub path: PathBuf,
    pub line_no: usize,
    pub line: String,
}

const SKIP_EXTS: &[&str] = &["png", "jpg", "jpeg", "gif", "so", "apk", "class", "jar", "zip", "ico", "woff", "woff2", "mp3", "mp4"];

pub fn search_in_files(root: &Path, query: &str, max: usize) -> Vec<SearchHit> {
    let q = query.to_lowercase();
    let mut hits = Vec::new();
    if q.trim().is_empty() {
        return hits;
    }
    for path in list_tree(root) {
        if hits.len() >= max {
            break;
        }
        if !path.is_file() {
            continue;
        }
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if SKIP_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let Ok(meta) = fs::metadata(&path) else { continue };
        if meta.len() > 1_000_000 {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else { continue };
        for (i, line) in text.lines().enumerate() {
            if line.to_lowercase().contains(&q) {
                hits.push(SearchHit {
                    path: path.clone(),
                    line_no: i + 1,
                    line: line.trim().to_string(),
                });
                if hits.len() >= max {
                    break;
                }
            }
        }
    }
    hits
}

/// Basic formatter: trims trailing whitespace everywhere and re-indents
/// brace-based languages by brace depth. Python/HTML only get the trim
/// (plus a final newline). Intentionally conservative — it never
/// reorders or rewrites code beyond indentation of whole lines.
pub fn format_code(text: &str, path: &Path) -> String {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let brace_lang = matches!(
        ext.as_str(),
        "java" | "rs" | "js" | "ts" | "c" | "h" | "cpp" | "hpp" | "kt" | "kts" | "css" | "cs" | "go"
    );

    let mut out: Vec<String> = Vec::new();
    let mut depth: i32 = 0;
    for raw_line in text.lines() {
        let trimmed_end = raw_line.trim_end();
        if !brace_lang {
            out.push(trimmed_end.to_string());
            continue;
        }
        let trimmed = trimmed_end.trim();
        if trimmed.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut line_depth = depth;
        if trimmed.starts_with('}') || trimmed.starts_with(')') || trimmed.starts_with(']') {
            line_depth = (depth - 1).max(0);
        }
        out.push(format!("{}{}", "    ".repeat(line_depth as usize), trimmed));
        // Naive brace accounting outside of strings/comments is hard;
        // count braces on the trimmed line (good enough for a basic formatter).
        let opens = trimmed.chars().filter(|&c| c == '{').count() as i32;
        let closes = trimmed.chars().filter(|&c| c == '}').count() as i32;
        depth = (depth + opens - closes).max(0);
    }
    let mut result = out.join("\n");
    if !result.is_empty() && !result.ends_with('\n') {
        result.push('\n');
    }
    result
}

// ---------------------------------------------------------------------------
// CRC32 + ZIP (stored, no compression) export / import
// ---------------------------------------------------------------------------

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
        }
        table[i as usize] = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

struct ZipEntry {
    name: String,
    data: Vec<u8>,
}

fn collect_entries(root: &Path) -> Vec<ZipEntry> {
    let mut entries = Vec::new();
    let skip: BTreeSet<String> = ["target", ".git", "node_modules", "__pycache__"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    for path in list_tree(root) {
        if !path.is_file() {
            continue;
        }
        let rel = match path.strip_prefix(root) {
            Ok(r) => r.to_string_lossy().replace('\\', "/"),
            Err(_) => continue,
        };
        if rel.split('/').any(|seg| skip.contains(seg)) {
            continue;
        }
        let Ok(data) = fs::read(&path) else { continue };
        entries.push(ZipEntry { name: rel, data });
    }
    entries
}

/// Write `root` as a stored-method ZIP to `out_path`. Returns entry count.
pub fn export_zip(root: &Path, out_path: &Path) -> std::io::Result<usize> {
    let entries = collect_entries(root);
    let mut buf: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    for e in &entries {
        let crc = crc32(&e.data);
        let offset = buf.len() as u32;
        let name_len = e.name.len() as u16;
        let size = e.data.len() as u32;
        // Local file header
        buf.extend_from_slice(b"PK\x03\x04");
        buf.extend_from_slice(&30u16.to_le_bytes()); // version needed
        buf.extend_from_slice(&0u16.to_le_bytes()); // flags
        buf.extend_from_slice(&0u16.to_le_bytes()); // method = stored
        buf.extend_from_slice(&0u16.to_le_bytes()); // time
        buf.extend_from_slice(&0x21u16.to_le_bytes()); // date ~1980-01-01
        buf.extend_from_slice(&crc.to_le_bytes());
        buf.extend_from_slice(&size.to_le_bytes());
        buf.extend_from_slice(&size.to_le_bytes());
        buf.extend_from_slice(&name_len.to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes()); // extra len
        buf.extend_from_slice(e.name.as_bytes());
        buf.extend_from_slice(&e.data);
        // Central directory entry
        central.extend_from_slice(b"PK\x01\x02");
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&30u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0u16.to_le_bytes()); // flags
        central.extend_from_slice(&0u16.to_le_bytes()); // method
        central.extend_from_slice(&0u16.to_le_bytes()); // time
        central.extend_from_slice(&0x21u16.to_le_bytes()); // date
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&name_len.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra
        central.extend_from_slice(&0u16.to_le_bytes()); // comment
        central.extend_from_slice(&0u16.to_le_bytes()); // disk
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(e.name.as_bytes());
    }
    let cd_offset = buf.len() as u32;
    let cd_size = central.len() as u32;
    buf.extend_from_slice(&central);
    // End of central directory
    buf.extend_from_slice(b"PK\x05\x06");
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    buf.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    buf.extend_from_slice(&cd_size.to_le_bytes());
    buf.extend_from_slice(&cd_offset.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut f = fs::File::create(out_path)?;
    f.write_all(&buf)?;
    Ok(entries.len())
}

/// Import a stored-method ZIP (as produced by [`export_zip`]) into `dest`.
/// Returns number of files written. Entries with `..`/absolute paths are skipped.
pub fn import_zip(zip_path: &Path, dest: &Path) -> std::io::Result<usize> {
    let mut f = fs::File::open(zip_path)?;
    let mut data = Vec::new();
    f.read_to_end(&mut data)?;
    import_zip_bytes(&data, dest)
}

pub fn import_zip_bytes(data: &[u8], dest: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(dest)?;
    let mut written = 0usize;
    let mut i = 0usize;
    while i + 30 <= data.len() {
        if &data[i..i + 4] != b"PK\x03\x04" {
            break;
        }
        let u16le = |o: usize| u16::from_le_bytes([data[o], data[o + 1]]) as usize;
        let u32le = |o: usize| u32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]) as usize;
        let method = u16le(i + 8);
        let comp_size = u32le(i + 18);
        let name_len = u16le(i + 26);
        let extra_len = u16le(i + 28);
        let name_start = i + 30;
        let data_start = name_start + name_len + extra_len;
        if data_start + comp_size > data.len() {
            break;
        }
        let name = String::from_utf8_lossy(&data[name_start..name_start + name_len]).into_owned();
        let safe = !name.starts_with('/') && !name.split('/').any(|s| s == "..");
        if safe && method == 0 && !name.ends_with('/') && !name.is_empty() {
            let out = dest.join(&name);
            if let Some(parent) = out.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&out, &data[data_start..data_start + comp_size])?;
            written += 1;
        }
        i = data_start + comp_size;
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn sanitize_handles_spaces_and_symbols() {
        assert_eq!(sanitize_name("My Cool App!"), "My_Cool_App");
        assert_eq!(sanitize_name("   "), "my_project");
    }

    #[test]
    fn create_java_project_and_zip_roundtrip() {
        let base = std::env::temp_dir().join(format!("ilyan_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let root = create_project(&base, "Demo App", ProjectKind::Java).unwrap();
        assert!(root.join("Main.java").exists());
        assert!(root.join(".ilyan").join("project.json").exists());

        let zip = base.join("demo.zip");
        let n = export_zip(&root, &zip).unwrap();
        assert!(n >= 2);
        let dest = base.join("imported");
        let m = import_zip(&zip, &dest).unwrap();
        assert_eq!(m, n);
        assert!(dest.join("Main.java").exists());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn format_reindents_braces() {
        let src = "public class Main {\npublic static void main(String[] args) {\nSystem.out.println(\"hi\");\n}\n}\n";
        let out = format_code(src, Path::new("Main.java"));
        assert!(out.contains("    public static void main"));
        assert!(out.contains("        System.out.println"));
    }
}
