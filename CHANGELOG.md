# Changelog

This project follows [Keep a Changelog](https://keepachangelog.com/) and Semantic Versioning.

## 0.1.0 - 2026-11-29

The first release, for testing. Few people have tried it yet, so expect rough edges, and please report what goes wrong. It never changes, moves or deletes your files, whatever happens.

### Added

- A desktop app for Windows, and a command-line tool, that index text, Markdown and PDF files and search them by their words and by their meaning, across languages. Nothing leaves the computer.
- Search: results grouped by file, with the passage, its page or lines, how it was found and when the file last changed. Quoted phrases. Filters by folder, kind of file and date. A preview, with Open, Show in folder, Copy passage and Copy path. Results by words appear first when the full search is slow.
- Indexing in two stages, words first and then meaning. It can be paused and resumed, carries on after an interruption, and pauses by itself on low disk space and on battery.
- Library: folders and their state, progress with time left, and every file that was not indexed, with the reason and a way to try again.
- Settings: what to leave out, resource use, file limits, appearance, moving the index to another folder, checking, rebuilding and deleting it, and a diagnostics report to read before saving.
- PDFs are read in a separate process with time and memory limits. On Windows it runs at low integrity, so it cannot change your files, your settings or other programs. Damaged and hostile files end as a reason, never as a crash of the app.
- When a file is deleted or changed, or its folder removed, nothing of its old content can be read back from the index file.
- After 10 minutes without use, the meaning model is unloaded to give back memory; the next search loads it again.
- Search by meaning is ready within about 1.3 seconds of start: the model and its word list load at the same time, each still checked first.
- Large libraries become searchable by meaning about 30% faster: when many passages wait, several copies of the model work side by side within the same share of the processor, and are let go when they finish. Searches never wait for them.
- Searches stay quick on slower laptops: with a quarter of a million passages, combined results take about a fifth of a second there. The index is read through a memory map in its usual place, and only the matches that are shown get a snippet.
- A damaged index is rebuilt by itself; after two unexpected closes in a row, indexing waits (safe mode).
- Full keyboard use, screen-reader announcements, WCAG AA colour contrast, and support for Windows contrast themes and reduced motion.
- A per-user installer, on GitHub. It needs no administrator rights.
- Updates for the version from GitHub, only if you agree: Catchword asks at first launch, and Settings can change your answer. Then, once a day, it asks GitHub whether a newer version exists. An update installs only after it is checked against Catchword's signature, and never an older version.
- Documentation: a user guide, what leaves your computer and how to check it, an architecture overview, a guide to adding a file format, and the release process.

### Known limits

- **Windows warns before installing.** The installer is not signed with a certificate yet, so Windows may say "Windows protected your PC". Choose **More info**, then **Run anyway**.
- **Scanned documents are not read.** They need text recognition, planned for version 0.3. They are listed in Library, with the reason.
- **Word, Excel and other Office files are not read yet.** They are planned for version 0.2.
- **Making a large library searchable by meaning is slow.** It takes a few hours on a recent laptop, and may take a night on one from about 2020. Searching by words works within minutes.
- **Windows 11 only, so far.** Windows 10 should work, but has not been tested.
- **Not in the Microsoft Store yet.** The Store version, which Windows updates and which makes no network requests at all, comes later.
