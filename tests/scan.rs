use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime};

use sapu::{Kind, remove, scan};
use tempfile::tempdir;

fn put(root: &Path, file: &str, content: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn found(root: &Path) -> Vec<(String, Kind)> {
    let mut list: Vec<_> = scan(root)
        .into_iter()
        .map(|a| {
            let rel = a.path.strip_prefix(root).unwrap();
            (rel.to_string_lossy().replace('\\', "/"), a.kind)
        })
        .collect();
    list.sort_by(|a, b| a.0.cmp(&b.0));
    list
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} gagal");
}

#[test]
fn folder_dikenali_hanya_jika_ada_penanda_proyek() {
    let t = tempdir().unwrap();
    let r = t.path();
    put(r, "a/Cargo.toml", "");
    put(r, "a/target/x.bin", "x");
    put(r, "b/package.json", "{}");
    put(r, "b/node_modules/m/index.js", "x");
    put(r, "c/.venv/pyvenv.cfg", "");
    // Nama sama, tanpa penanda: bisa jadi data milik pengguna.
    put(r, "d/target/foto.jpg", "x");
    put(r, "d/node_modules/catatan.txt", "x");
    put(r, "d/venv/catatan.txt", "x");

    assert_eq!(
        found(r),
        vec![
            ("a/target".to_string(), Kind::RustTarget),
            ("b/node_modules".to_string(), Kind::NodeModules),
            ("c/.venv".to_string(), Kind::PythonVenv),
        ]
    );
}

#[test]
fn folder_aplikasi_terpasang_tidak_disentuh() {
    let t = tempdir().unwrap();
    let r = t.path();
    for app in [".vscode/extensions/x", "AppData/Local/app"] {
        put(r, &format!("{app}/package.json"), "{}");
        put(r, &format!("{app}/node_modules/m/index.js"), "x");
    }
    assert!(found(r).is_empty());
}

#[test]
fn folder_bersarang_dihitung_sekali() {
    let t = tempdir().unwrap();
    let r = t.path();
    put(r, "p/package.json", "{}");
    put(r, "p/node_modules/m/package.json", "{}");
    put(r, "p/node_modules/m/node_modules/n/index.js", "12345");

    let list = scan(r);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].size, 2 + 5);
}

#[test]
fn umur_dihitung_dari_berkas_sumber_bukan_hasil_build() {
    let t = tempdir().unwrap();
    let r = t.path();
    put(r, "p/Cargo.toml", "");
    put(r, "p/target/baru.bin", "x");
    let lama = SystemTime::now() - Duration::from_secs(40 * 86_400);
    fs::File::options()
        .write(true)
        .open(r.join("p/Cargo.toml"))
        .unwrap()
        .set_modified(lama)
        .unwrap();

    assert_eq!(scan(r)[0].idle_days, 40);
}

#[test]
fn dist_hanya_dikenali_jika_diabaikan_git() {
    let t = tempdir().unwrap();
    let r = t.path();
    put(r, "tanpa_git/package.json", "{}");
    put(r, "tanpa_git/dist/a.js", "x");
    put(r, "repo/package.json", "{}");
    put(r, "repo/.gitignore", "dist/\n");
    put(r, "repo/dist/a.js", "x");
    git(&r.join("repo"), &["init", "-q"]);

    assert_eq!(found(r), vec![("repo/dist".to_string(), Kind::Dist)]);
}

#[test]
fn folder_berisi_berkas_yang_dilacak_git_dilewati() {
    let t = tempdir().unwrap();
    let r = t.path();
    put(r, "p/Cargo.toml", "");
    put(r, "p/target/penting.txt", "x");
    git(&r.join("p"), &["init", "-q"]);
    git(&r.join("p"), &["add", "-f", "target/penting.txt"]);

    assert!(found(r).is_empty());
}

#[test]
fn folder_berisi_repo_git_lain_dilewati() {
    let t = tempdir().unwrap();
    let r = t.path();
    put(r, "p/package.json", "{}");
    // Paket yang sedang diedit langsung di node_modules.
    put(
        r,
        "p/node_modules/paketku/.git/HEAD",
        "ref: refs/heads/main",
    );

    assert!(found(r).is_empty());
}

#[test]
fn hapus_tidak_menembus_junction() {
    let t = tempdir().unwrap();
    let r = t.path();
    put(r, "luar/penting.txt", "jangan hilang");
    put(r, "p/Cargo.toml", "");
    put(r, "p/target/x.bin", "x");
    // `mklink` menolak garis miring "/", jadi path disusun per bagian.
    let link = r.join("p").join("target").join("pintu");
    #[cfg(windows)]
    {
        let status = Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(r.join("luar"))
            .status()
            .unwrap();
        assert!(status.success());
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(r.join("luar"), &link).unwrap();

    let list = scan(&r.join("p"));
    assert_eq!(list[0].size, 1, "isi di balik junction tidak ikut dihitung");
    remove(&list[0]).unwrap();

    assert!(!r.join("p/target").exists());
    assert!(r.join("luar/penting.txt").exists());
}

#[test]
fn hapus_ditolak_jika_penanda_sudah_hilang() {
    let t = tempdir().unwrap();
    let r = t.path();
    put(r, "p/Cargo.toml", "");
    put(r, "p/target/x.bin", "x");
    let list = scan(r);
    fs::remove_file(r.join("p/Cargo.toml")).unwrap();

    assert!(remove(&list[0]).is_err());
    assert!(r.join("p/target/x.bin").exists());
}
