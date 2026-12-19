# ILYAN IDE

A high-performance **pure-Rust IDE** for Android (and desktop). Create projects, edit code with syntax highlighting, search and format — then **run and build** Java, Rust and Web projects, all from one app. Professional dark futuristic UI built with `eframe`/`egui` and the **Lucide** icon pack (no emojis anywhere).

## What it does

| Area | Included tools |
|---|---|
| Projects | Create from templates (Java, Rust, Web, Python, Blank), recent projects, delete, entry-file auto-open |
| Explorer | File tree with create/rename/duplicate/delete, new file/folder in any folder, refresh |
| Editor | Tabs with dirty tracking, line numbers, syntax highlighting (Java, Rust, JS/TS, Python, HTML, CSS, JSON, C-family), word wrap, font-size control, undo/redo, find & replace |
| Search | Search in all project files with clickable results |
| Run / Build | Output terminal with streaming logs and Stop button (see matrix below) |
| Project tools | Export ZIP, Import ZIP, Git init & commit (desktop), copy project path |
| Extras | Sticky notes (saved on device), settings + accent themes, keyboard-shortcut panel |
| UI | Dark futuristic theme, 5 accent colors, Lucide line icons everywhere |

### Run / Build support matrix

| Language | Android (APK) | Desktop (`cargo run`) |
|---|---|---|
| Java | **Runs on-device** — compiled & executed with the bundled Janino engine; Build = compile check | Runs with `java` single-file launcher; Build = `javac` |
| Web (HTML/CSS/JS) | **Runs** — opens in your browser (staged preview + FileProvider) | Opens in your browser |
| Rust | Edit + export: no `rustc` toolchain is bundled. Use **Export ZIP**, then `cargo build` anywhere or via GitHub Actions | **Runs** with `cargo run`; Build with `cargo build` |
| Python | Same as Rust: use Export ZIP, run with `python3` anywhere | **Runs** with `python3` |

This is deliberate and stated in the app: ILYAN IDE never pretends a toolchain exists when it doesn't.

## Download the APK

Every push to `main` builds an installable APK with GitHub Actions:

1. Open this repository's **Actions** tab → the latest **Build ILYAN IDE APK** run.
2. Download the `ilyan-ide-apk` artifact and unzip it to get `ilyan-ide.apk`.
3. Install it on your phone (allow installs from unknown sources if prompted).

Tagging a release (`v1.0.0`, …) also attaches the APK to a GitHub Release.

## Build it yourself

### Desktop

```bash
bash scripts/fetch-icons.sh   # Lucide icon pack (online, embedded at build time)
cargo run
cargo test
```

### Android APK (same steps as CI)

```bash
# 1. Rust library for Android (needs the Android NDK)
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a -t x86_64 -o android/app/src/main/jniLibs build --release

# 2. Gradle shell (needs JDK 17 + Android SDK 34)
cd android
gradle wrapper --gradle-version 8.9
./gradlew assembleDebug
# APK: app/build/outputs/apk/debug/app-debug.apk
```

## How it works

- **src/** — the entire IDE in Rust (`eframe`/`egui`): app UI, editor + highlighter, project templates, ZIP engine (stored format, no compression — written from scratch), and the run/build engine.
- **android/** — a thin Gradle shell whose only job is packaging: `NativeActivity` loads `libilyan_ide.so`, plus two small Java helpers — `JavaRunner` (Janino: compile + run your Java code on-device) and `AndroidBridge` (JNI: run Java, open web previews in the browser).
- **Icons** come from the [Lucide](https://lucide.dev) pack. `scripts/fetch-icons.sh` downloads the SVGs; they are embedded into the binary with `include_bytes!`, so the IDE works fully offline afterwards.
- **Storage**: projects live in the app's private data folder (`ilyan_projects`-style layout under the app data dir). Drop ZIPs into `<data>/imports` to import them; exports land in `<data>/exports` (mirrored to app external files on Android).

## Repository layout

```
src/            Rust IDE (app, editor, highlight, icons, project, runner)
assets/icons/   Lucide SVGs (fetched online, committed for offline builds)
scripts/        fetch-icons.sh
android/        Gradle APK shell + JNI bridge (JavaRunner, AndroidBridge)
.github/        GitHub Actions: tests → Rust-ndk build → APK → artifact/release
```

## License

MIT. Lucide icons are ISC licensed (see https://lucide.dev/license).
