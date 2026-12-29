use std::path::Path;
use windows::{
    Win32::{System::Com::*, UI::Shell::*},
    core::HSTRING,
};

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

fn recycle(path: &Path) -> Result<(), String> {
    // All shell interfaces are created, used and dropped on this worker.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        let _guard = Apartment;
        let bin: IShellItem =
            SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None)
                .map_err(|e| format!("Recycle Bin unavailable. {e}"))?;
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path.as_os_str()), None)
            .map_err(|e| format!("Cannot open item. {e}"))?;
        let folder = item
            .GetParent()
            .map_err(|e| format!("Cannot open parent. {e}"))?;
        let source: ITransferSource = folder
            .BindToHandler(None, &BHID_Transfer)
            .map_err(|e| format!("Cannot recycle from this location. {e}"))?;
        let _receipt = source
            .RecycleItem(&item, &bin, TSF_NORMAL.0 as u32)
            .map_err(|e| format!("Windows could not confirm recycling. {e}"))?;
    }
    match path.try_exists() {
        Ok(false) => Ok(()),
        _ => Err("Cannot confirm removal from the original location.".into()),
    }
}

#[test]
#[ignore = "Moves only new disposable test fixtures into the Windows Recycle Bin"]
fn recycle_disposable() {
    use std::fs;
    let root = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("bin-test-{}", std::process::id()));
    assert!(
        root.is_absolute()
            && root.starts_with(Path::new(env!("CARGO_MANIFEST_DIR")).join("target"))
    );
    fs::create_dir(&root).unwrap();
    let file = root.join("Prune test file.txt");
    fs::write(&file, "Disposable Prune test fixture").unwrap();
    recycle(&file).unwrap();
    assert!(!file.exists());
    fs::write(root.join("nested.txt"), "Disposable").unwrap();
    recycle(&root).unwrap();
    assert!(!root.exists());
    println!("Recycled test file and folder {}", root.display());
}
use crate::index::{Entry, Id, Index};
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    os::windows::fs::MetadataExt,
    path::{Component, Prefix},
};
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;

const CHANGED: &str = "Contents changed since the scan. Rescan and review again.";

fn matches_entry(e: &Entry, m: &fs::Metadata) -> bool {
    m.file_attributes() & 0x400 == 0
        && e.dir == m.is_dir()
        && e.created == m.creation_time()
        && (e.dir || (m.is_file() && e.size == m.len() && e.written == m.last_write_time()))
}

// Re-enumerate directories instead of relying on the folder timestamp.
// Names and metadata must match in both directions, including hidden files.
fn check_tree(idx: &Index, id: Id, path: &Path) -> Result<(), String> {
    let read_error = |e: std::io::Error| format!("Cannot verify all contents. {e}");
    let mut stack = vec![(id, path.to_owned())];
    while let Some((parent, dir)) = stack.pop() {
        let mut expected = HashMap::new();
        let mut i = parent + 1;
        while i < idx.entries[parent].end {
            let e = &idx.entries[i];
            expected.insert(e.name.as_str(), i);
            i = e.end;
        }
        for entry in fs::read_dir(dir).map_err(read_error)? {
            let entry = entry.map_err(read_error)?;
            let name = entry.file_name();
            let Some(child) = name.to_str().and_then(|name| expected.remove(name)) else {
                return Err(CHANGED.into());
            };
            let e = &idx.entries[child];
            if !matches_entry(e, &entry.metadata().map_err(read_error)?) {
                return Err(CHANGED.into());
            }
            if e.dir {
                stack.push((child, entry.path()))
            }
        }
        if !expected.is_empty() {
            return Err(CHANGED.into());
        }
    }
    Ok(())
}

fn validate(idx: &Index, id: Id, path: &Path) -> Result<(), String> {
    let e = &idx.entries[id];
    if e.incomplete {
        return Err(
            "Folder includes skipped or unreadable entries. Select individual accessible items."
                .into(),
        );
    }
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return Err("Expected an absolute local path.".into());
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return Err("Only local drive paths are supported.".into());
    };
    let drive = [letter as u16, 58, 92, 0];
    if !path.is_absolute() || unsafe { GetDriveTypeW(drive.as_ptr()) } != 3 {
        return Err("Recycling is limited to local fixed drives.".into());
    }
    for part in path.components() {
        if let Component::Normal(os) = part {
            let name = os.to_str().ok_or(CHANGED)?;
            if name.eq_ignore_ascii_case("$Recycle.Bin")
                || name.ends_with(['.', ' '])
                || name.contains(':')
            {
                return Err("Unsupported Windows path.".into());
            }
        } else if matches!(part, Component::ParentDir | Component::CurDir) {
            return Err("Unsupported relative path.".into());
        }
    }
    // Check every ancestor from the drive down, including those above the scan root.
    let mut parents = path.ancestors().skip(1).collect::<Vec<_>>();
    let mut ancestor = idx.entries[id].parent;
    let mut known = vec![];
    loop {
        known.push(ancestor);
        if ancestor == 0 {
            break;
        }
        ancestor = idx.entries[ancestor].parent;
    }
    while let Some(parent) = parents.pop() {
        let m = parent.symlink_metadata().map_err(|e| e.to_string())?;
        if !m.is_dir() || m.file_attributes() & 0x400 != 0 {
            return Err("A parent folder is a link or reparse point.".into());
        }
        if let Some(&j) = known.get(parents.len())
            && idx.entries[j].created != m.creation_time()
        {
            return Err(CHANGED.into());
        }
    }
    if !matches_entry(e, &path.symlink_metadata().map_err(|err| err.to_string())?) {
        return Err(CHANGED.into());
    }
    if e.dir {
        check_tree(idx, id, path)?
    }
    Ok(())
}

// Compact the original snapshot after successful moves. Failed items stay
// selected, and an unreviewed replacement at the same path is never staged.
fn remove_moved(idx: &mut Index, moved: &BTreeSet<Id>) {
    if moved.is_empty() {
        return;
    }
    let mut removed = vec![0usize; idx.entries.len() + 1];
    let mut end = 0;
    for (i, e) in idx.entries.iter().enumerate() {
        if moved.contains(&i) {
            end = e.end
        }
        removed[i + 1] = removed[i] + usize::from(i < end);
    }
    idx.staged = idx
        .staged
        .difference(moved)
        .map(|&id| id - removed[id])
        .collect();
    let mut i = 0;
    idx.entries.retain_mut(|e| {
        let keep = removed[i] == removed[i + 1];
        i += 1;
        if keep {
            e.parent -= removed[e.parent];
            e.end -= removed[e.end];
            if e.dir {
                e.size = 0;
                e.files = 0
            }
        }
        keep
    });
    for i in (1..idx.entries.len()).rev() {
        let e = &idx.entries[i];
        let (p, size, files) = (e.parent, e.size, e.files);
        idx.entries[p].size += size;
        idx.entries[p].files += files;
    }
}

pub fn apply(idx: &mut Index, mut progress: impl FnMut(usize, usize)) -> Value {
    apply_with(idx, recycle, &mut progress)
}
fn apply_with(
    idx: &mut Index,
    mut send: impl FnMut(&Path) -> Result<(), String>,
    mut progress: impl FnMut(usize, usize),
) -> Value {
    if idx.staged.is_empty() || idx.staged.contains(&0) {
        return json!({"error":"Select real files or folders and review them first."});
    }
    let mut moved = BTreeSet::new();
    let mut failed = vec![];
    let mut bytes = 0u64;
    for (n, &id) in idx.staged.iter().enumerate() {
        progress(n + 1, idx.staged.len());
        let path = idx.path(id);
        match validate(idx, id, &path).and_then(|_| send(&path)) {
            Ok(()) => {
                moved.insert(id);
                bytes += idx.entries[id].size;
            }
            Err(reason) => failed.push(json!({"path":path,"reason":reason})),
        }
    }
    remove_moved(idx, &moved);
    json!({"moved":moved.len(),"bytes":bytes,"failed":failed})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::{DisplayCache, View};
    use std::path::PathBuf;

    fn fixture(name: &str) -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!(
                "guard-{name}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        fs::create_dir(&root).unwrap();
        root
    }
    #[test]
    fn empty_selections_and_scan_roots_cannot_move() {
        let mut sample = Index::default();
        let refuse = |_: &Path| panic!("Shell call unexpected");
        assert!(apply_with(&mut sample, refuse, |_, _| {})["error"].is_string());
        sample.staged.insert(0);
        assert!(apply_with(&mut sample, refuse, |_, _| {})["error"].is_string());
    }
    #[test]
    fn changed_files_new_descendants_and_skipped_contents_block_recycling() {
        let root = fixture("changed");
        let nested = root.join("folder").join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir(root.join("other")).unwrap();
        fs::create_dir(root.join("other").join("$Recycle.Bin")).unwrap();
        fs::write(root.join("changed.txt"), b"before").unwrap();
        let mut idx = Index::scan(&root, |_, _| true).unwrap();
        for id in 1..idx.entries.len() {
            if idx.entries[id].parent == 0 {
                idx.toggle(id)
            }
        }
        fs::write(root.join("changed.txt"), b"now longer").unwrap();
        fs::write(nested.join("unreviewed.txt"), b"new").unwrap();
        let report = apply_with(&mut idx, |_| panic!("Unexpected shell call"), |_, _| {});
        assert_eq!(report["moved"], 0);
        assert_eq!(report["failed"].as_array().unwrap().len(), 3);
        assert_eq!(idx.staged.len(), 3);
    }
    #[test]
    fn partial_move_retains_failures_and_recomputes_nested_totals() {
        let root = fixture("partial");
        let dir = root.join("sub");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("keep.txt"), b"keep").unwrap();
        fs::write(dir.join("moved.txt"), b"move").unwrap();
        fs::write(dir.join("busy.txt"), b"locked").unwrap();
        let folder = root.join("archive");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("subfile"), b"five!").unwrap();
        let mut idx = Index::scan(&root, |_, _| true).unwrap();
        for i in 1..idx.entries.len() {
            if matches!(
                idx.entries[i].name.as_str(),
                "archive" | "moved.txt" | "busy.txt"
            ) {
                idx.toggle(i)
            }
        }
        let report = apply_with(
            &mut idx,
            |p| {
                if p.ends_with("busy.txt") {
                    Err("busy".into())
                } else {
                    Ok(())
                }
            },
            |_, _| {},
        );
        assert_eq!(report["moved"], 2);
        assert_eq!(report["bytes"], 9);
        assert_eq!(report["failed"][0]["reason"], "busy");
        let display = idx.display(
            &View {
                review: true,
                ..Default::default()
            },
            &mut DisplayCache::default(),
        );
        assert_eq!(display["size"], 10);
        assert_eq!(display["files"], 2);
        assert_eq!(display["folders"], 1);
        assert_eq!(display["rows"][0]["size"], 10);
        assert_eq!(display["diff"]["lines"][0]["path"], r"sub\busy.txt");
        assert_eq!(display["diff"]["bytes"], 6);
    }
}
