; Tauri's English installer text, from @tauri-apps/cli 2.12.6, with the lines
; in the second group changed. When the Tauri CLI is updated, compare this
; file with the CLI's own languages/English.nsh, copy any new or changed line
; into the first group, then write the new version above:
; tests/installer_text.rs checks it against package-lock.json.

; Tauri's lines, unchanged.
LangString addOrReinstall ${LANG_ENGLISH} "Add/Reinstall components"
LangString alreadyInstalled ${LANG_ENGLISH} "Already Installed"
LangString alreadyInstalledLong ${LANG_ENGLISH} "${PRODUCTNAME} ${VERSION} is already installed. Select the operation you want to perform and click Next to continue."
LangString appRunning ${LANG_ENGLISH} "{{product_name}} is running! Please close it first then try again."
LangString appRunningOkKill ${LANG_ENGLISH} "{{product_name}} is running!$\nClick OK to kill it"
LangString chooseHowToInstall ${LANG_ENGLISH} "Choose how you want to install ${PRODUCTNAME}."
LangString chooseMaintenanceOption ${LANG_ENGLISH} "Choose the maintenance option to perform."
LangString createDesktop ${LANG_ENGLISH} "Create desktop shortcut"
LangString dontUninstallDowngrade ${LANG_ENGLISH} "Do not uninstall (Downgrading without uninstall is disabled for this installer)"
LangString failedToKillApp ${LANG_ENGLISH} "Failed to kill {{product_name}}. Please close it first then try again"
LangString installingWebview2 ${LANG_ENGLISH} "Installing WebView2..."
LangString noPermissionToCloseApp ${LANG_ENGLISH} "Insufficient permissions to close {{product_name}}, please close it and try again"
LangString older ${LANG_ENGLISH} "older"
LangString silentDowngrades ${LANG_ENGLISH} "Downgrades are disabled for this installer, can't proceed with the silent installer, please use the graphical interface installer instead.$\n"
LangString unableToUninstall ${LANG_ENGLISH} "Unable to uninstall!"
LangString uninstallApp ${LANG_ENGLISH} "Uninstall ${PRODUCTNAME}"
LangString unknown ${LANG_ENGLISH} "unknown"
LangString webview2AbortError ${LANG_ENGLISH} "Failed to install WebView2! The app can't run without it. Try restarting the installer."
LangString webview2DownloadError ${LANG_ENGLISH} "Error: Downloading WebView2 Failed - $0"
LangString webview2DownloadSuccess ${LANG_ENGLISH} "WebView2 bootstrapper downloaded successfully"
LangString webview2Downloading ${LANG_ENGLISH} "Downloading WebView2 bootstrapper..."
LangString webview2InstallError ${LANG_ENGLISH} "Error: Installing WebView2 failed with exit code $1"
LangString webview2InstallSuccess ${LANG_ENGLISH} "WebView2 installed successfully"

; Changed for Catchword. Run by hand over another version, newer or older,
; the installer offers two choices, and the first, already selected,
; uninstalls first. An uninstall deletes the index (hooks.nsh), so the page
; says what each choice keeps. It has room for three lines of text and one
; line per choice.
LangString olderOrUnknownVersionInstalled ${LANG_ENGLISH} "An $R4 version of ${PRODUCTNAME} is installed. Installing over it keeps your settings and index. Uninstalling it first deletes the index, and reading your files again can take hours."
LangString newerVersionInstalled ${LANG_ENGLISH} "A newer version of ${PRODUCTNAME} is installed. Installing this older one over it keeps your settings and index. Uninstalling it first deletes the index, and reading your files again can take hours."
LangString uninstallBeforeInstalling ${LANG_ENGLISH} "Uninstall first, which deletes the index"
LangString dontUninstall ${LANG_ENGLISH} "Install over it, keeping the settings and index (recommended)"
; The uninstall page's box: the index is always deleted.
LangString deleteAppData ${LANG_ENGLISH} "Also delete your settings (the index is always deleted)"
