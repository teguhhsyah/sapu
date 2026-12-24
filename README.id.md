# sapu

[English](README.md) | **Bahasa Indonesia**

Mencari folder hasil build di proyek yang lama tidak disentuh, lalu membersihkannya dengan aman.
Ditulis dengan Rust, dikembangkan dan diuji di Windows.

> Pesan di dalam program berbahasa **Inggris**. Untuk mengonfirmasi penghapusan, ketik `delete`.

![Tampilan interaktif, dengan data contoh](docs/tui.svg)

*Tampilan `--tui` dengan data contoh.*

## Pasang

Unduh `.zip` dari halaman **Releases**, ekstrak, lalu jalankan `sapu.exe`.
Atau bangun sendiri (butuh Rust): `cargo install --path .`

## Pakai

```sh
sapu D:\Proyek                    # simulasi: hanya menampilkan
sapu D:\Proyek --older-than 0     # tampilkan semua, berapa pun umurnya
sapu D:\Proyek --delete           # hapus semua yang tampil, setelah mengetik "delete"
sapu D:\Proyek --tui              # pilih folder satu per satu
```

Bawaannya hanya proyek yang tidak diubah minimal **30 hari**.

Di tampilan `--tui`: ↑/↓ pindah, spasi mencentang, `a` semua, Enter lanjut ke konfirmasi, `q` keluar.
Awalnya tidak ada yang tercentang.

## Yang dikenali

| Folder | Syarat |
|---|---|
| `target` | ada `Cargo.toml` di sebelahnya |
| `node_modules` | ada `package.json` di sebelahnya |
| `.venv`, `venv` | ada `pyvenv.cfg` di dalamnya |
| `dist` | ada `package.json` atau `pyproject.toml`, **dan** diabaikan Git |

## Pengaman

- Tanpa `--delete` atau `--tui`, tidak ada yang dihapus.
- Folder berisi berkas yang dilacak Git, atau berisi repositori Git lain, dilewati.
- Symlink dan *junction* tidak diikuti.
- `AppData`, `Program Files`, `Windows`, dan folder tersembunyi (kecuali `.venv`) tidak ditelusuri.
- Setiap folder diperiksa ulang tepat sebelum dihapus.

Penghapusan bersifat **permanen**, tidak lewat Recycle Bin. Periksa daftarnya sebelum mengetik `delete`.

## Keterbatasan

- Umur proyek dihitung dari tanggal ubah berkas, bukan dari kapan terakhir dibuka atau dijalankan.
- Workspace atau `target-dir` dengan lokasi khusus belum tentu terdeteksi.

## Pengembangan

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

## Lisensi

[MIT](LICENSE)
