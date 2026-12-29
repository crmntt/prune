# Prune

**Find what's taking up space on Windows. Review every path before moving anything to the Recycle Bin.**

**[Download Prune.exe for Windows x64](https://github.com/crmntt/prune/releases/latest/download/Prune.exe)** · [Release notes and SHA-256 checksum](https://github.com/crmntt/prune/releases/latest)

Double-click the downloaded file and choose a folder or drive. No installer or Rust toolchain is required. Prune uses the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). This build is unsigned, so Windows may show a publisher warning.

Prune combines a folder-size tree, instant search across a completed scan, and a Git-style cleanup diff. Scan one folder or drive, build a selection across directories, and see how the total would change. Written in Rust with a WebView2 interface.

![Prune showing nested folders, storage usage by file type and two items selected for cleanup](preview.png)

[Explore your files](#explore-your-files) · [Review a cleanup](#review-a-cleanup) · [Keyboard shortcuts](#keyboard-shortcuts) · [Build from source](#build-from-source)

## Build from source

On Windows, install the [Rust MSVC toolchain](https://rustup.rs/), the **Desktop development with C++** workload with a Windows SDK from [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), and the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). If you already have the runtime, you can use it as is.

```powershell
git clone https://github.com/crmntt/prune.git
cd prune
cargo build --release --locked
.\target\release\prune.exe
```

The executable embeds the interface and icon. You can copy it out of the build directory. No Node.js installation or local server is needed.

## Explore your files

1. **Choose a location.** Click a drive or shortcut, or use **Scan folder**. Scanning starts only after you choose a location.
2. **Follow the largest branches.** Folder sizes include nested files. Expand with the chevron, click a name to enter a folder, or hover over a child to highlight its parent and see the path.
3. **Search the entire scan.** Try `.zip`, `invoice .pdf` or `Downloads/2025`. All terms must match. A slash searches the path. Use **All items → Files ≥ 100 MB** to find large files, then sort by size or modification date.

### Make room for deep trees

Press **Ctrl+B** to hide the cleanup panel. Its button keeps a count of selected items. Drag the divider after **Name** to give the tree more room, or drag any other divider to adjust adjacent columns. Double-click a divider to reset all widths.

![A wider folder tree with the cleanup panel collapsed and the selected count still visible](wide.png)

The tree scrolls sideways as you expand deeper levels. Checkboxes and numeric columns stay in place. Prune remembers column widths and panel visibility in `%LOCALAPPDATA%\Prune\layout.json`. The scan index and cleanup selection stay in memory and disappear when you exit.

## Review a cleanup

Check files and folders anywhere in the scan. Selecting a folder replaces selections inside it, so sizes are counted once. To keep a child, uncheck its parent and select only the items you want to move.

**Review changes** lists the paths inside selected folders, including items outside the current search or page. **Copy summary** copies the selected top-level paths and totals. Choose **Move to Recycle Bin** and confirm the list to proceed.

![Cleanup review showing a ZIP file and a folder with three files, with the before and after totals](cleanup-diff.png)

- **Recovery.** Open the Windows Recycle Bin, select the items and choose **Restore**. Prune uses the Windows Shell [RecycleItem](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itransfersource-recycleitem) operation. It never empties the bin or falls back to permanent deletion.
- **Scope.** Recycling is limited to local fixed drives. Scans skip reparse points such as junctions and some cloud placeholders. Inaccessible items and skipped links are reported in the status bar. A folder with skipped contents cannot be recycled as a whole.
- **Changes during a scan.** The index is a snapshot. Prune rechecks paths, directory contents and metadata before each move. It does not lock files. Avoid editing a selection during cleanup. If an item cannot be verified or moved, it stays selected with an explanation.
- **Space estimates.** Sizes are logical bytes in decimal units. The preview subtracts the selection from the scanned total. Items in the bin still take up disk space. Hard links, compression and sparse files can also affect how much space you recover.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+B | Hide or show the cleanup diff |
| Ctrl+K or Ctrl+F | Focus search |
| Esc | Clear the search and filter or dismiss a dialog |
| Alt+Left / Right / Up | Go back, forward or to the parent |
| F5 | Rescan the current location |
| Left / Right on a focused divider | Resize by 8 pixels, or 32 with Shift |
| Home on a focused divider | Reset column widths |

## Development

```powershell
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
cargo run --release --locked --features smoke
cargo run --release --locked --features smoke -- --compact
```

The hidden WebView tests scan disposable directories under `target` and check resizing, panel visibility, tree navigation and review. The screenshots above use a test directory with its local path anonymized.

The optional `--recycle-test` mode and the ignored `recycle_disposable` test move newly created test items into the **actual Windows Recycle Bin**. Rebuild without the `smoke` feature for the interactive app.
