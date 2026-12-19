//! Lucide icon pack (https://lucide.dev, ISC licensed), fetched from the
//! online repository by `scripts/fetch-icons.sh` and embedded into the
//! binary with `include_bytes!`. No emojis anywhere in the UI — every
//! visual glyph is a professional Lucide line icon.

use eframe::egui::{self, Color32, Image, Sense, Ui};

macro_rules! icon_bytes {
    ($name:ident, $file:expr) => {
        const $name: &[u8] = include_bytes!(concat!("../assets/icons/", $file));
    };
}

icon_bytes!(FOLDER, "folder.svg");
icon_bytes!(FOLDER_OPEN, "folder-open.svg");
icon_bytes!(FOLDER_PLUS, "folder-plus.svg");
icon_bytes!(FILE, "file.svg");
icon_bytes!(FILE_CODE, "file-code.svg");
icon_bytes!(FILE_TEXT, "file-text.svg");
icon_bytes!(FILE_PLUS, "file-plus.svg");
icon_bytes!(IMAGE, "image.svg");
icon_bytes!(ARCHIVE, "archive.svg");
icon_bytes!(PLAY, "play.svg");
icon_bytes!(STOP, "square.svg");
icon_bytes!(SAVE, "save.svg");
icon_bytes!(SEARCH, "search.svg");
icon_bytes!(REPLACE, "replace.svg");
icon_bytes!(PLUS, "plus.svg");
icon_bytes!(X, "x.svg");
icon_bytes!(TRASH, "trash.svg");
icon_bytes!(PENCIL, "pencil.svg");
icon_bytes!(COPY, "copy.svg");
icon_bytes!(DOWNLOAD, "download.svg");
icon_bytes!(UPLOAD, "upload.svg");
icon_bytes!(TERMINAL, "terminal.svg");
icon_bytes!(STICKY_NOTE, "sticky-note.svg");
icon_bytes!(GIT_BRANCH, "git-branch.svg");
icon_bytes!(HAMMER, "hammer.svg");
icon_bytes!(FORMAT, "wand-sparkles.svg");
icon_bytes!(SETTINGS, "settings.svg");
icon_bytes!(ZAP, "zap.svg");
icon_bytes!(CHEVRON_DOWN, "chevron-down.svg");
icon_bytes!(CHEVRON_RIGHT, "chevron-right.svg");
icon_bytes!(GLOBE, "globe.svg");
icon_bytes!(COFFEE, "coffee.svg");
icon_bytes!(COG, "cog.svg");
icon_bytes!(BRACES, "braces.svg");
icon_bytes!(BUG, "bug.svg");
icon_bytes!(REFRESH, "refresh-cw.svg");
icon_bytes!(CHECK, "check.svg");
icon_bytes!(DOT, "dot.svg");
icon_bytes!(PACKAGE_OPEN, "package-open.svg");
icon_bytes!(BOOK_OPEN, "book-open.svg");
icon_bytes!(KEYBOARD, "keyboard.svg");
icon_bytes!(INFO, "info.svg");
icon_bytes!(HISTORY, "rotate-ccw.svg");
icon_bytes!(BRACKETS, "brackets.svg");
icon_bytes!(CODE_XML, "code-xml.svg");
icon_bytes!(APP_WINDOW, "app-window.svg");
icon_bytes!(LAYOUT_GRID, "layout-grid.svg");
icon_bytes!(CIRCLE_DOT, "circle-dot.svg");
icon_bytes!(SPARKLES, "sparkles.svg");
icon_bytes!(CPU, "cpu.svg");
icon_bytes!(SMARTPHONE, "smartphone.svg");
icon_bytes!(MONITOR, "monitor.svg");

pub fn bytes_for(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "folder" => FOLDER,
        "folder-open" => FOLDER_OPEN,
        "folder-plus" => FOLDER_PLUS,
        "file" => FILE,
        "file-code" => FILE_CODE,
        "file-text" => FILE_TEXT,
        "file-plus" => FILE_PLUS,
        "image" => IMAGE,
        "archive" => ARCHIVE,
        "play" => PLAY,
        "square" => STOP,
        "stop" => STOP,
        "save" => SAVE,
        "search" => SEARCH,
        "replace" => REPLACE,
        "plus" => PLUS,
        "x" => X,
        "trash" => TRASH,
        "pencil" => PENCIL,
        "copy" => COPY,
        "download" => DOWNLOAD,
        "upload" => UPLOAD,
        "terminal" => TERMINAL,
        "sticky-note" => STICKY_NOTE,
        "git-branch" => GIT_BRANCH,
        "hammer" => HAMMER,
        "wand-sparkles" => FORMAT,
        "format" => FORMAT,
        "settings" => SETTINGS,
        "zap" => ZAP,
        "chevron-down" => CHEVRON_DOWN,
        "chevron-right" => CHEVRON_RIGHT,
        "globe" => GLOBE,
        "coffee" => COFFEE,
        "cog" => COG,
        "braces" => BRACES,
        "bug" => BUG,
        "refresh-cw" => REFRESH,
        "check" => CHECK,
        "dot" => DOT,
        "package-open" => PACKAGE_OPEN,
        "book-open" => BOOK_OPEN,
        "keyboard" => KEYBOARD,
        "info" => INFO,
        "rotate-ccw" => HISTORY,
        "brackets" => BRACKETS,
        "code-xml" => CODE_XML,
        "app-window" => APP_WINDOW,
        "layout-grid" => LAYOUT_GRID,
        "circle-dot" => CIRCLE_DOT,
        "sparkles" => SPARKLES,
        "cpu" => CPU,
        "smartphone" => SMARTPHONE,
        "monitor" => MONITOR,
        _ => return None,
    })
}

fn uri_for(name: &str) -> &'static str {
    match name {
        "folder" => "bytes://lucide/folder.svg",
        "folder-open" => "bytes://lucide/folder-open.svg",
        "folder-plus" => "bytes://lucide/folder-plus.svg",
        "file" => "bytes://lucide/file.svg",
        "file-code" => "bytes://lucide/file-code.svg",
        "file-text" => "bytes://lucide/file-text.svg",
        "file-plus" => "bytes://lucide/file-plus.svg",
        "image" => "bytes://lucide/image.svg",
        "archive" => "bytes://lucide/archive.svg",
        "play" => "bytes://lucide/play.svg",
        "square" | "stop" => "bytes://lucide/square.svg",
        "save" => "bytes://lucide/save.svg",
        "search" => "bytes://lucide/search.svg",
        "replace" => "bytes://lucide/replace.svg",
        "plus" => "bytes://lucide/plus.svg",
        "x" => "bytes://lucide/x.svg",
        "trash" => "bytes://lucide/trash.svg",
        "pencil" => "bytes://lucide/pencil.svg",
        "copy" => "bytes://lucide/copy.svg",
        "download" => "bytes://lucide/download.svg",
        "upload" => "bytes://lucide/upload.svg",
        "terminal" => "bytes://lucide/terminal.svg",
        "sticky-note" => "bytes://lucide/sticky-note.svg",
        "git-branch" => "bytes://lucide/git-branch.svg",
        "hammer" => "bytes://lucide/hammer.svg",
        "wand-sparkles" | "format" => "bytes://lucide/wand-sparkles.svg",
        "settings" => "bytes://lucide/settings.svg",
        "zap" => "bytes://lucide/zap.svg",
        "chevron-down" => "bytes://lucide/chevron-down.svg",
        "chevron-right" => "bytes://lucide/chevron-right.svg",
        "globe" => "bytes://lucide/globe.svg",
        "coffee" => "bytes://lucide/coffee.svg",
        "cog" => "bytes://lucide/cog.svg",
        "braces" => "bytes://lucide/braces.svg",
        "bug" => "bytes://lucide/bug.svg",
        "refresh-cw" => "bytes://lucide/refresh-cw.svg",
        "check" => "bytes://lucide/check.svg",
        "dot" => "bytes://lucide/dot.svg",
        "package-open" => "bytes://lucide/package-open.svg",
        "book-open" => "bytes://lucide/book-open.svg",
        "keyboard" => "bytes://lucide/keyboard.svg",
        "info" => "bytes://lucide/info.svg",
        "rotate-ccw" => "bytes://lucide/rotate-ccw.svg",
        "brackets" => "bytes://lucide/brackets.svg",
        "code-xml" => "bytes://lucide/code-xml.svg",
        "app-window" => "bytes://lucide/app-window.svg",
        "layout-grid" => "bytes://lucide/layout-grid.svg",
        "circle-dot" => "bytes://lucide/circle-dot.svg",
        "sparkles" => "bytes://lucide/sparkles.svg",
        "cpu" => "bytes://lucide/cpu.svg",
        "smartphone" => "bytes://lucide/smartphone.svg",
        "monitor" => "bytes://lucide/monitor.svg",
        _ => "bytes://lucide/file.svg",
    }
}

/// Build an egui Image for a Lucide icon, tinted to `tint`.
pub fn image(name: &str, tint: Color32, size: f32) -> Option<Image<'static>> {
    let bytes = bytes_for(name)?;
    // Stable static URI so egui's loader caches the decoded texture.
    Some(
        Image::from_bytes(uri_for(name), bytes.to_vec())
            .fit_to_exact_size(egui::Vec2::splat(size))
            .tint(tint),
    )
}

/// Show an icon (non-interactive). Falls back to a dot glyph slot.
pub fn show(ui: &mut Ui, name: &str, size: f32, tint: Color32) {
    if let Some(img) = image(name, tint, size) {
        ui.add(img);
    } else {
        ui.label("•");
    }
}

/// Icon-only clickable button with tooltip. Returns true if clicked.
pub fn button(ui: &mut Ui, name: &str, tooltip: &str, tint: Color32) -> bool {
    let Some(img) = image(name, tint, 18.0) else {
        return ui.button("•").on_hover_text(tooltip).clicked();
    };
    ui.add(img.sense(Sense::click()))
        .on_hover_text(tooltip)
        .clicked()
}

/// Horizontal labeled action: [icon] Label-button. Returns true if clicked.
pub fn labeled_button(ui: &mut Ui, icon: &str, label: &str, tint: Color32) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        show(ui, icon, 16.0, tint);
        if ui.button(label).clicked() {
            clicked = true;
        }
    });
    clicked
}

/// Icon mapped from a file path's extension / name.
pub fn for_path(path: &std::path::Path) -> &'static str {
    if path.is_dir() {
        return "folder";
    }
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "java" | "kt" | "kts" => "coffee",
        "rs" | "toml" => "cog",
        "html" | "htm" | "xml" => "code-xml",
        "css" | "scss" => "braces",
        "js" | "ts" | "jsx" | "tsx" | "json" => "brackets",
        "py" => "file-code",
        "md" | "txt" => "file-text",
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "ico" | "svg" => "image",
        "zip" | "jar" | "apk" => "archive",
        "gitignore" => "git-branch",
        _ => {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if name == ".gitignore" { "git-branch" } else { "file" }
        }
    }
}
