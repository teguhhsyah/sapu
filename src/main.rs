use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use sapu::{Artifact, folders, human};

/// Clean up build folders of projects you have not touched for a while.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Folder to scan.
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Only projects unchanged for at least this many days.
    #[arg(long, value_name = "DAYS", default_value_t = 30)]
    older_than: u64,

    /// Delete after confirmation. Without this option it is a dry run.
    #[arg(long)]
    delete: bool,

    /// Pick folders one by one in an interactive view.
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
            "{} is not a folder",
            args.path.display()
        )));
    }

    if args.tui && !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
        return Err(io::Error::other("--tui needs an interactive terminal"));
    }

    let (mut list, recent): (Vec<_>, Vec<_>) = sapu::scan(&root)
        .into_iter()
        .partition(|a| a.idle_days >= args.older_than);
    list.sort_by_key(|a| std::cmp::Reverse(a.size));

    if list.is_empty() {
        println!("Nothing to clean (age limit: {} days).", args.older_than);
        note_recent(&recent, args.older_than);
        return Ok(true);
    }

    if args.tui {
        let chosen = sapu::tui::run(root, list)?;
        note_recent(&recent, args.older_than);
        if chosen.is_empty() {
            println!("Nothing was deleted.");
            return Ok(true);
        }
        return Ok(delete(&chosen));
    }

    for a in &list {
        println!(
            "{:>10}  {:>4} days  {:<12}  {}",
            human(a.size),
            a.idle_days,
            a.kind.label(),
            a.path.display()
        );
    }
    let total: u64 = list.iter().map(|a| a.size).sum();
    println!("\nTotal: {} in {}.", human(total), folders(list.len()));
    note_recent(&recent, args.older_than);

    let mut kinds: Vec<_> = list.iter().map(|a| a.kind).collect();
    kinds.sort_by_key(|k| k.label());
    kinds.dedup();
    println!("\nIf you delete them:");
    for k in kinds {
        println!("  {}: {}", k.label(), k.how_to_restore());
    }

    if !args.delete {
        println!("\nDRY RUN: nothing was deleted. Add --delete to delete.");
        return Ok(true);
    }

    print!("\nType \"delete\" to delete every folder above: ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    if answer.trim() != "delete" {
        println!("Cancelled.");
        return Ok(true);
    }

    Ok(delete(&list))
}

/// Supaya folder yang tersaring batas umur tidak terlihat seperti tidak ada.
fn note_recent(recent: &[Artifact], days: u64) {
    if recent.is_empty() {
        return;
    }
    let size = recent.iter().map(|a| a.size).sum();
    println!(
        "{} ({}) not shown: changed less than {days} days ago. Use --older-than 0 to see everything.",
        folders(recent.len()),
        human(size)
    );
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
                eprintln!("Failed: {}: {e}", a.path.display());
            }
        }
    }
    println!("Done. Space freed: {}.", human(freed));
    ok
}
