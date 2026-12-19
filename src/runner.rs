//! Run / Build engine for ILYAN IDE.
//!
//! Desktop: real subprocesses with streaming output (java single-file
//! launcher, cargo, python3, system browser opener).
//! Android: Java runs on-device through the bundled Janino-based
//! `AndroidBridge` (JNI), Web opens via Intent + FileProvider, and
//! Rust/Python builds are directed to Export-ZIP / cloud build because
//! those toolchains are not bundled in the APK (stated honestly in UI).

use crate::project::{self, ProjectKind};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

#[cfg(target_os = "android")]
pub type AndroidAppHandle = winit::platform::android::activity::AndroidApp;
#[cfg(not(target_os = "android"))]
pub type AndroidAppHandle = ();

pub struct RunningJob {
    rx: mpsc::Receiver<String>,
    child: Arc<Mutex<Option<Child>>>,
    status: Arc<Mutex<Option<i32>>>,
    done: Arc<AtomicBool>,
    pub label: String,
}

impl RunningJob {
    pub fn is_running(&self) -> bool {
        !self.done.load(Ordering::SeqCst)
    }
    pub fn drain(&self) -> Vec<String> {
        let mut out = Vec::new();
        while let Ok(line) = self.rx.try_recv() {
            out.push(line);
        }
        out
    }
    pub fn stop(&self) {
        if let Ok(mut guard) = self.child.lock() {
            if let Some(child) = guard.as_mut() {
                let _ = child.kill();
            }
        }
    }
    pub fn exit_code(&self) -> Option<i32> {
        *self.status.lock().ok()?
    }
}

fn spawn_streaming(label: &str, mut cmd: Command) -> Result<RunningJob, String> {
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Could not start '{label}': {e}. Is it installed and on PATH?"))?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let child = Arc::new(Mutex::new(Some(child)));
    let status: Arc<Mutex<Option<i32>>> = Arc::new(Mutex::new(None));
    let done = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel::<String>();

    fn spawn_reader<R: std::io::Read + Send + 'static>(tx: mpsc::Sender<String>, stream: R) {
        std::thread::spawn(move || {
            let reader = BufReader::new(stream);
            for line in reader.lines() {
                match line {
                    Ok(l) => {
                        if tx.send(l).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
    }
    if let Some(s) = stdout {
        spawn_reader(tx.clone(), s);
    }
    if let Some(s) = stderr {
        spawn_reader(tx.clone(), s);
    }

    {
        let child = child.clone();
        let status = status.clone();
        let done = done.clone();
        let tx = tx.clone();
        std::thread::spawn(move || loop {
            let mut exited: Option<i32> = None;
            let mut finished = false;
            if let Ok(mut guard) = child.lock() {
                match guard.as_mut() {
                    Some(c) => match c.try_wait() {
                        Ok(Some(s)) => {
                            exited = Some(s.code().unwrap_or(-1));
                            finished = true;
                        }
                        Ok(None) => {}
                        Err(_) => {
                            finished = true;
                        }
                    },
                    None => {
                        finished = true;
                    }
                }
            }
            if finished {
                if let Ok(mut st) = status.lock() {
                    *st = exited;
                }
                done.store(true, Ordering::SeqCst);
                let _ = tx.send(format!("[process exited{}]", exited.map(|c| format!(" code {c}")).unwrap_or_default()));
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        });
    }

    Ok(RunningJob {
        rx,
        child,
        status,
        done,
        label: label.to_string(),
    })
}

pub enum RunResult {
    Lines(Vec<String>),
    Job(RunningJob),
}

fn ext_of(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

pub fn find_entry(root: &Path, kind: ProjectKind, active: Option<&Path>) -> PathBuf {
    if let Some(active) = active {
        let e = ext_of(active);
        let wanted = match kind {
            ProjectKind::Java => e == "java",
            ProjectKind::Web => e == "html" || e == "htm",
            ProjectKind::Python => e == "py",
            _ => false,
        };
        if wanted {
            return active.to_path_buf();
        }
    }
    match kind {
        ProjectKind::Java => {
            let cand = root.join("Main.java");
            if cand.exists() {
                return cand;
            }
            project::list_tree(root)
                .into_iter()
                .find(|p| p.is_file() && ext_of(p) == "java")
                .unwrap_or(cand)
        }
        ProjectKind::Web => {
            let cand = root.join("index.html");
            if cand.exists() {
                cand
            } else {
                project::list_tree(root)
                    .into_iter()
                    .find(|p| p.is_file() && (ext_of(p) == "html" || ext_of(p) == "htm"))
                    .unwrap_or(cand)
            }
        }
        ProjectKind::Python => {
            let cand = root.join("main.py");
            if cand.exists() {
                cand
            } else {
                project::list_tree(root)
                    .into_iter()
                    .find(|p| p.is_file() && ext_of(p) == "py")
                    .unwrap_or(cand)
            }
        }
        _ => root.to_path_buf(),
    }
}

/// Effective kind: an open .java/.html/.py file overrides the project kind.
fn effective_kind(kind: ProjectKind, active: Option<&Path>) -> ProjectKind {
    if let Some(active) = active {
        match ext_of(active).as_str() {
            "java" => return ProjectKind::Java,
            "html" | "htm" => return ProjectKind::Web,
            "py" => return ProjectKind::Python,
            "rs" => return ProjectKind::Rust,
            _ => {}
        }
    }
    kind
}

pub fn java_class_name(source: &str, fallback_file: &Path) -> String {
    // Find "public class X" / "class X" (word scan, good enough for templates).
    let words: Vec<&str> = source.split(|c: char| !(c.is_alphanumeric() || c == '_')).collect();
    for w in words.windows(2) {
        if w[0] == "class" && !w[1].is_empty() && w[1].chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && w[1] != "class" {
            return w[1].to_string();
        }
    }
    fallback_file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Main".to_string())
}

#[cfg(target_os = "android")]
fn android_run_java(app: &AndroidAppHandle, source: &str, class: &str, compile_only: bool) -> Result<String, String> {
    jni_call_string(app, if compile_only { "compileJava" } else { "runJava" }, &[source, class], None)
}

#[cfg(target_os = "android")]
fn android_open_html(app: &AndroidAppHandle, html_path: &Path) -> Result<String, String> {
    jni_call_string(
        app,
        "openFile",
        &[html_path.to_string_lossy().as_ref()],
        Some(app),
    )
}

/// Copy a directory tree (used to stage web previews into the cache
/// so the browser can read them via FileProvider).
#[cfg(target_os = "android")]
fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for path in project::list_tree(src) {
        let rel = path.strip_prefix(src).unwrap_or(&path).to_path_buf();
        let out = dst.join(&rel);
        if path.is_dir() {
            fs::create_dir_all(&out)?;
        } else if path.is_file() {
            if let Some(parent) = out.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&path, &out)?;
        }
    }
    Ok(())
}

#[cfg(target_os = "android")]
fn jni_call_string(
    app: &AndroidAppHandle,
    method: &str,
    string_args: &[&str],
    activity_arg: Option<&AndroidAppHandle>,
) -> Result<String, String> {
    use jni::objects::{JClass, JObject, JString, JValue};
    use jni::JavaVM;

    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }
        .map_err(|e| format!("JavaVM unavailable: {e}"))?;
    let mut guard = vm
        .attach_current_thread()
        .map_err(|e| format!("Could not attach JNI thread: {e}"))?;
    // The Activity is a JNI global reference: wrap it, use it, then forget
    // it so we never DeleteGlobalRef / DeleteLocalRef on it.
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };

    let result = (|env: &mut jni::JNIEnv| -> Result<String, String> {
        let err = |env: &mut jni::JNIEnv, e: jni::errors::Error| {
            let _ = env.exception_clear();
            format!("JNI error: {e}")
        };
        let thread_class_loader = match env.call_method(&activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[] as &[JValue]) {
            Ok(v) => v.l().map_err(|e| err(env, e))?,
            Err(e) => return Err(err(env, e)),
        };
        let bridge_name = env
            .new_string("com.ilyan.ide.AndroidBridge")
            .map_err(|e| err(env, e))?;
        let bridge_name_obj: JObject = bridge_name.into();
        let cls_obj = match env.call_method(
            &thread_class_loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[JValue::Object(&bridge_name_obj)],
        ) {
            Ok(v) => v.l().map_err(|e| err(env, e))?,
            Err(e) => return Err(err(env, e)),
        };
        let cls = unsafe { JClass::from_raw(cls_obj.as_raw()) };
        std::mem::forget(cls_obj);

        let mut jargs: Vec<JValue> = Vec::new();
        let mut holders: Vec<JObject> = Vec::new();
        if activity_arg.is_some() {
            jargs.push(JValue::Object(&activity));
        }
        for a in string_args {
            let js = env.new_string(*a).map_err(|e| err(env, e))?;
            holders.push(JObject::from(js));
        }
        for h in &holders {
            jargs.push(JValue::Object(h));
        }
        let sig = if activity_arg.is_some() {
            "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;"
        } else {
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;"
        };
        let ret = match env.call_static_method(&cls, method, sig, &jargs) {
            Ok(v) => v,
            Err(e) => return Err(err(env, e)),
        };
        let obj = ret.l().map_err(|e| err(env, e))?;
        let jstr = JString::from(obj);
        let java_str = env.get_string(&jstr).map_err(|e| err(env, e))?;
        Ok(String::from(java_str.to_owned()))
    })(&mut guard);

    std::mem::forget(activity);
    result
}

pub fn run_current(
    kind: ProjectKind,
    root: &Path,
    active_file: Option<&Path>,
    android_app: Option<&AndroidAppHandle>,
) -> RunResult {
    let kind = effective_kind(kind, active_file);
    let entry = find_entry(root, kind, active_file);
    match kind {
        ProjectKind::Java => {
            if !entry.exists() {
                return RunResult::Lines(vec![
                    format!("No Java file found to run (looked for {}).", entry.display()),
                    "Create a .java file with a main method, then press Run.".to_string(),
                ]);
            }
            #[cfg(target_os = "android")]
            if let Some(app) = android_app {
                let source = fs::read_to_string(&entry).unwrap_or_default();
                let class = java_class_name(&source, &entry);
                return match android_run_java(app, &source, &class, false) {
                    Ok(out) => {
                        let mut lines = vec![format!("Running {} (Android Java engine)…", entry.display())];
                        if out.trim().is_empty() {
                            lines.push("(program produced no output)".to_string());
                        } else {
                            lines.extend(out.lines().map(|l| l.to_string()));
                        }
                        RunResult::Lines(lines)
                    }
                    Err(e) => RunResult::Lines(vec![
                        format!("Java run failed: {e}"),
                        "The bundled Java bridge is unavailable in this build.".to_string(),
                    ]),
                };
            }
            #[cfg(not(target_os = "android"))]
            {
                let _ = android_app;
                let mut cmd = Command::new("java");
                cmd.arg(&entry).current_dir(root);
                match spawn_streaming("java", cmd) {
                    Ok(job) => RunResult::Job(job),
                    Err(e) => RunResult::Lines(vec![e, "Install a JDK (java 17+) on this machine to run Java here.".to_string()]),
                }
            }
            #[cfg(target_os = "android")]
            {
                RunResult::Lines(vec!["Java bridge unavailable: no Android activity handle.".to_string()])
            }
        }
        ProjectKind::Rust => {
            #[cfg(not(target_os = "android"))]
            {
                let _ = android_app;
                if root.join("Cargo.toml").exists() {
                    let mut cmd = Command::new("cargo");
                    cmd.arg("run").current_dir(root);
                    match spawn_streaming("cargo run", cmd) {
                        Ok(job) => RunResult::Job(job),
                        Err(e) => RunResult::Lines(vec![e]),
                    }
                } else if entry.exists() {
                    let mut cmd = Command::new("rustc");
                    cmd.arg(&entry).arg("-o").arg(root.join("ilyan_bin")).current_dir(root);
                    match spawn_streaming("rustc", cmd) {
                        Ok(job) => RunResult::Job(job),
                        Err(e) => RunResult::Lines(vec![e]),
                    }
                } else {
                    RunResult::Lines(vec![
                        "No Cargo.toml or .rs file found in this project.".to_string(),
                        "Create a Rust project from the Home screen, or add src/main.rs.".to_string(),
                    ])
                }
            }
            #[cfg(target_os = "android")]
            {
                let _ = android_app;
                RunResult::Lines(vec![
                    "Rust cannot be compiled on-device in this build (no rustc toolchain is bundled).".to_string(),
                    "What you can do:".to_string(),
                    "  1. Use Tools -> Export ZIP in this IDE.".to_string(),
                    "  2. Build the ZIP anywhere with `cargo build`, or push it to GitHub and".to_string(),
                    "     build with GitHub Actions (this IDE's own repo includes a ready workflow).".to_string(),
                    "Editing, search, format and export all work fully on Android.".to_string(),
                ])
            }
        }
        ProjectKind::Web => {
            if !entry.exists() {
                return RunResult::Lines(vec![
                    format!("No web page found (looked for {}).", entry.display()),
                    "Create index.html, then press Run.".to_string(),
                ]);
            }
            #[cfg(target_os = "android")]
            if let Some(app) = android_app {
                let stage = app
                    .external_data_path()
                    .or_else(|| app.internal_data_path())
                    .map(|b| b.join("preview").join(root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "project".to_string())));
                if let Some(stage) = stage {
                    let _ = fs::remove_dir_all(&stage);
                    if copy_tree(root, &stage).is_ok() {
                        let rel = entry.strip_prefix(root).unwrap_or(&entry).to_path_buf();
                        let staged = stage.join(rel);
                        return match android_open_html(app, &staged) {
                            Ok(msg) => RunResult::Lines(vec![msg, format!("Preview staged at {}", staged.display())]),
                            Err(e) => RunResult::Lines(vec![format!("Could not open browser: {e}"), format!("File: {}", staged.display())]),
                        };
                    }
                }
                return match android_open_html(app, &entry) {
                    Ok(msg) => RunResult::Lines(vec![msg]),
                    Err(e) => RunResult::Lines(vec![format!("Could not open browser: {e}"), format!("File: {}", entry.display())]),
                };
            }
            #[cfg(not(target_os = "android"))]
            {
                let _ = android_app;
                match open_in_desktop_browser(&entry) {
                    Ok(()) => RunResult::Lines(vec![format!("Opened {} in your browser.", entry.display())]),
                    Err(e) => RunResult::Lines(vec![format!("Could not open browser: {e}"), format!("Open this file manually: {}", entry.display())]),
                }
            }
            #[cfg(target_os = "android")]
            {
                RunResult::Lines(vec![format!("Web preview unavailable (no activity). File: {}", entry.display())])
            }
        }
        ProjectKind::Python => {
            #[cfg(not(target_os = "android"))]
            {
                let _ = android_app;
                if !entry.exists() {
                    return RunResult::Lines(vec![format!("No Python file found (looked for {}).", entry.display())]);
                }
                let mut cmd = Command::new("python3");
                cmd.arg(&entry).current_dir(root);
                match spawn_streaming("python3", cmd) {
                    Ok(job) => RunResult::Job(job),
                    Err(e) => RunResult::Lines(vec![e, "Install python3 to run Python on this machine.".to_string()]),
                }
            }
            #[cfg(target_os = "android")]
            {
                let _ = android_app;
                RunResult::Lines(vec![
                    "Python is not bundled in this APK, so it cannot run on-device yet.".to_string(),
                    "Use Tools -> Export ZIP, then run the .py file anywhere with python3.".to_string(),
                    "Tip: Java and Web projects run fully on Android in this build.".to_string(),
                ])
            }
        }
        ProjectKind::Blank => RunResult::Lines(vec![
            "This is a blank project. Open a code file (.java, .html, .py, .rs) and press Run,".to_string(),
            "or create a Java / Rust / Web project from the Home screen.".to_string(),
        ]),
    }
}

pub fn build_current(
    kind: ProjectKind,
    root: &Path,
    active_file: Option<&Path>,
    android_app: Option<&AndroidAppHandle>,
) -> RunResult {
    let kind = effective_kind(kind, active_file);
    match kind {
        ProjectKind::Java => {
            let entry = find_entry(root, kind, active_file);
            #[cfg(target_os = "android")]
            if let Some(app) = android_app {
                if !entry.exists() {
                    return RunResult::Lines(vec!["No .java file to build.".to_string()]);
                }
                let source = fs::read_to_string(&entry).unwrap_or_default();
                let class = java_class_name(&source, &entry);
                return match android_run_java(app, &source, &class, true) {
                    Ok(out) => RunResult::Lines(vec![format!("Build check for {}:", entry.display()), out]),
                    Err(e) => RunResult::Lines(vec![format!("Build failed: {e}")]),
                };
            }
            #[cfg(not(target_os = "android"))]
            {
                let _ = android_app;
                let files: Vec<PathBuf> = project::list_tree(root)
                    .into_iter()
                    .filter(|p| p.is_file() && ext_of(p) == "java")
                    .collect();
                if files.is_empty() {
                    return RunResult::Lines(vec!["No .java files found to build.".to_string()]);
                }
                let out_dir = root.join("out");
                let _ = fs::create_dir_all(&out_dir);
                let mut cmd = Command::new("javac");
                cmd.arg("-d").arg(&out_dir);
                for f in &files {
                    cmd.arg(f);
                }
                cmd.current_dir(root);
                match spawn_streaming("javac", cmd) {
                    Ok(job) => RunResult::Job(job),
                    Err(e) => RunResult::Lines(vec![e]),
                }
            }
            #[cfg(target_os = "android")]
            {
                RunResult::Lines(vec!["Java build unavailable through JNI bridge.".to_string()])
            }
        }
        ProjectKind::Rust => {
            #[cfg(not(target_os = "android"))]
            {
                let _ = android_app;
                if root.join("Cargo.toml").exists() {
                    let mut cmd = Command::new("cargo");
                    cmd.arg("build").current_dir(root);
                    match spawn_streaming("cargo build", cmd) {
                        Ok(job) => RunResult::Job(job),
                        Err(e) => RunResult::Lines(vec![e]),
                    }
                } else {
                    RunResult::Lines(vec!["No Cargo.toml in this project — nothing to build.".to_string()])
                }
            }
            #[cfg(target_os = "android")]
            {
                let _ = android_app;
                RunResult::Lines(vec![
                    "cargo build needs a Rust toolchain (not bundled on Android).".to_string(),
                    "Use Tools -> Export ZIP and build on desktop / GitHub Actions.".to_string(),
                ])
            }
        }
        ProjectKind::Web => {
            let entry = find_entry(root, kind, active_file);
            if entry.exists() {
                let text = fs::read_to_string(&entry).unwrap_or_default();
                let files = project::list_tree(root).into_iter().filter(|p| p.is_file()).count();
                RunResult::Lines(vec![
                    format!("Web check OK: {} ({} lines, {} files in project).", entry.display(), text.lines().count(), files),
                    if text.to_lowercase().contains("</html>") { "Document closes with </html>." .to_string() } else { "Warning: no closing </html> tag found.".to_string() },
                ])
            } else {
                RunResult::Lines(vec![format!("No web entry file found ({}).", entry.display())])
            }
        }
        ProjectKind::Python => {
            #[cfg(not(target_os = "android"))]
            {
                let _ = android_app;
                let entry = find_entry(root, kind, active_file);
                let mut cmd = Command::new("python3");
                cmd.arg("-m").arg("py_compile").arg(&entry);
                match spawn_streaming("python3 -m py_compile", cmd) {
                    Ok(job) => RunResult::Job(job),
                    Err(e) => RunResult::Lines(vec![e]),
                }
            }
            #[cfg(target_os = "android")]
            {
                let _ = android_app;
                RunResult::Lines(vec!["Python syntax check needs python3 (not bundled on Android).".to_string()])
            }
        }
        ProjectKind::Blank => RunResult::Lines(vec!["Blank project — nothing to build.".to_string()]),
    }
}

#[cfg(not(target_os = "android"))]
fn open_in_desktop_browser(file: &Path) -> Result<(), String> {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "cmd"
    } else {
        "xdg-open"
    };
    let mut cmd = Command::new(opener);
    if cfg!(target_os = "windows") {
        cmd.arg("/c").arg("start").arg("");
    }
    cmd.arg(file).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn git_init(root: &Path) -> Vec<String> {
    #[cfg(not(target_os = "android"))]
    {
        let out = Command::new("git").arg("-C").arg(root).arg("init").output();
        match out {
            Ok(o) => {
                let mut lines = vec!["git init:".to_string()];
                lines.extend(String::from_utf8_lossy(&o.stdout).lines().map(|l| l.to_string()));
                lines.extend(String::from_utf8_lossy(&o.stderr).lines().map(|l| l.to_string()));
                lines.push("Tip: use Git Commit (Tools) to save a snapshot.".to_string());
                lines
            }
            Err(e) => vec![format!("git not found on this machine: {e}")],
        }
    }
    #[cfg(target_os = "android")]
    {
        let _ = root;
        vec![
            "Git is not bundled inside the APK.".to_string(),
            "Your project is plain files: use Tools -> Export ZIP and run git anywhere".to_string(),
            "(Termux on Android, or any computer / GitHub).".to_string(),
        ]
    }
}

pub fn git_commit(root: &Path, message: &str) -> Vec<String> {
    #[cfg(not(target_os = "android"))]
    {
        let msg = if message.trim().is_empty() { "ILYAN IDE snapshot" } else { message.trim() };
        let mut lines = Vec::new();
        for args in [&["add", "-A"][..], &["commit", "-m", msg][..]] {
            match Command::new("git").arg("-C").arg(root).args(args.iter()).output() {
                Ok(o) => {
                    let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
                    for l in text.lines() {
                        lines.push(l.to_string());
                    }
                    if !o.status.success() && args[0] == "commit" {
                        lines.push("(nothing to commit, or git identity not set — run: git config --global user.email you@example.com)".to_string());
                    }
                }
                Err(e) => return vec![format!("git not found: {e}")],
            }
        }
        if lines.is_empty() {
            lines.push("Committed.".to_string());
        }
        lines
    }
    #[cfg(target_os = "android")]
    {
        let _ = (root, message);
        vec!["Git operations need a git binary (not bundled on Android). Use Export ZIP.".to_string()]
    }
}

pub fn is_android() -> bool {
    cfg!(target_os = "android")
}
