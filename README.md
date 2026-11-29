# Catchword

> **Early test version.** 0.1.0 is the first release, for testing: few people have tried it yet, so expect rough edges. It never changes, moves or deletes your files.

Catchword finds passages in your own documents, by meaning as well as by exact words, and shows you the file and the place. **Your files never leave this computer.** There is no account and no telemetry.

## Install

On Windows 11, download `Catchword_<version>_x64-setup.exe` from the [releases page](https://github.com/drunkenEngineer/catchword/releases) and run it. It installs for you alone, without administrator rights. The installer is not signed with a certificate yet, so Windows may say "Windows protected your PC": choose **More info**, then **Run anyway**. The [user guide](docs/user/guide.md) explains the rest. The Microsoft Store version comes later.

## What works today

A desktop app for Windows, and a command-line tool. Both index text, Markdown and PDF files and search them by their words and by their meaning. The desktop app has a short first launch, Search with a preview and filters, a Library of your folders and of every file that was not read, and Settings. To build it yourself, see CONTRIBUTING. The command-line tool:

```
sh scripts/setup.sh
cargo run -p catchword -- index eval/domain/docs
cargo run -p catchword -- search "tax refund"
cargo run -p catchword -- status
```

`scripts/setup.sh` checks that Rust and Node.js are installed, then downloads PDFium, ONNX Runtime, the embedding model and the evaluation data, about 340 MB in all, and checks each file against a pinned checksum. Finally it builds everything. On Windows, run it from Git Bash. `eval/domain/docs` holds sample letters in English, French and Arabic; point `index` at any folder of your own instead.

- Search combines matches by words and by meaning, and says how each result was found. A query in one language finds passages in another. Words in quotes must appear exactly as written, and a search can keep to one folder, to PDFs or text files, or to files changed in the past week, month or year. File and folder names count too: "plumber invoice" finds `Plumber/invoice-march.pdf`. Each result shows when its file last changed.
- Indexing is in two stages: everything is searchable by words first, then by meaning as passages are embedded on your computer. An interrupted run carries on where it stopped.
- In the desktop app, indexing can be paused and resumed, and runs at low priority in one of three modes: Light (one core), Balanced (half the processor, the default) or Fast. It pauses by itself when less than 1 GB of disk space is free, and while the computer runs on battery. After ten idle minutes the meaning model is released, to give back about 140 MB of memory.
- The index can be moved to a folder you choose, for example on an encrypted drive. Deleted files leave nothing readable in it.
- PDFs are read in a separate worker process with time and memory limits. Results show the page.
- Every file that was not indexed is listed with the reason: a scan with no text, a password, a size limit, or damage. The index remembers it, so the file is not read again until it changes. A file whose reading failed gets a second try, then waits until you ask for a retry (the Library's Try again button, or `catchword index <folder> --retry`).
- Identical copies of a file are stored once.
- The index is checked at every start. A damaged one is rebuilt from your files by itself, and Settings can check it fully or rebuild it on demand. Your folders and settings are kept apart from it, so they survive.
- Moved, changed and deleted files are picked up at the next scan: each time the app starts, with Scan now (F5), or at the next `index` run.
- Files kept only in the cloud (OneDrive and the like) are listed, never opened, so nothing is downloaded. A folder on an unplugged drive is shown as offline, and its files stay searchable.
- Text files are read in whatever encoding they were saved in: UTF-8, UTF-16, or older ones such as Windows-1252 or Windows-1256 (Arabic).
- Hidden and system files are skipped, and links are never followed out of the folder you chose.
- Some names are left out by default: system files, development folders such as `node_modules`, and files that often hold passwords or keys (`*.kdbx`, `*.pem`, `id_rsa*`, `*passwords*` and others). In the desktop app you can change the list and leave out folders; the command-line tool uses the default list.

Meaning search is slow to build: on a 2023 laptop about 20 passages a second, so a few hours for a large library, and perhaps a night on a laptop from about 2020. Search quality is measured on 2,544 judged queries in English, German, French and Arabic; see `eval/` and `docs/benchmarks/`.

## What comes next

1. The Microsoft Store package. It builds (`docs/packaging.md`), but is not published yet.
2. Word, Excel and other Office files (version 0.2).
3. Scanned documents, with text recognition (version 0.3). Until then they are listed as skipped, not searched.

## Privacy

The engine contains no network code, and a check in CI enforces that. The only network request Catchword can make is a daily check for new versions, in the download from GitHub, and only if you agree at first launch; updates are verified against Catchword's signature before they install. The Microsoft Store version makes none. [What leaves your computer](docs/user/network.md) gives the details, and how to check them yourself with the Windows firewall.

The [user guide](docs/user/guide.md) explains how to use the app (a draft).

The desktop app keeps small local logs (at most about 3 MB). They never hold document text, searches or file names; file names are recorded only while you turn on detailed logs in Settings. If the app crashes, it writes a crash report beside the logs; nothing is sent. To report a problem, Settings makes a diagnostics report that you read before saving, and share only if you choose to.

## Help test it

A tester sign-up form will be linked here. We are looking for people with large document folders, on Windows, including scans and non-English files. Meanwhile, report what goes wrong as a [GitHub issue](https://github.com/drunkenEngineer/catchword/issues). Settings can prepare a diagnostics report to attach, which you read before saving.

## Contributing, security, licence

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md). Catchword is licensed under [Apache-2.0](LICENSE).
