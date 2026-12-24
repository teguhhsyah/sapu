use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use sapu::{Artifact, human};

/// Membersihkan folder hasil build dari proyek yang lama tidak disentuh.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Folder kerja yang dipindai.
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Hanya proyek yang tidak diubah minimal sekian hari.
    #[arg(long, value_name = "HARI", default_value_t = 30)]
    older_than: u64,

    /// Hapus, setelah konfirmasi. Tanpa opsi ini hanya simulasi.
    #[arg(long)]
    delete: bool,

    /// Pilih folder satu per satu di tampilan interaktif.
    #[arg(long, conflicts_with = "delete")]
    tui: bool,
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("sapu: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `Ok(false)` berarti ada folder yang gagal dihapus.
fn run(args: Args) -> io::Result<bool> {
    // Path lengkap, supaya nama induk selalu diketahui.
    let root = std::path::absolute(&args.path)?;
    if !root.is_dir() {
        return Err(io::Error::other(format!(
            "{} bukan folder",
            args.path.display()
        )));
    }

    if args.tui && !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
        return Err(io::Error::other("--tui butuh terminal interaktif"));
    }

    let mut list = sapu::scan(&root);
    list.retain(|a| a.idle_days >= args.older_than);
    list.sort_by_key(|a| std::cmp::Reverse(a.size));

    if list.is_empty() {
        println!(
            "Tidak ada yang bisa dibersihkan (batas umur: {} hari).",
            args.older_than
        );
        return Ok(true);
    }

    if args.tui {
        let chosen = sapu::tui::run(root, list)?;
        if chosen.is_empty() {
            println!("Tidak ada yang dihapus.");
            return Ok(true);
        }
        return Ok(delete(&chosen));
    }

    for a in &list {
        println!(
            "{:>10}  {:>4} hari  {:<12}  {}",
            human(a.size),
            a.idle_days,
            a.kind.label(),
            a.path.display()
        );
    }
    let total: u64 = list.iter().map(|a| a.size).sum();
    println!("\nTotal: {} dalam {} folder.", human(total), list.len());

    let mut kinds: Vec<_> = list.iter().map(|a| a.kind).collect();
    kinds.sort_by_key(|k| k.label());
    kinds.dedup();
    println!("\nKalau dihapus:");
    for k in kinds {
        println!("  {}: {}", k.label(), k.how_to_restore());
    }

    if !args.delete {
        println!("\nSIMULASI: tidak ada yang dihapus. Tambahkan --delete untuk menghapus.");
        return Ok(true);
    }

    print!("\nKetik \"hapus\" untuk menghapus semua folder di atas: ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    if answer.trim() != "hapus" {
        println!("Dibatalkan.");
        return Ok(true);
    }

    Ok(delete(&list))
}

/// `false` berarti ada folder yang gagal dihapus.
fn delete(list: &[Artifact]) -> bool {
    let mut freed = 0;
    let mut ok = true;
    for a in list {
        match sapu::remove(a) {
            Ok(()) => freed += a.size,
            Err(e) => {
                ok = false;
                eprintln!("Gagal: {}: {e}", a.path.display());
            }
        }
    }
    println!("Selesai. Ruang yang kembali: {}.", human(freed));
    ok
}
