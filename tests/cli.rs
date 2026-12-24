use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use tempfile::tempdir;

fn proyek(root: &Path) {
    fs::create_dir_all(root.join("p").join("target")).unwrap();
    fs::write(root.join("p").join("Cargo.toml"), "").unwrap();
    fs::write(root.join("p").join("target").join("x.bin"), "x").unwrap();
}

fn jalankan(root: &Path, args: &[&str], ketikan: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sapu"))
        .arg(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(ketikan.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn tui_menolak_dijalankan_tanpa_terminal() {
    let t = tempdir().unwrap();
    proyek(t.path());

    let out = Command::new(env!("CARGO_BIN_EXE_sapu"))
        .arg(t.path())
        .args(["--older-than", "0", "--tui"])
        .stdin(Stdio::null())
        .output()
        .unwrap();

    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("needs an interactive terminal"));
    assert!(t.path().join("p/target/x.bin").exists());
}

#[test]
fn tanpa_opsi_hapus_hanya_simulasi() {
    let t = tempdir().unwrap();
    proyek(t.path());

    let out = jalankan(t.path(), &["--older-than", "0"], "delete\n");

    assert!(out.contains("target"), "{out}");
    assert!(out.contains("DRY RUN"), "{out}");
    assert!(t.path().join("p/target/x.bin").exists());
}

#[test]
fn hapus_batal_jika_konfirmasi_salah() {
    let t = tempdir().unwrap();
    proyek(t.path());

    jalankan(t.path(), &["--older-than", "0", "--delete"], "y\n");

    assert!(t.path().join("p/target/x.bin").exists());
}

#[test]
fn hapus_jalan_setelah_konfirmasi() {
    let t = tempdir().unwrap();
    proyek(t.path());

    jalankan(t.path(), &["--older-than", "0", "--delete"], "delete\n");

    assert!(!t.path().join("p/target").exists());
    assert!(t.path().join("p/Cargo.toml").exists());
}

#[test]
fn memberi_tahu_folder_yang_tersaring_umur() {
    let t = tempdir().unwrap();
    proyek(t.path());

    let out = jalankan(t.path(), &[], "");
    assert!(out.contains("1 folder (1 B) not shown"), "{out}");
    assert!(out.contains("--older-than 0"), "{out}");

    let semua = jalankan(t.path(), &["--older-than", "0"], "");
    assert!(!semua.contains("not shown"), "{semua}");
}

#[test]
fn bawaan_melewati_proyek_yang_baru_disentuh() {
    let t = tempdir().unwrap();
    proyek(t.path());

    jalankan(t.path(), &["--delete"], "delete\n");

    assert!(t.path().join("p/target/x.bin").exists());
}
