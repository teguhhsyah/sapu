# sapu

Mencari folder hasil build di proyek yang lama tidak disentuh, lalu membersihkannya dengan aman.
Ditulis dengan Rust, dikembangkan dan diuji di Windows.

## Pakai

```sh
cargo install --path .

sapu D:\Proyek                    # simulasi: hanya menampilkan
sapu D:\Proyek --older-than 0     # tampilkan semua, berapa pun umurnya
sapu D:\Proyek --delete           # hapus, setelah mengetik "hapus"
```

Bawaannya hanya proyek yang tidak diubah minimal **30 hari**.

## Yang dikenali

| Folder | Syarat |
|---|---|
| `target` | ada `Cargo.toml` di sebelahnya |
| `node_modules` | ada `package.json` di sebelahnya |
| `.venv`, `venv` | ada `pyvenv.cfg` di dalamnya |
| `dist` | ada `package.json` atau `pyproject.toml`, **dan** diabaikan Git |

## Pengaman

- Tanpa `--delete`, tidak ada yang dihapus.
- Folder berisi berkas yang dilacak Git, atau berisi repositori Git lain, dilewati.
- Symlink dan *junction* tidak diikuti.
- `AppData`, `Program Files`, `Windows`, dan folder tersembunyi (kecuali `.venv`) tidak ditelusuri.
- Setiap folder diperiksa ulang tepat sebelum dihapus.

Penghapusan bersifat **permanen**, tidak lewat Recycle Bin. Periksa daftarnya sebelum mengetik `hapus`.

## Keterbatasan

- Umur proyek dihitung dari tanggal ubah berkas, bukan dari kapan terakhir dibuka atau dijalankan.
- Belum ada tampilan interaktif (TUI) untuk memilih folder satu per satu.
- Workspace atau `target-dir` dengan lokasi khusus belum tentu terdeteksi.

## Pengembangan

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```
