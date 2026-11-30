//! The GitHub installer's English text (`nsis/English.nsh`, REL-2). It is a
//! copy of the Tauri CLI's, so it must follow the CLI in use; and run by hand
//! over another version, the installer's choices must say that uninstalling
//! first deletes the index (PRIV-7, `nsis/hooks.nsh`).

use std::collections::BTreeMap;
use std::path::Path;

fn read(file: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// The strings in `nsis/English.nsh`, by name, each defined once.
fn strings() -> BTreeMap<String, String> {
    let mut strings = BTreeMap::new();
    for line in read("nsis/English.nsh").lines() {
        if line.trim().is_empty() || line.starts_with(';') {
            continue;
        }
        let text = line
            .strip_prefix("LangString ")
            .and_then(|rest| rest.split_once(" ${LANG_ENGLISH} \""))
            .and_then(|(name, text)| Some((name, text.strip_suffix('"')?)))
            .filter(|(_, text)| !text.contains('"'));
        let (name, text) = text.unwrap_or_else(|| panic!("not one LangString: {line}"));
        let twice = strings.insert(name.to_string(), text.to_string());
        assert!(twice.is_none(), "{name} is defined twice");
    }
    strings
}

/// The names in `languages/English.nsh` of the Tauri CLI named in the file.
/// Tauri's installer shows an empty message for a name left out.
const TAURI_NAMES: [&str; 28] = [
    "addOrReinstall",
    "alreadyInstalled",
    "alreadyInstalledLong",
    "appRunning",
    "appRunningOkKill",
    "chooseHowToInstall",
    "chooseMaintenanceOption",
    "createDesktop",
    "deleteAppData",
    "dontUninstall",
    "dontUninstallDowngrade",
    "failedToKillApp",
    "installingWebview2",
    "newerVersionInstalled",
    "noPermissionToCloseApp",
    "older",
    "olderOrUnknownVersionInstalled",
    "silentDowngrades",
    "unableToUninstall",
    "uninstallApp",
    "uninstallBeforeInstalling",
    "unknown",
    "webview2AbortError",
    "webview2DownloadError",
    "webview2DownloadSuccess",
    "webview2Downloading",
    "webview2InstallError",
    "webview2InstallSuccess",
];

#[test]
fn the_text_is_copied_from_the_tauri_cli_in_use() {
    let lock: serde_json::Value = serde_json::from_str(&read("../ui/package-lock.json")).unwrap();
    let cli = lock["packages"]["node_modules/@tauri-apps/cli"]["version"]
        .as_str()
        .unwrap();
    assert!(
        read("nsis/English.nsh").contains(&format!("from @tauri-apps/cli {cli},")),
        "The Tauri CLI is now {cli}. Compare nsis/English.nsh with the CLI's \
         languages/English.nsh, copy any new or changed line, update the names \
         in this test, then write {cli} in the file's first line."
    );
}

#[test]
fn every_string_of_tauris_installer_is_defined() {
    let names: Vec<_> = strings().into_keys().collect();
    let mut expected = TAURI_NAMES.to_vec();
    expected.sort_unstable();
    assert_eq!(names, expected);
}

#[test]
fn the_reinstall_page_says_what_each_choice_keeps() {
    let strings = strings();
    let uninstall_first = &strings["uninstallBeforeInstalling"];
    let install_over = &strings["dontUninstall"];
    assert!(
        uninstall_first.contains("deletes the index"),
        "{uninstall_first}"
    );
    assert!(
        install_over.contains("keeping the settings and index (recommended)"),
        "{install_over}"
    );
    for page in ["olderOrUnknownVersionInstalled", "newerVersionInstalled"] {
        let text = &strings[page];
        assert!(text.contains("keeps your settings and index"), "{text}");
        assert!(text.contains("first deletes the index"), "{text}");
    }
    assert!(strings["deleteAppData"].contains("the index is always deleted"));
}

#[test]
fn the_reinstall_page_text_fits() {
    // The page has room for three lines of text, and one line per choice.
    // Measured in the 8 pt dialog fonts on 30 November 2026: 193 characters
    // take three lines, and a 61-character choice uses 83% of its width.
    let strings = strings();
    let shown = |name: &str| {
        strings[name]
            .replace("${PRODUCTNAME}", "Catchword")
            .replace("$R4", "unknown")
    };
    for page in ["olderOrUnknownVersionInstalled", "newerVersionInstalled"] {
        assert!(shown(page).len() <= 195, "{page}: {}", shown(page));
    }
    for choice in ["uninstallBeforeInstalling", "dontUninstall"] {
        assert!(shown(choice).len() <= 64, "{choice}: {}", shown(choice));
    }
}
