use std::path::PathBuf;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use sapu::tui::{Action, App};
use sapu::{Artifact, Kind};

fn app(jumlah: usize) -> App {
    let root = PathBuf::from("kerja");
    let items = (0..jumlah)
        .map(|i| Artifact {
            path: root.join(format!("proyek{i:02}")).join("target"),
            kind: Kind::RustTarget,
            size: 1024,
            idle_days: 40,
        })
        .collect();
    App::new(root, items)
}

fn tekan(app: &mut App, code: KeyCode) -> Action {
    app.on_key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn ketik(app: &mut App, teks: &str) -> Action {
    for c in teks.chars() {
        tekan(app, KeyCode::Char(c));
    }
    tekan(app, KeyCode::Enter)
}

fn terpilih(app: &App) -> Vec<String> {
    app.selected()
        .iter()
        .map(|a| {
            a.path
                .parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

fn layar(app: &mut App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(100, 20)).unwrap();
    terminal.draw(|f| app.draw(f)).unwrap();
    let buffer = terminal.backend().buffer();
    buffer.content().iter().map(|c| c.symbol()).collect()
}

#[test]
fn keterangan_panjang_tidak_terpotong_di_terminal_80_kolom() {
    let item = Artifact {
        path: PathBuf::from("kerja/p/.venv"),
        kind: Kind::PythonVenv,
        size: 1,
        idle_days: 40,
    };
    let mut a = App::new(PathBuf::from("kerja"), vec![item]);
    let mut terminal = Terminal::new(TestBackend::new(80, 12)).unwrap();
    terminal.draw(|f| a.draw(f)).unwrap();
    let teks: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(teks.contains("remembered"), "{teks}");
}

#[test]
fn awalnya_tidak_ada_yang_dipilih() {
    let mut a = app(3);
    assert!(terpilih(&a).is_empty());
    // Enter tanpa pilihan tidak membuka konfirmasi.
    tekan(&mut a, KeyCode::Enter);
    assert!(!layar(&mut a).contains("PERMANENTLY"));
}

#[test]
fn spasi_mencentang_baris_yang_disorot() {
    let mut a = app(3);
    tekan(&mut a, KeyCode::Down);
    tekan(&mut a, KeyCode::Char(' '));
    assert_eq!(terpilih(&a), ["proyek01"]);
    assert!(layar(&mut a).contains("[x]"));

    tekan(&mut a, KeyCode::Char(' '));
    assert!(terpilih(&a).is_empty());
}

#[test]
fn a_mencentang_semua_lalu_mengosongkan() {
    let mut a = app(3);
    tekan(&mut a, KeyCode::Char('a'));
    assert_eq!(terpilih(&a).len(), 3);
    tekan(&mut a, KeyCode::Char('a'));
    assert!(terpilih(&a).is_empty());
}

#[test]
fn hapus_butuh_kata_konfirmasi() {
    let mut a = app(3);
    tekan(&mut a, KeyCode::Char(' '));
    tekan(&mut a, KeyCode::Enter);
    assert!(layar(&mut a).contains("PERMANENTLY"));

    assert_eq!(ketik(&mut a, "y"), Action::Continue);
    tekan(&mut a, KeyCode::Backspace);
    assert_eq!(ketik(&mut a, "delete"), Action::Delete);
}

#[test]
fn esc_membatalkan_konfirmasi_dan_q_keluar() {
    let mut a = app(3);
    tekan(&mut a, KeyCode::Char(' '));
    tekan(&mut a, KeyCode::Enter);
    assert_eq!(tekan(&mut a, KeyCode::Esc), Action::Continue);
    assert!(!layar(&mut a).contains("PERMANENTLY"));
    assert_eq!(tekan(&mut a, KeyCode::Char('q')), Action::Quit);
}

#[test]
fn ctrl_c_keluar_dari_mana_pun() {
    let mut a = app(1);
    tekan(&mut a, KeyCode::Char(' '));
    tekan(&mut a, KeyCode::Enter);
    let key = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(a.on_key(key), Action::Quit);
}

#[test]
fn pelepasan_tombol_diabaikan() {
    // Windows mengirim kejadian tekan DAN lepas untuk satu ketukan.
    let mut a = app(1);
    tekan(&mut a, KeyCode::Char(' '));
    let mut lepas = KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE);
    lepas.kind = KeyEventKind::Release;
    a.on_key(lepas);
    assert_eq!(terpilih(&a).len(), 1);
}

#[test]
fn daftar_panjang_ikut_menggulir() {
    let mut a = app(50);
    for _ in 0..60 {
        tekan(&mut a, KeyCode::Down);
    }
    assert!(layar(&mut a).contains("proyek49"));
}
