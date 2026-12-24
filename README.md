# sapu

**English** | [Bahasa Indonesia](README.id.md)

Find build folders in projects you have not touched for a while, and clean them up carefully.
Written in Rust, developed and tested on Windows.

> The program's messages and `--help` text are currently in **Indonesian**.
> To confirm a deletion you type `hapus` ("delete").

## Install

Download the `.zip` from the **Releases** page, extract it, and run `sapu.exe`.
Or build it yourself (needs Rust): `cargo install --path .`

## Usage

```sh
sapu D:\Projects                    # dry run: only lists
sapu D:\Projects --older-than 0     # list everything, regardless of age
sapu D:\Projects --delete           # delete everything listed, after typing "hapus"
sapu D:\Projects --tui              # pick folders one by one
```

By default only projects unchanged for at least **30 days** are shown.

In `--tui`: Up/Down to move, Space to check, `a` for all, Enter to confirm, `q` to quit.
Nothing is checked at the start.

## What it recognizes

| Folder | Required |
|---|---|
| `target` | a `Cargo.toml` next to it |
| `node_modules` | a `package.json` next to it |
| `.venv`, `venv` | a `pyvenv.cfg` inside it |
| `dist` | a `package.json` or `pyproject.toml`, **and** ignored by Git |

## Safety

- Without `--delete` or `--tui`, nothing is removed.
- Folders containing Git-tracked files or a nested Git repository are skipped.
- Symlinks and junctions are not followed.
- `AppData`, `Program Files`, `Windows` and hidden folders (except `.venv`) are not searched.
- Every folder is checked again right before it is removed.

Deletion is **permanent**; it does not go to the Recycle Bin. Read the list before confirming.

## Limitations

- Project age comes from file modification times, not from when you last opened or ran it.
- Workspaces or a custom `target-dir` may not be detected.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

## License

[MIT](LICENSE)
