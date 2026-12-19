//! ILYAN IDE application UI (eframe/egui, pure Rust).

use crate::highlight;
use crate::icons;
use crate::project::{self, ProjectInfo, ProjectKind, SearchHit};
use crate::runner::{self, RunResult, RunningJob};
use eframe::egui::{
    self, Align, Color32, Context, FontId, Key, Layout, RichText, ScrollArea,
    TopBottomPanel, Vec2,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const VERSION: &str = "0.1.0";

// Futuristic accent presets: (name, rgb)
pub const ACCENTS: &[(&str, (u8, u8, u8))] = &[
    ("Cyan", (0x22, 0xD3, 0xEE)),
    ("Violet", (0xA7, 0x8B, 0xFA)),
    ("Lime", (0xA3, 0xE6, 0x35)),
    ("Amber", (0xFB, 0xBF, 0x24)),
    ("Rose", (0xFB, 0x71, 0x85)),
];

pub const NOTE_COLORS: &[(u8, u8, u8)] = &[
    (0xF8, 0xE3, 0x8C),
    (0xA7, 0xF3, 0xD0),
    (0xBF, 0xDB, 0xFE),
    (0xFD, 0xD6, 0xE8),
    (0xE7, 0xE5, 0xE4),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub accent_idx: usize,
    pub font_size: f32,
    pub line_numbers: bool,
    pub word_wrap: bool,
    pub output_open: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            accent_idx: 0,
            font_size: 14.0,
            line_numbers: true,
            word_wrap: true,
            output_open: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StickyNote {
    pub text: String,
    pub color_idx: usize,
    pub created_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ConfigFile {
    settings: Option<Settings>,
    notes: Vec<StickyNote>,
}

pub struct IlyanApp {
    data_root: PathBuf,
    projects_dir: PathBuf,
    android_app: Option<runner::AndroidAppHandle>,
    settings: Settings,
    notes: Vec<StickyNote>,
    config_dirty: bool,

    recent: Vec<ProjectInfo>,
    current: Option<ProjectInfo>,
    tree: Vec<PathBuf>,
    collapsed: HashSet<PathBuf>,

    buffers: HashMap<PathBuf, String>,
    saved: HashMap<PathBuf, String>,
    open_tabs: Vec<PathBuf>,
    active: Option<PathBuf>,

    output: Vec<String>,
    job: Option<RunningJob>,

    // UI state
    show_notes: bool,
    show_settings: bool,
    show_shortcuts: bool,
    show_find: bool,
    show_import: bool,
    find_text: String,
    replace_text: String,
    find_status: String,
    search_query: String,
    search_hits: Vec<SearchHit>,
    search_status: String,
    new_item_parent: Option<PathBuf>,
    new_item_dir: bool,
    new_item_name: String,
    rename_target: Option<PathBuf>,
    rename_name: String,
    delete_file_target: Option<PathBuf>,
    delete_project_target: Option<PathBuf>,
    new_project_name: String,
    git_message: String,
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl IlyanApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        data_dir: Option<PathBuf>,
        android_app: Option<runner::AndroidAppHandle>,
    ) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);

        let data_root = match data_dir {
            Some(d) => d.join("ilyan-ide-data"),
            None => {
                let home = std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(std::env::temp_dir);
                home.join(".ilyan-ide")
            }
        };
        let projects_dir = data_root.join("projects");
        let _ = fs::create_dir_all(&projects_dir);
        let _ = fs::create_dir_all(data_root.join("imports"));
        let _ = fs::create_dir_all(data_root.join("exports"));

        let (settings, notes) = load_config(&data_root);
        let recent = project::list_projects(&projects_dir);

        let mut app = Self {
            data_root,
            projects_dir,
            android_app,
            settings,
            notes,
            config_dirty: false,
            recent,
            current: None,
            tree: Vec::new(),
            collapsed: HashSet::new(),
            buffers: HashMap::new(),
            saved: HashMap::new(),
            open_tabs: Vec::new(),
            active: None,
            output: Vec::new(),
            job: None,
            show_notes: false,
            show_settings: false,
            show_shortcuts: false,
            show_find: false,
            show_import: false,
            find_text: String::new(),
            replace_text: String::new(),
            find_status: String::new(),
            search_query: String::new(),
            search_hits: Vec::new(),
            search_status: String::new(),
            new_item_parent: None,
            new_item_dir: false,
            new_item_name: String::new(),
            rename_target: None,
            rename_name: String::new(),
            delete_file_target: None,
            delete_project_target: None,
            new_project_name: String::new(),
            git_message: String::new(),
        };
        app.log("ILYAN IDE ready. Create a project or open a recent one to start.".to_string());
        app
    }

    fn accent(&self) -> Color32 {
        let idx = self.settings.accent_idx.min(ACCENTS.len() - 1);
        let (r, g, b) = ACCENTS[idx].1;
        Color32::from_rgb(r, g, b)
    }

    fn apply_theme(&self, ctx: &Context) {
        let mut style = egui::Style::default();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = Color32::from_rgb(0x0B, 0x10, 0x1A);
        style.visuals.window_fill = Color32::from_rgb(0x0E, 0x15, 0x22);
        style.visuals.selection.bg_fill = self.accent().gamma_multiply(0.35);
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.text_styles.insert(
            egui::TextStyle::Body,
            FontId::proportional(15.0),
        );
        ctx.set_style(style);
    }

    fn save_config(&mut self) {
        let cfg = ConfigFile {
            settings: Some(self.settings.clone()),
            notes: self.notes.clone(),
        };
        if let Some(parent) = self.data_root.join("config.json").parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(s) = serde_json::to_string_pretty(&cfg) {
            let _ = fs::write(self.data_root.join("config.json"), s);
        }
        self.config_dirty = false;
    }

    fn log(&mut self, line: impl Into<String>) {
        self.output.push(line.into());
        if self.output.len() > 600 {
            let excess = self.output.len() - 600;
            self.output.drain(..excess);
        }
    }

    fn log_lines(&mut self, lines: &[String]) {
        for l in lines {
            self.log(l.clone());
        }
    }

    fn refresh_recent(&mut self) {
        self.recent = project::list_projects(&self.projects_dir);
    }

    fn refresh_tree(&mut self) {
        if let Some(cur) = &self.current {
            self.tree = project::list_tree(&cur.root);
        } else {
            self.tree.clear();
        }
    }

    fn open_project(&mut self, info: ProjectInfo) {
        self.current = Some(info.clone());
        self.open_tabs.clear();
        self.active = None;
        self.collapsed.clear();
        self.refresh_tree();
        self.log(format!(
            "Opened project {} ({}) at {}",
            info.manifest.name,
            info.manifest.kind.label(),
            info.root.display()
        ));
        // Auto-open the entry file when present.
        for rel in ["Main.java", "index.html", "src/main.rs", "main.py", "README.md"] {
            let p = info.root.join(rel);
            if p.is_file() {
                self.open_file(p);
                break;
            }
        }
    }

    fn close_project(&mut self) {
        self.current = None;
        self.open_tabs.clear();
        self.active = None;
        self.tree.clear();
        self.search_hits.clear();
        self.search_status.clear();
        self.refresh_recent();
    }

    fn open_file(&mut self, path: PathBuf) {
        if !path.is_file() {
            return;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        const BINARY: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "ico", "so", "apk", "class", "jar", "zip", "mp3", "mp4", "pdf", "woff", "woff2"];
        if BINARY.contains(&ext.as_str()) {
            self.log(format!("'{name}' is a binary file and cannot be opened as text."));
            return;
        }
        if !self.buffers.contains_key(&path) {
            match fs::read(&path) {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes).into_owned();
                    self.saved.insert(path.clone(), text.clone());
                    self.buffers.insert(path.clone(), text);
                }
                Err(e) => {
                    self.log(format!("Could not open {name}: {e}"));
                    return;
                }
            }
        }
        if !self.open_tabs.contains(&path) {
            self.open_tabs.push(path.clone());
        }
        self.active = Some(path);
    }

    fn close_tab(&mut self, path: &Path) {
        self.open_tabs.retain(|p| p != path);
        if self.active.as_deref() == Some(path) {
            self.active = self.open_tabs.last().cloned();
        }
    }

    fn is_dirty(&self, path: &Path) -> bool {
        match (self.buffers.get(path), self.saved.get(path)) {
            (Some(b), Some(s)) => b != s,
            (Some(_), None) => true,
            _ => false,
        }
    }

    fn save_file(&mut self, path: &Path) -> bool {
        let Some(buf) = self.buffers.get(path).cloned() else {
            return false;
        };
        match fs::write(path, &buf) {
            Ok(()) => {
                self.saved.insert(path.to_path_buf(), buf);
                true
            }
            Err(e) => {
                self.log(format!("Save failed for {}: {e}", path.display()));
                false
            }
        }
    }

    fn save_all(&mut self) {
        let paths: Vec<PathBuf> = self.buffers.keys().cloned().collect();
        let mut n = 0;
        for p in paths {
            if self.is_dirty(&p) && self.save_file(&p) {
                n += 1;
            }
        }
        if n > 0 {
            self.log(format!("Saved {n} file(s)."));
        }
    }

    fn create_project_from_template(&mut self, kind: ProjectKind) {
        let name = if self.new_project_name.trim().is_empty() {
            match kind {
                ProjectKind::Java => "MyJavaApp",
                ProjectKind::Rust => "my-rust-app",
                ProjectKind::Web => "MyWebApp",
                ProjectKind::Python => "my_python_app",
                ProjectKind::Blank => "MyProject",
            }
            .to_string()
        } else {
            self.new_project_name.clone()
        };
        match project::create_project(&self.projects_dir, &name, kind) {
            Ok(root) => {
                let info = ProjectInfo {
                    root,
                    manifest: project::ProjectManifest {
                        name: project::sanitize_name(&name),
                        kind,
                        created_unix: now_unix(),
                    },
                };
                self.log(format!("Created {} project '{}'.", kind.label(), info.manifest.name));
                self.refresh_recent();
                self.open_project(info);
            }
            Err(e) => self.log(format!("Could not create project: {e}")),
        }
    }

    fn do_run(&mut self, build_only: bool) {
        let Some(cur) = self.current.clone() else { return };
        self.save_all();
        if self.job.as_ref().map(|j| j.is_running()).unwrap_or(false) {
            self.log("A process is already running. Stop it first.".to_string());
            return;
        }
        self.settings.output_open = true;
        let active = self.active.clone();
        let result = if build_only {
            runner::build_current(kind_of(&cur), &cur.root, active.as_deref(), self.android_app.as_ref())
        } else {
            runner::run_current(kind_of(&cur), &cur.root, active.as_deref(), self.android_app.as_ref())
        };
        match result {
            RunResult::Lines(lines) => {
                self.log_lines(&lines);
            }
            RunResult::Job(job) => {
                self.log(format!("Started: {}", job.label));
                self.job = Some(job);
            }
        }
    }

    fn remap_paths(&mut self, old: &Path, new: &Path, is_dir: bool) {
        let map_path = |p: &Path| -> PathBuf {
            if is_dir {
                if let Ok(rest) = p.strip_prefix(old) {
                    new.join(rest)
                } else {
                    p.to_path_buf()
                }
            } else if p == old {
                new.to_path_buf()
            } else {
                p.to_path_buf()
            }
        };
        let buffers: HashMap<PathBuf, String> = self
            .buffers
            .drain()
            .map(|(k, v)| (map_path(&k), v))
            .collect();
        self.buffers = buffers;
        let saved: HashMap<PathBuf, String> = self.saved.drain().map(|(k, v)| (map_path(&k), v)).collect();
        self.saved = saved;
        for t in self.open_tabs.iter_mut() {
            *t = map_path(t);
        }
        if let Some(a) = self.active.clone() {
            self.active = Some(map_path(&a));
        }
    }

    fn export_zip(&mut self) {
        let Some(cur) = self.current.clone() else { return };
        self.save_all();
        let exports = self.data_root.join("exports");
        let _ = fs::create_dir_all(&exports);
        let name = project::sanitize_name(&cur.manifest.name);
        let out = exports.join(format!("{name}.zip"));
        match project::export_zip(&cur.root, &out) {
            Ok(n) => {
                self.log(format!("Exported ZIP ({n} files): {}", out.display()));
                #[cfg(target_os = "android")]
                if let Some(app) = &self.android_app {
                    if let Some(ext) = app.external_data_path().or_else(|| app.internal_data_path()) {
                        let ext_dir = ext.join("exports");
                        let _ = fs::create_dir_all(&ext_dir);
                        let ext_out = ext_dir.join(format!("{name}.zip"));
                        let _ = fs::copy(&out, &ext_out);
                        self.log(format!("Copied to app external files: {}", ext_out.display()));
                    }
                }
            }
            Err(e) => self.log(format!("ZIP export failed: {e}")),
        }
    }

    fn import_candidates(&self) -> Vec<PathBuf> {
        let mut dirs = vec![self.data_root.join("imports")];
        #[cfg(target_os = "android")]
        if let Some(app) = &self.android_app {
            if let Some(ext) = app.external_data_path() {
                dirs.push(ext.join("imports"));
            }
        }
        let mut out = Vec::new();
        for d in dirs {
            if let Ok(entries) = fs::read_dir(&d) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default() == "zip" {
                        out.push(p);
                    }
                }
            }
        }
        out.sort();
        out
    }

    fn poll_job(&mut self, ctx: &Context) {
        let Some(job) = &self.job else { return };
        if job.is_running() {
            let lines = job.drain();
            self.log_lines(&lines);
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        } else {
            let (lines, code) = {
                let job = self.job.as_ref().unwrap();
                (job.drain(), job.exit_code())
            };
            self.log_lines(&lines);
            if let Some(code) = code {
                self.log(format!("Finished (exit code {code})."));
            }
            self.job = None;
        }
    }
}

fn kind_of(info: &ProjectInfo) -> ProjectKind {
    info.manifest.kind
}

fn load_config(data_root: &Path) -> (Settings, Vec<StickyNote>) {
    let path = data_root.join("config.json");
    if let Ok(s) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<ConfigFile>(&s) {
            return (cfg.settings.unwrap_or_default(), cfg.notes);
        }
    }
    (Settings::default(), Vec::new())
}

impl eframe::App for IlyanApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);
        self.poll_job(ctx);
        self.handle_shortcuts(ctx);

        // Android status-bar safe area spacer at the very top.
        TopBottomPanel::top("ilyan_top_space").show(ctx, |ui| {
            ui.set_height(26.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let tint = self.accent();
                icons::show(ui, "zap", 16.0, tint);
                ui.label(RichText::new("ILYAN IDE").size(13.0).strong().color(tint));
            });
        });

        if self.current.is_none() {
            self.show_home(ctx);
        } else {
            self.show_project(ctx);
        }

        if self.show_notes {
            self.show_notes_panel(ctx);
        }
        self.show_settings_window(ctx);
        self.show_shortcuts_window(ctx);
        self.show_import_window(ctx);
        self.show_delete_confirmations(ctx);

        if self.config_dirty {
            self.save_config();
        }
    }
}

impl IlyanApp {
    fn handle_shortcuts(&mut self, ctx: &Context) {
        let mut save = false;
        let mut toggle_find = false;
        let mut close_all = false;
        ctx.input(|i| {
            if i.modifiers.command && i.key_pressed(Key::S) {
                save = true;
            }
            if i.modifiers.command && i.key_pressed(Key::F) {
                toggle_find = true;
            }
            if i.key_pressed(Key::Escape) {
                close_all = true;
            }
        });
        if save && self.current.is_some() {
            if let Some(active) = self.active.clone() {
                if self.save_file(&active) {
                    self.log("Saved.".to_string());
                }
            } else {
                self.save_all();
            }
        }
        if toggle_find && self.current.is_some() {
            self.show_find = !self.show_find;
        }
        if close_all {
            self.show_find = false;
            self.show_settings = false;
            self.show_shortcuts = false;
            self.show_import = false;
            self.new_item_parent = None;
            self.rename_target = None;
        }
    }

    // ------------------------------------------------------------------ home
    fn show_home(&mut self, ctx: &Context) {
        let accent = self.accent();
        egui::CentralPanel::default().show(ctx, |ui| {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.add_space(18.0);
                ui.vertical_centered(|ui| {
                    icons::show(ui, "zap", 44.0, accent);
                    ui.add_space(6.0);
                    ui.label(RichText::new("ILYAN IDE").size(34.0).strong().color(accent));
                    ui.label(
                        RichText::new("A fast, pure-Rust IDE for Android and desktop")
                            .size(15.0)
                            .color(Color32::from_rgb(0xB8, 0xC4, 0xD6)),
                    );
                    ui.label(
                        RichText::new("Create projects  •  Edit code  •  Search, format and run — Java, Rust and Web")
                            .size(13.0)
                            .color(Color32::from_rgb(0x7C, 0x8B, 0xA3)),
                    );
                });
                ui.add_space(14.0);

                // Stats strip
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(ui.available_width() * 0.18);
                    let stats: [(&str, String); 3] = [
                        ("Projects", self.recent.len().to_string()),
                        ("Sticky notes", self.notes.len().to_string()),
                        ("Version", VERSION.to_string()),
                    ];
                    for (label, value) in stats {
                        ui.group(|ui| {
                            ui.set_min_width(150.0);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new(value).size(20.0).strong().color(accent));
                                ui.label(RichText::new(label).size(11.0).color(Color32::from_rgb(0x7C, 0x8B, 0xA3)));
                            });
                        });
                        ui.add_space(8.0);
                    }
                });

                ui.add_space(18.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("Start a new project").size(20.0).strong());
                    ui.add_space(4.0);
                    ui.label("Project name (optional — a default name is used if left empty):");
                    ui.add(egui::TextEdit::singleline(&mut self.new_project_name).desired_width(300.0).hint_text("e.g. MyAwesomeApp"));
                });
                ui.add_space(10.0);

                let kinds = [
                    ProjectKind::Java,
                    ProjectKind::Rust,
                    ProjectKind::Web,
                    ProjectKind::Python,
                    ProjectKind::Blank,
                ];
                ui.horizontal_wrapped(|ui| {
                    ui.add_space((ui.available_width() * 0.08).max(0.0));
                    for kind in kinds {
                        ui.group(|ui| {
                            ui.set_width(232.0);
                            ui.set_min_height(150.0);
                            icons::show(ui, kind.icon_name(), 26.0, accent);
                            ui.add_space(4.0);
                            ui.label(RichText::new(kind.label()).size(17.0).strong());
                            ui.add_space(2.0);
                            ui.label(RichText::new(kind.blurb()).size(12.5).color(Color32::from_rgb(0xA8, 0xB6, 0xCC)));
                            ui.add_space(4.0);
                            ui.label(RichText::new(kind.run_hint()).size(11.5).color(Color32::from_rgb(0x7C, 0x8B, 0xA3)));
                            ui.add_space(8.0);
                            if ui.add(egui::Button::new("Create project").fill(accent.gamma_multiply(0.85))).clicked() {
                                self.create_project_from_template(kind);
                            }
                        });
                        ui.add_space(10.0);
                    }
                });

                ui.add_space(20.0);
                ui.separator();
                ui.label(RichText::new("Recent projects").size(20.0).strong());
                ui.add_space(6.0);
                if self.recent.is_empty() {
                    ui.label("No projects yet. Create one above — it will appear here.");
                }
                let recent = self.recent.clone();
                for info in &recent {
                    let mut open = false;
                    let mut del = None;
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            icons::show(ui, info.manifest.kind.icon_name(), 20.0, accent);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&info.manifest.name).strong());
                                ui.label(
                                    RichText::new(format!("{}  •  {}", info.manifest.kind.label(), info.root.display()))
                                        .size(11.5)
                                        .color(Color32::from_rgb(0x7C, 0x8B, 0xA3)),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icons::button(ui, "trash", "Delete project", Color32::from_rgb(0xF8, 0x71, 0x71)) {
                                    del = Some(info.root.clone());
                                }
                                if ui.button("Open").clicked() {
                                    open = true;
                                }
                            });
                        });
                    });
                    if open {
                        self.open_project(info.clone());
                        return;
                    }
                    if let Some(p) = del {
                        self.delete_project_target = Some(p);
                    }
                }

                ui.add_space(16.0);
                ui.separator();
                ui.label(RichText::new("Built-in tools").size(16.0).strong());
                ui.label(
                    "File explorer  •  Tabs and dirty tracking  •  Syntax highlighting  •  Find & replace  •  Search in project\n\
                     Format code  •  Run and Build  •  Output terminal  •  Export / Import ZIP  •  Git init & commit (desktop)\n\
                     Sticky notes  •  Settings and themes  •  Keyboard shortcuts",
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Sticky notes").clicked() {
                        self.show_notes = !self.show_notes;
                    }
                    if ui.button("Settings").clicked() {
                        self.show_settings = true;
                    }
                    if ui.button("Shortcuts").clicked() {
                        self.show_shortcuts = true;
                    }
                    if ui.button("Import ZIP project").clicked() {
                        self.show_import = true;
                    }
                });
                ui.add_space(24.0);
            });
        });
    }

    // --------------------------------------------------------------- project
    fn show_project(&mut self, ctx: &Context) {
        let accent = self.accent();
        let cur = self.current.clone().unwrap();

        // --- top toolbar -------------------------------------------------
        TopBottomPanel::top("ilyan_toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if icons::labeled_button(ui, "layout-grid", "Home", accent) {
                    self.close_project();
                    return;
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(&cur.manifest.name).size(18.0).strong());
                icons::show(ui, cur.manifest.kind.icon_name(), 18.0, accent);
                ui.label(RichText::new(cur.manifest.kind.label()).size(12.0).color(Color32::from_rgb(0x7C, 0x8B, 0xA3)));
                ui.separator();
                if icons::labeled_button(ui, "save", "Save", accent) {
                    if let Some(active) = self.active.clone() {
                        if self.save_file(&active) {
                            self.log("Saved.".to_string());
                        }
                    }
                }
                if icons::labeled_button(ui, "save", "Save all", accent) {
                    self.save_all();
                }
                if ui.button("Format").clicked() {
                    self.format_active();
                }
                if icons::labeled_button(ui, "hammer", "Build", accent) {
                    self.do_run(true);
                }
                let running = self.job.as_ref().map(|j| j.is_running()).unwrap_or(false);
                if ui.add_enabled(!running, egui::Button::new(RichText::new("Run").strong()).fill(accent.gamma_multiply(0.85))).clicked() {
                    self.do_run(false);
                }
                if ui.add_enabled(running, egui::Button::new("Stop")).clicked() {
                    if let Some(job) = &self.job {
                        job.stop();
                        self.log("Stop requested.".to_string());
                    }
                }
                ui.separator();
                if icons::button(ui, "search", "Find & replace (Ctrl+F)", accent) {
                    self.show_find = !self.show_find;
                }
                if icons::button(ui, "sticky-note", "Sticky notes", accent) {
                    self.show_notes = !self.show_notes;
                }
                if icons::button(ui, "settings", "Settings", accent) {
                    self.show_settings = true;
                }
                if icons::button(ui, "keyboard", "Keyboard shortcuts", accent) {
                    self.show_shortcuts = true;
                }
            });
        });

        // --- find / replace bar ------------------------------------------
        if self.show_find {
            TopBottomPanel::top("ilyan_findbar").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    icons::show(ui, "search", 16.0, accent);
                    ui.add(egui::TextEdit::singleline(&mut self.find_text).desired_width(180.0).hint_text("Find"));
                    ui.add(egui::TextEdit::singleline(&mut self.replace_text).desired_width(180.0).hint_text("Replace with"));
                    if ui.button("Find").clicked() {
                        self.find_status = self.count_find();
                    }
                    if ui.button("Replace all").clicked() {
                        self.find_status = self.replace_all();
                    }
                    ui.label(RichText::new(&self.find_status).size(12.0).color(Color32::from_rgb(0xA8, 0xB6, 0xCC)));
                    if icons::button(ui, "x", "Close find bar", accent) {
                        self.show_find = false;
                    }
                });
            });
        }

        // --- status bar (bottom edge first) -------------------------------
        TopBottomPanel::bottom("ilyan_statusbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                icons::show(ui, cur.manifest.kind.icon_name(), 14.0, accent);
                ui.label(cur.manifest.kind.label());
                if let Some(active) = &self.active {
                    let dirty = self.is_dirty(active);
                    ui.label(format!(
                        "{}  •  {} lines{}",
                        active.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                        self.buffers.get(active).map(|b| b.lines().count()).unwrap_or(0),
                        if dirty { "  •  unsaved changes" } else { "" }
                    ));
                    icons::show(
                        ui,
                        if dirty { "dot" } else { "check" },
                        14.0,
                        if dirty { Color32::from_rgb(0xFB, 0xBF, 0x24) } else { Color32::from_rgb(0x4A, 0xDE, 0x80) },
                    );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(format!("ILYAN IDE {VERSION}"));
                    ui.label(if runner::is_android() { "Android" } else { "Desktop" });
                    if self.job.as_ref().map(|j| j.is_running()).unwrap_or(false) {
                        ui.spinner();
                        ui.label("running…");
                    }
                });
            });
        });

        // --- output panel --------------------------------------------------
        if self.settings.output_open {
            TopBottomPanel::bottom("ilyan_output")
                .resizable(true)
                .default_height(170.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        icons::show(ui, "terminal", 16.0, accent);
                        ui.label(RichText::new("Output").strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Clear").clicked() {
                                self.output.clear();
                            }
                            if ui.button("Hide").clicked() {
                                self.settings.output_open = false;
                                self.config_dirty = true;
                            }
                        });
                    });
                    ui.separator();
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        for line in &self.output {
                            ui.label(RichText::new(line.clone()).monospace().size(12.5));
                        }
                        ui.scroll_to_cursor(Some(Align::BOTTOM));
                    });
                });
        }

        // --- sidebar -------------------------------------------------------
        egui::SidePanel::left("ilyan_sidebar")
            .default_width(262.0)
            .show(ctx, |ui| {
                self.show_sidebar(ui, &cur);
            });

        // --- editor --------------------------------------------------------
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show_editor(ui, &cur);
        });
    }

    fn show_sidebar(&mut self, ui: &mut egui::Ui, cur: &ProjectInfo) {
        let accent = self.accent();

        // Tab: Explorer
        ui.horizontal(|ui| {
            ui.label(RichText::new("EXPLORER").size(12.0).strong().color(accent));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icons::button(ui, "refresh-cw", "Refresh file list", accent) {
                    self.refresh_tree();
                    self.log("File list refreshed.".to_string());
                }
                if icons::button(ui, "folder-plus", "New folder", accent) {
                    self.new_item_parent = Some(cur.root.clone());
                    self.new_item_dir = true;
                    self.new_item_name.clear();
                }
                if icons::button(ui, "file-plus", "New file", accent) {
                    self.new_item_parent = Some(cur.root.clone());
                    self.new_item_dir = false;
                    self.new_item_name.clear();
                }
            });
        });

        // New item input row
        if self.new_item_parent.is_some() {
            ui.horizontal(|ui| {
                icons::show(ui, if self.new_item_dir { "folder-plus" } else { "file-plus" }, 15.0, accent);
                let resp = ui.add(egui::TextEdit::singleline(&mut self.new_item_name).desired_width(130.0).hint_text(if self.new_item_dir { "folder name" } else { "file name e.g. Test.java" }));
                if resp.lost_focus() {
                    self.create_new_item();
                } else if ui.button("Create").clicked() {
                    self.create_new_item();
                }
                if ui.button("Cancel").clicked() {
                    self.new_item_parent = None;
                }
            });
        }
        // Rename input row
        if self.rename_target.is_some() {
            ui.horizontal(|ui| {
                icons::show(ui, "pencil", 15.0, accent);
                let resp = ui.add(egui::TextEdit::singleline(&mut self.rename_name).desired_width(130.0));
                if resp.lost_focus() {
                    self.confirm_rename();
                } else if ui.button("Rename").clicked() {
                    self.confirm_rename();
                }
                if ui.button("Cancel").clicked() {
                    self.rename_target = None;
                }
            });
        }

        ui.separator();
        ScrollArea::vertical().max_height(ui.available_height() * 0.42).auto_shrink([false, false]).show(ui, |ui| {
            self.render_tree(ui, cur);
        });

        ui.separator();
        ui.label(RichText::new("SEARCH IN PROJECT").size(12.0).strong().color(accent));
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.search_query).desired_width(150.0).hint_text("Text to find"));
            if ui.button("Search").clicked() {
                self.do_search();
            }
        });
        if !self.search_status.is_empty() {
            ui.label(RichText::new(&self.search_status).size(11.5).color(Color32::from_rgb(0x7C, 0x8B, 0xA3)));
        }
        ScrollArea::vertical().max_height(150.0).auto_shrink([false, false]).show(ui, |ui| {
            let hits = self.search_hits.clone();
            for hit in &hits {
                let label = format!(
                    "{}:{}  {}",
                    hit.path.strip_prefix(&cur.root).unwrap_or(&hit.path).display(),
                    hit.line_no,
                    hit.line.chars().take(48).collect::<String>()
                );
                if ui.selectable_label(false, label).clicked() {
                    self.open_file(hit.path.clone());
                }
            }
        });

        ui.separator();
        ui.label(RichText::new("PROJECT TOOLS").size(12.0).strong().color(accent));
        if icons::labeled_button(ui, "archive", "Export ZIP", accent) {
            self.export_zip();
        }
        if icons::labeled_button(ui, "upload", "Import ZIP…", accent) {
            self.show_import = true;
        }
        if icons::labeled_button(ui, "git-branch", "Git: init repository", accent) {
            let lines = runner::git_init(&cur.root);
            self.log_lines(&lines);
            self.settings.output_open = true;
        }
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.git_message).desired_width(120.0).hint_text("Commit message"));
            if ui.button("Commit").clicked() {
                let lines = runner::git_commit(&cur.root, &self.git_message.clone());
                self.log_lines(&lines);
                self.settings.output_open = true;
            }
        });
        if icons::labeled_button(ui, "terminal", "Toggle output panel", accent) {
            self.settings.output_open = !self.settings.output_open;
            self.config_dirty = true;
        }
        ui.separator();
        ui.label(RichText::new("Project folder").size(11.5).color(Color32::from_rgb(0x7C, 0x8B, 0xA3)));
        ui.horizontal(|ui| {
            ui.label(RichText::new(cur.root.display().to_string()).size(11.0));
            if icons::button(ui, "copy", "Copy project path", accent) {
                ui.ctx().copy_text(cur.root.display().to_string());
                self.log("Project path copied.".to_string());
            }
        });
        ui.add_space(6.0);
    }

    fn render_tree(&mut self, ui: &mut egui::Ui, cur: &ProjectInfo) {
        let accent = self.accent();
        let tree = self.tree.clone();
        let collapsed = self.collapsed.clone();
        let active_path = self.active.clone();

        for path in &tree {
            let rel = match path.strip_prefix(&cur.root) {
                Ok(r) => r.to_path_buf(),
                Err(_) => continue,
            };
            // Hidden under a collapsed directory?
            let mut hidden = false;
            let mut ancestor = rel.parent().map(|p| p.to_path_buf());
            while let Some(a) = ancestor {
                if collapsed.contains(&cur.root.join(&a)) {
                    hidden = true;
                    break;
                }
                ancestor = a.parent().map(|p| p.to_path_buf());
            }
            if hidden {
                continue;
            }
            let depth = rel.components().count().saturating_sub(1);
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let is_dir = path.is_dir();
            let is_collapsed = collapsed.contains(path);

            ui.horizontal(|ui| {
                ui.add_space(depth as f32 * 14.0);
                if is_dir {
                    let chevron = if is_collapsed { "chevron-right" } else { "chevron-down" };
                    if icons::button(ui, chevron, "Collapse / expand", accent) {
                        if is_collapsed {
                            self.collapsed.remove(path);
                        } else {
                            self.collapsed.insert(path.clone());
                        }
                    }
                } else {
                    ui.add_space(18.0);
                }
                icons::show(ui, if is_dir && !is_collapsed { "folder-open" } else { icons::for_path(path) }, 15.0, accent);
                let selected = !is_dir && active_path.as_deref() == Some(path.as_path());
                let dirty = !is_dir && self.is_dirty(path);
                let label = if dirty { format!("{name} •") } else { name.clone() };
                let resp = ui.selectable_label(selected, label);
                if resp.clicked() {
                    if is_dir {
                        if is_collapsed {
                            self.collapsed.remove(path);
                        } else {
                            self.collapsed.insert(path.clone());
                        }
                    } else {
                        self.open_file(path.clone());
                    }
                }
                if resp.hovered() {
                    ui.push_id(format!("row-{path}", path = path.display()), |ui| {
                        if icons::button(ui, "pencil", "Rename", accent) {
                            self.rename_target = Some(path.clone());
                            self.rename_name = name.clone();
                        }
                        if icons::button(ui, "copy", "Duplicate", accent) {
                            self.duplicate_path(path);
                        }
                        if icons::button(ui, "trash", "Delete", Color32::from_rgb(0xF8, 0x71, 0x71)) {
                            self.delete_file_target = Some(path.clone());
                        }
                        if is_dir {
                            if icons::button(ui, "file-plus", "New file in folder", accent) {
                                self.new_item_parent = Some(path.clone());
                                self.new_item_dir = false;
                                self.new_item_name.clear();
                            }
                            if icons::button(ui, "folder-plus", "New folder in folder", accent) {
                                self.new_item_parent = Some(path.clone());
                                self.new_item_dir = true;
                                self.new_item_name.clear();
                            }
                        }
                    });
                }
            });
        }
    }

    fn show_editor(&mut self, ui: &mut egui::Ui, cur: &ProjectInfo) {
        let accent = self.accent();

        // Tabs
        if !self.open_tabs.is_empty() {
            ui.horizontal_wrapped(|ui| {
                let tabs = self.open_tabs.clone();
                let mut to_close: Option<PathBuf> = None;
                let mut to_open: Option<PathBuf> = None;
                for tab in &tabs {
                    let name = tab.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let selected = self.active.as_deref() == Some(tab.as_path());
                    let dirty = self.is_dirty(tab);
                    ui.horizontal(|ui| {
                        icons::show(ui, icons::for_path(tab), 14.0, accent);
                        let label = if dirty { format!("{name} •") } else { name };
                        if ui.selectable_label(selected, label).clicked() {
                            to_open = Some(tab.clone());
                        }
                        if icons::button(ui, "x", "Close tab", Color32::from_rgb(0x94, 0xA3, 0xB8)) {
                            to_close = Some(tab.clone());
                        }
                    });
                    ui.separator();
                }
                if let Some(p) = to_open {
                    self.active = Some(p);
                }
                if let Some(p) = to_close {
                    self.close_tab(&p);
                }
            });
            ui.separator();
        }

        let Some(active_path) = self.active.clone() else {
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                icons::show(ui, "file-code", 40.0, accent);
                ui.add_space(10.0);
                ui.label(RichText::new("No file open").size(18.0).strong());
                ui.label("Pick a file in the explorer, or use the + buttons to create one.");
                ui.add_space(12.0);
                if ui.button("Open entry file").clicked() {
                    let entry = runner::find_entry(&cur.root, cur.manifest.kind, None);
                    if entry.exists() {
                        self.open_file(entry);
                    } else {
                        self.log("No entry file found in this project yet.".to_string());
                        self.settings.output_open = true;
                    }
                }
            });
            return;
        };

        // Editor header
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(active_path.strip_prefix(&cur.root).unwrap_or(&active_path).display().to_string())
                    .size(12.5)
                    .color(Color32::from_rgb(0x7C, 0x8B, 0xA3)),
            );
            if self.is_dirty(&active_path) {
                ui.label(RichText::new("unsaved").size(12.0).color(Color32::from_rgb(0xFB, 0xBF, 0x24)));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let fs = self.settings.font_size;
                if ui.button("+").clicked() {
                    self.settings.font_size = (fs + 1.0).min(26.0);
                    self.config_dirty = true;
                }
                ui.label(format!("{fs:.0}"));
                if ui.button("−").clicked() {
                    self.settings.font_size = (fs - 1.0).max(10.0);
                    self.config_dirty = true;
                }
                let mut wrap = self.settings.word_wrap;
                if ui.checkbox(&mut wrap, "Word wrap").changed() {
                    self.settings.word_wrap = wrap;
                    self.config_dirty = true;
                }
                if icons::button(ui, "save", "Save file", accent) {
                    if self.save_file(&active_path) {
                        self.log("Saved.".to_string());
                    }
                }
                if icons::button(ui, "wand-sparkles", "Format file", accent) {
                    self.format_active();
                }
            });
        });
        ui.separator();

        let line_count = self
            .buffers
            .get(&active_path)
            .map(|b| b.lines().count().max(1))
            .unwrap_or(1);
        let font_size = self.settings.font_size;
        let lang = highlight::lang_for_path(&active_path);
        let show_gutter = self.settings.line_numbers;
        let digits = format!("{line_count}").len();
        let gutter_w = (digits as f32) * (font_size * 0.62 + 2.0) + 14.0;

        ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                if show_gutter {
                    ui.vertical(|ui| {
                        ui.set_width(gutter_w);
                        let dim = Color32::from_rgb(0x5B, 0x6B, 0x82);
                        for n in 1..=line_count {
                            ui.label(
                                RichText::new(format!("{n:>digits$}"))
                                    .font(FontId::monospace(font_size))
                                    .color(dim),
                            );
                        }
                    });
                }
                let Some(buf) = self.buffers.get_mut(&active_path) else {
                    ui.label("File buffer unavailable.");
                    return;
                };
                let desired = if self.settings.word_wrap {
                    ui.available_width().max(240.0)
                } else {
                    f32::INFINITY
                };
                ui.push_id(active_path.display().to_string(), |ui| {
                    ui.add(
                        egui::TextEdit::multiline(buf)
                            .font(FontId::monospace(font_size))
                            .desired_width(desired)
                            .layouter(&mut |ui: &egui::Ui, string: &dyn egui::TextBuffer, wrap_width: f32| {
                                let mut job = highlight::highlight(string.as_str(), lang, font_size);
                                job.wrap.max_width = wrap_width;
                                ui.fonts_mut(|f| f.layout_job(job))
                            }),
                    );
                });
            });
        });
    }

    // ------------------------------------------------------------- actions
    fn create_new_item(&mut self) {
        let Some(parent) = self.new_item_parent.take() else { return };
        let name_raw = self.new_item_name.trim().to_string();
        if name_raw.is_empty() {
            self.log("Type a name first.".to_string());
            return;
        }
        let name = if self.new_item_dir {
            project::sanitize_name(&name_raw)
        } else {
            // Keep the extension; sanitize only the stem.
            let (stem, ext) = match name_raw.rsplit_once('.') {
                Some((s, e)) if !s.is_empty() && !e.contains('/') => (s.to_string(), Some(e.to_string())),
                _ => (name_raw.clone(), None),
            };
            let stem = project::sanitize_name(&stem);
            match ext {
                Some(e) => format!("{stem}.{e}"),
                None => stem,
            }
        };
        let path = parent.join(&name);
        if path.exists() {
            self.log(format!("'{}' already exists.", path.display()));
            return;
        }
        let result = if self.new_item_dir {
            fs::create_dir_all(&path)
        } else if let Some(p) = path.parent() {
            fs::create_dir_all(p).and_then(|_| fs::write(&path, ""))
        } else {
            fs::write(&path, "")
        };
        match result {
            Ok(()) => {
                self.log(format!("Created {}.", path.display()));
                self.new_item_name.clear();
                self.refresh_tree();
                if !self.new_item_dir {
                    self.open_file(path);
                }
            }
            Err(e) => self.log(format!("Could not create {}: {e}", path.display())),
        }
    }

    fn confirm_rename(&mut self) {
        let Some(old) = self.rename_target.take() else { return };
        let new_name_raw = self.rename_name.trim();
        if new_name_raw.is_empty() {
            return;
        }
        let new_name = project::sanitize_name(new_name_raw);
        let new_stem_ext = if old.is_file() {
            if let Some(ext) = old.extension() {
                if !new_name.contains('.') {
                    format!("{new_name}.{}", ext.to_string_lossy())
                } else {
                    new_name
                }
            } else {
                new_name
            }
        } else {
            new_name
        };
        let new_path = old.parent().map(|p| p.join(&new_stem_ext)).unwrap_or_else(|| PathBuf::from(&new_stem_ext));
        if new_path == old {
            return;
        }
        if new_path.exists() {
            self.log(format!("Cannot rename: '{}' already exists.", new_path.display()));
            return;
        }
        let is_dir = old.is_dir();
        match fs::rename(&old, &new_path) {
            Ok(()) => {
                self.remap_paths(&old, &new_path, is_dir);
                self.log(format!("Renamed to {}.", new_path.display()));
                self.refresh_tree();
            }
            Err(e) => self.log(format!("Rename failed: {e}")),
        }
    }

    fn duplicate_path(&mut self, path: &Path) {
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "file".to_string());
        let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
        let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        for i in 1..100 {
            let cand = parent.join(format!("{stem}_copy{i}{ext}"));
            if cand.exists() {
                continue;
            }
            let result = if path.is_dir() {
                // shallow copy via zip-free recursion
                copy_dir_shallow(path, &cand)
            } else {
                fs::copy(path, &cand).map(|_| ())
            };
            match result {
                Ok(()) => {
                    self.log(format!("Duplicated to {}.", cand.display()));
                    self.refresh_tree();
                }
                Err(e) => self.log(format!("Duplicate failed: {e}")),
            }
            return;
        }
    }

    fn delete_path_confirmed(&mut self, path: PathBuf) {
        let is_dir = path.is_dir();
        let result = if is_dir {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        match result {
            Ok(()) => {
                // Close any tabs under the deleted path.
                let tabs = self.open_tabs.clone();
                for t in tabs {
                    if t == path || (is_dir && t.starts_with(&path)) {
                        self.close_tab(&t);
                        self.buffers.remove(&t);
                        self.saved.remove(&t);
                    }
                }
                self.log(format!("Deleted {}.", path.display()));
                self.refresh_tree();
            }
            Err(e) => self.log(format!("Delete failed: {e}")),
        }
    }

    fn format_active(&mut self) {
        let Some(active) = self.active.clone() else {
            self.log("Open a file first to format it.".to_string());
            self.settings.output_open = true;
            return;
        };
        let Some(buf) = self.buffers.get_mut(&active) else { return };
        let formatted = project::format_code(buf, &active);
        if formatted != *buf {
            *buf = formatted;
            self.log(format!("Formatted {}.", active.display()));
        } else {
            self.log("Already formatted.".to_string());
        }
        self.settings.output_open = true;
    }

    fn count_find(&self) -> String {
        if self.find_text.is_empty() {
            return "Type text in Find first.".to_string();
        }
        let Some(active) = &self.active else {
            return "Open a file first.".to_string();
        };
        let Some(buf) = self.buffers.get(active) else {
            return String::new();
        };
        let mut lines = Vec::new();
        for (i, line) in buf.lines().enumerate() {
            if line.contains(&self.find_text) {
                lines.push((i + 1).to_string());
            }
        }
        if lines.is_empty() {
            "No matches in this file.".to_string()
        } else {
            format!("{} match(es) on line(s): {}", lines.len(), lines.iter().take(8).cloned().collect::<Vec<_>>().join(", "))
        }
    }

    fn replace_all(&mut self) -> String {
        if self.find_text.is_empty() {
            return "Type text in Find first.".to_string();
        }
        let Some(active) = self.active.clone() else {
            return "Open a file first.".to_string();
        };
        let Some(buf) = self.buffers.get_mut(&active) else {
            return String::new();
        };
        let before = buf.matches(&self.find_text).count();
        if before == 0 {
            return "No matches to replace.".to_string();
        }
        *buf = buf.replace(&self.find_text, &self.replace_text);
        format!("Replaced {before} occurrence(s).")
    }

    fn do_search(&mut self) {
        let Some(cur) = self.current.clone() else { return };
        let hits = project::search_in_files(&cur.root, &self.search_query, 200);
        self.search_status = format!("{} hit(s) for '{}'", hits.len(), self.search_query);
        self.search_hits = hits;
        self.settings.output_open = true;
    }

    // --------------------------------------------------------- side panels
    fn show_notes_panel(&mut self, ctx: &Context) {
        let accent = self.accent();
        egui::SidePanel::right("ilyan_notes").default_width(280.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                icons::show(ui, "sticky-note", 18.0, accent);
                ui.label(RichText::new("Sticky notes").size(17.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::button(ui, "x", "Close notes", accent) {
                        self.show_notes = false;
                    }
                    if icons::labeled_button(ui, "plus", "New note", accent) {
                        self.notes.push(StickyNote {
                            text: String::new(),
                            color_idx: (self.notes.len() % NOTE_COLORS.len()),
                            created_unix: now_unix(),
                        });
                        self.config_dirty = true;
                    }
                });
            });
            ui.separator();
            if self.notes.is_empty() {
                ui.label("No notes yet. Press New note to stick a quick idea here — notes are saved on this device.");
            }
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let mut remove_idx: Option<usize> = None;
                for (idx, note) in self.notes.iter_mut().enumerate() {
                    let (r, g, b) = NOTE_COLORS[note.color_idx % NOTE_COLORS.len()];
                    let col = Color32::from_rgb(r, g, b);
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            icons::show(ui, "sticky-note", 14.0, col.gamma_multiply(0.7));
                            ui.label(RichText::new(format!("Note {}", idx + 1)).size(11.5).strong());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icons::button(ui, "trash", "Delete note", Color32::from_rgb(0xF8, 0x71, 0x71)) {
                                    remove_idx = Some(idx);
                                }
                                if icons::button(ui, "refresh-cw", "Next color", col.gamma_multiply(0.8)) {
                                    note.color_idx = (note.color_idx + 1) % NOTE_COLORS.len();
                                    self.config_dirty = true;
                                }
                            });
                        });
                        let resp = ui.add(
                            egui::TextEdit::multiline(&mut note.text)
                                .desired_width(ui.available_width())
                                .desired_rows(3)
                                .hint_text("Write a quick note…"),
                        );
                        if resp.changed() {
                            self.config_dirty = true;
                        }
                    });
                    ui.add_space(4.0);
                }
                if let Some(idx) = remove_idx {
                    if idx < self.notes.len() {
                        self.notes.remove(idx);
                        self.config_dirty = true;
                    }
                }
            });
        });
    }

    fn show_settings_window(&mut self, ctx: &Context) {
        if !self.show_settings {
            return;
        }
        let accent = self.accent();
        egui::Window::new("Settings")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(380.0);
                ui.label(RichText::new("Appearance").strong());
                ui.horizontal(|ui| {
                    ui.label("Accent color:");
                    for (i, (name, (r, g, b))) in ACCENTS.iter().enumerate() {
                        let col = Color32::from_rgb(*r, *g, *b);
                        let selected = self.settings.accent_idx == i;
                        if ui.add(egui::Button::new(RichText::new(*name).color(if selected { Color32::BLACK } else { col })).fill(col)).clicked() {
                            self.settings.accent_idx = i;
                            self.config_dirty = true;
                        }
                    }
                });
                ui.add_space(6.0);
                let mut fs = self.settings.font_size;
                if ui.add(egui::Slider::new(&mut fs, 10.0..=26.0).text("Editor font size")).changed() {
                    self.settings.font_size = fs;
                    self.config_dirty = true;
                }
                let mut ln = self.settings.line_numbers;
                if ui.checkbox(&mut ln, "Show line numbers").changed() {
                    self.settings.line_numbers = ln;
                    self.config_dirty = true;
                }
                let mut ww = self.settings.word_wrap;
                if ui.checkbox(&mut ww, "Word wrap").changed() {
                    self.settings.word_wrap = ww;
                    self.config_dirty = true;
                }
                let mut oo = self.settings.output_open;
                if ui.checkbox(&mut oo, "Show output panel").changed() {
                    self.settings.output_open = oo;
                    self.config_dirty = true;
                }
                ui.separator();
                ui.label(RichText::new("Storage").strong());
                ui.label(format!("Data folder: {}", self.data_root.display()));
                ui.label(format!("Projects folder: {}", self.projects_dir.display()));
                ui.label("Put ZIP files into the imports folder, then use Import ZIP in any project.");
                ui.separator();
                ui.label(RichText::new("About").strong());
                ui.label(format!("ILYAN IDE {VERSION} — pure Rust (eframe/egui)."));
                ui.label("Icons: Lucide icon pack (lucide.dev).");
                ui.label(if runner::is_android() {
                    "Running on Android: Java and Web run on-device; Rust/Python use Export ZIP."
                } else {
                    "Running on desktop: Java, Rust, Python and Web all run locally."
                });
                if let Some(app) = &self.android_app {
                    let _ = app;
                }
                ui.add_space(6.0);
                let _ = accent;
                if ui.button("Close").clicked() {
                    self.show_settings = false;
                }
            });
    }

    fn show_shortcuts_window(&mut self, ctx: &Context) {
        if !self.show_shortcuts {
            return;
        }
        egui::Window::new("Keyboard shortcuts")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(360.0);
                let rows: &[(&str, &str)] = &[
                    ("Ctrl + S", "Save current file"),
                    ("Ctrl + F", "Find & replace bar"),
                    ("Ctrl + Z / Ctrl + Y", "Undo / redo (editor)"),
                    ("Ctrl + A / C / X / V", "Select all / copy / cut / paste"),
                    ("Esc", "Close bars and dialogs"),
                    ("Tab (in editor)", "Insert indentation handled by editor"),
                ];
                for (k, desc) in rows {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(*k).monospace().strong());
                        ui.label(*desc);
                    });
                }
                ui.add_space(6.0);
                if ui.button("Close").clicked() {
                    self.show_shortcuts = false;
                }
            });
    }

    fn show_import_window(&mut self, ctx: &Context) {
        if !self.show_import {
            return;
        }
        let zips = self.import_candidates();
        egui::Window::new("Import ZIP project")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(400.0);
                ui.label("Projects exported as ZIP can be imported here.");
                ui.label(format!("Drop .zip files into: {}", self.data_root.join("imports").display()));
                #[cfg(target_os = "android")]
                if let Some(app) = &self.android_app {
                    if let Some(ext) = app.external_data_path() {
                        ui.label(format!("…or app external files: {}", ext.join("imports").display()));
                    }
                }
                ui.separator();
                if zips.is_empty() {
                    ui.label("No ZIP files found in the imports folders yet.");
                }
                let mut import_this: Option<PathBuf> = None;
                for zip in &zips {
                    ui.horizontal(|ui| {
                        icons::show(ui, "archive", 15.0, self.accent());
                        ui.label(zip.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                        if ui.button("Import").clicked() {
                            import_this = Some(zip.clone());
                        }
                    });
                }
                ui.add_space(6.0);
                if ui.button("Close").clicked() {
                    self.show_import = false;
                }
                if let Some(zip) = import_this {
                    self.show_import = false;
                    let stem = zip.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "imported_project".to_string());
                    let dest = self.projects_dir.join(project::sanitize_name(&stem));
                    match project::import_zip(&zip, &dest) {
                        Ok(n) => {
                            self.log(format!("Imported {n} file(s) from {} to {}", zip.display(), dest.display()));
                            self.settings.output_open = true;
                            self.refresh_recent();
                            if let Some(info) = self.recent.iter().find(|p| p.root == dest).cloned() {
                                self.open_project(info);
                            } else {
                                let info = ProjectInfo {
                                    root: dest.clone(),
                                    manifest: project::ProjectManifest {
                                        name: project::sanitize_name(&stem),
                                        kind: project::detect_kind(&dest),
                                        created_unix: now_unix(),
                                    },
                                };
                                self.open_project(info);
                            }
                        }
                        Err(e) => self.log(format!("Import failed: {e}")),
                    }
                }
            });
    }

    fn show_delete_confirmations(&mut self, ctx: &Context) {
        if let Some(path) = self.delete_file_target.clone() {
            let mut confirm = false;
            let mut cancel = false;
            egui::Window::new("Delete file?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!("Permanently delete:\n{}", path.display()));
                    ui.horizontal(|ui| {
                        if ui.button("Delete").clicked() {
                            confirm = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                    });
                });
            if confirm {
                self.delete_file_target = None;
                self.delete_path_confirmed(path);
            } else if cancel {
                self.delete_file_target = None;
            }
        }
        if let Some(path) = self.delete_project_target.clone() {
            let mut confirm = false;
            let mut cancel = false;
            egui::Window::new("Delete project?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!("Permanently delete this project folder?\n{}", path.display()));
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new("Delete project").fill(Color32::from_rgb(0xB9, 0x1C, 0x1C))).clicked() {
                            confirm = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                    });
                });
            if confirm {
                self.delete_project_target = None;
                match fs::remove_dir_all(&path) {
                    Ok(()) => {
                        self.log(format!("Deleted project {}.", path.display()));
                        if self.current.as_ref().map(|c| &c.root) == Some(&path) {
                            self.close_project();
                        }
                        self.refresh_recent();
                    }
                    Err(e) => self.log(format!("Could not delete project: {e}")),
                }
            } else if cancel {
                self.delete_project_target = None;
            }
        }
    }
}

fn copy_dir_shallow(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)?.flatten() {
        let p = entry.path();
        let out = dst.join(entry.file_name());
        if p.is_dir() {
            copy_dir_shallow(&p, &out)?;
        } else {
            fs::copy(&p, &out)?;
        }
    }
    Ok(())
}
