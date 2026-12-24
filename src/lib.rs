//! sapu: mencari folder hasil build yang aman dibuat ulang.
//!
//! Prinsipnya: kalau ragu, lewati. Lebih baik ruang disk tidak kembali
//! daripada berkas milik pengguna hilang.

pub mod tui;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

/// Jenis folder yang dikenali.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    RustTarget,
    NodeModules,
    PythonVenv,
    Dist,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::RustTarget => "Rust target",
            Kind::NodeModules => "node_modules",
            Kind::PythonVenv => "Python venv",
            Kind::Dist => "dist",
        }
    }

    /// Cara mendapatkan folder itu kembali, dalam bahasa sederhana.
    pub fn how_to_restore(self) -> &'static str {
        match self {
            Kind::RustTarget => "recreated by `cargo build`; the first build will be slower",
            Kind::NodeModules => "reinstall with `npm install` (or pnpm/yarn); needs internet",
            Kind::PythonVenv => {
                "recreate with `python -m venv`; packages missing from your requirements file must be remembered"
            }
            Kind::Dist => "recreated by the project's build command, e.g. `npm run build`",
        }
    }
}

/// Satu folder yang bisa dibersihkan.
#[derive(Debug, Clone)]
pub struct Artifact {
    pub path: PathBuf,
    pub kind: Kind,
    pub size: u64,
    /// Lama (hari) sejak berkas sumber proyek terakhir diubah.
    pub idle_days: u64,
}

const ARTIFACT_NAMES: [&str; 5] = ["target", "node_modules", ".venv", "venv", "dist"];

/// Folder sistem dan aplikasi terpasang. Folder tersembunyi juga dilewati.
const PROTECTED: [&str; 5] = [
    "AppData",
    "Program Files",
    "Program Files (x86)",
    "Windows",
    "$Recycle.Bin",
];

/// Menelusuri `root` tanpa mengikuti symlink atau junction.
pub fn scan(root: &Path) -> Vec<Artifact> {
    let mut found = Vec::new();
    let mut queue = vec![root.to_path_buf()];
    while let Some(dir) = queue.pop() {
        for (name, path) in subdirs(&dir) {
            if ARTIFACT_NAMES.contains(&name.as_str()) {
                if let Some(kind) = classify(&path) {
                    let (size, has_repo) = measure(&path);
                    if !has_repo {
                        found.push(Artifact {
                            idle_days: idle_days(&dir),
                            path,
                            kind,
                            size,
                        });
                    }
                    continue;
                }
                if name == "node_modules" {
                    continue;
                }
            }
            if name.starts_with('.') || PROTECTED.iter().any(|p| name.eq_ignore_ascii_case(p)) {
                continue;
            }
            queue.push(path);
        }
    }
    found
}

/// Menghapus satu folder, setelah memeriksa ulang bahwa ia masih aman.
pub fn remove(artifact: &Artifact) -> io::Result<()> {
    let still_real_dir = fs::symlink_metadata(&artifact.path)?.is_dir();
    if !still_real_dir
        || classify(&artifact.path) != Some(artifact.kind)
        || measure(&artifact.path).1
    {
        return Err(io::Error::other(
            "folder changed since the scan, not deleted",
        ));
    }
    // `remove_dir_all` menghapus tautannya saja, bukan isi di baliknya.
    fs::remove_dir_all(&artifact.path)
}

/// Subfolder asli (symlink dan junction tidak termasuk).
fn subdirs(dir: &Path) -> impl Iterator<Item = (String, PathBuf)> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
}

/// `Some` hanya jika nama folder cocok, ada penanda proyek, dan Git tidak melacak isinya.
fn classify(path: &Path) -> Option<Kind> {
    let parent = path.parent()?;
    let name = path.file_name()?.to_str()?;
    let beside = |file: &str| parent.join(file).is_file();
    let kind = match name {
        "target" if beside("Cargo.toml") => Kind::RustTarget,
        "node_modules" if beside("package.json") => Kind::NodeModules,
        ".venv" | "venv" if path.join("pyvenv.cfg").is_file() => Kind::PythonVenv,
        // `dist` kadang berisi hasil yang sengaja disimpan, jadi syaratnya lebih ketat.
        "dist" if (beside("package.json") || beside("pyproject.toml")) && ignored(parent, name) => {
            Kind::Dist
        }
        _ => return None,
    };
    (!tracked(parent, name)).then_some(kind)
}

fn git(dir: &Path, args: &[&str]) -> io::Result<std::process::Output> {
    Command::new("git").arg("-C").arg(dir).args(args).output()
}

fn ignored(parent: &Path, name: &str) -> bool {
    git(parent, &["check-ignore", "-q", name]).is_ok_and(|o| o.status.success())
}

fn tracked(parent: &Path, name: &str) -> bool {
    if !parent.ancestors().any(|p| p.join(".git").exists()) {
        return false;
    }
    match git(parent, &["--literal-pathspecs", "ls-files", "--", name]) {
        Ok(out) if out.status.success() => !out.stdout.is_empty(),
        // Git tidak bisa memastikan: anggap dilacak.
        _ => true,
    }
}

/// Ukuran total, dan apakah di dalamnya ada repositori Git.
fn measure(path: &Path) -> (u64, bool) {
    let mut size = 0;
    let mut has_repo = false;
    let mut queue = vec![path.to_path_buf()];
    while let Some(dir) = queue.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            has_repo |= entry.file_name() == ".git";
            match entry.file_type() {
                Ok(t) if t.is_dir() => queue.push(entry.path()),
                Ok(t) if t.is_file() => size += entry.metadata().map_or(0, |m| m.len()),
                _ => {}
            }
        }
    }
    (size, has_repo)
}

fn idle_days(project: &Path) -> u64 {
    let mut newest: Option<SystemTime> = None;
    let mut queue = vec![project.to_path_buf()];
    while let Some(dir) = queue.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name();
            match entry.file_type() {
                Ok(t) if t.is_dir() => {
                    let skip = name == ".git" || ARTIFACT_NAMES.iter().any(|a| name == *a);
                    if !skip {
                        queue.push(entry.path());
                    }
                }
                Ok(t) if t.is_file() => {
                    newest = newest.max(entry.metadata().and_then(|m| m.modified()).ok());
                }
                _ => {}
            }
        }
    }
    // Tidak ada berkas sumber atau jam di masa depan: anggap baru disentuh.
    newest
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .map_or(0, |d| d.as_secs() / 86_400)
}

/// "1 folder", "2 folders".
pub fn folders(count: usize) -> String {
    format!("{count} folder{}", if count == 1 { "" } else { "s" })
}

/// Ukuran dalam satuan yang mudah dibaca.
pub fn human(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
