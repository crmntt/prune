use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashSet},
    fs, io,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    time::{Instant, UNIX_EPOCH},
};

pub type Id = usize;
pub const PAGE: usize = 200;

pub struct Entry {
    pub name: String,
    pub parent: Id,
    pub size: u64,
    pub modified: u64,
    pub created: u64,
    pub written: u64,
    pub incomplete: bool,
    pub dir: bool,
    pub files: usize,
    // Entries are stored in preorder. end is exclusive, so a whole subtree
    // (including an empty directory) can be selected with one range.
    pub end: Id,
}

#[derive(Default)]
pub struct Index {
    pub entries: Vec<Entry>,
    pub errors: usize,
    pub links: usize,
    pub issues: Vec<String>,
    pub staged: BTreeSet<Id>,
}

#[derive(Deserialize, Default, Clone, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct View {
    pub folder: Id,
    pub expanded: HashSet<Id>,
    pub query: String,
    pub sort: String,
    pub asc: bool,
    pub filter: String,
    pub page: usize,
    pub diff_page: usize,
    pub review: bool,
}
// The scan is immutable. Pagination and staging reuse the previous sort and
// category totals, which can otherwise dominate interactions on a large disk.
#[derive(Default)]
pub struct DisplayCache {
    key: Option<View>,
    rows: Vec<(Id, usize)>,
    last_siblings: HashSet<Id>,
    groups: Option<(Id, [u64; 7])>,
}
fn category(name: &str) -> usize {
    match name
        .rsplit_once('.')
        .map(|s| s.1)
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "mp4" | "avi" | "mkv" | "mov" | "webm" | "wmv" | "m4v" | "mxf" => 0,
        "zip" | "rar" | "7z" | "tar" | "gz" | "iso" | "bz2" | "xz" => 1,
        "png" | "jpeg" | "jpg" | "heic" | "webp" | "dng" | "raw" | "gif" | "svg" | "psd"
        | "tiff" => 2,
        "exe" | "dll" | "msi" | "msix" | "appx" | "sys" => 3,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "md" | "txt" | "csv" | "ppt" | "pptx" => 4,
        "wav" | "flac" | "mp3" | "ogg" | "m4a" | "aac" => 5,
        _ => 6,
    }
}
fn modified(m: &fs::Metadata) -> u64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}
impl Index {
    pub fn add(&mut self, parent: Id, name: String, dir: bool, size: u64, modified: u64) -> Id {
        let id = self.entries.len();
        self.entries.push(Entry {
            name,
            parent,
            dir,
            size,
            modified,
            created: 0,
            written: 0,
            incomplete: false,
            files: usize::from(!dir),
            end: id + 1,
        });
        id
    }
    pub fn finish(&mut self, id: Id) {
        let end = self.entries.len();
        let mut files = 0;
        let mut size = 0;
        let mut child = id + 1;
        let mut incomplete = self.entries[id].incomplete;
        while child < end {
            let e = &self.entries[child];
            incomplete |= e.incomplete;
            files += e.files;
            size += e.size;
            child = e.end;
        }
        let e = &mut self.entries[id];
        e.incomplete = incomplete;
        e.files = files;
        e.end = end;
        e.size = size;
    }
    pub fn scan(path: &Path, mut progress: impl FnMut(usize, usize) -> bool) -> io::Result<Self> {
        let meta = path.metadata()?;
        let mut idx = Self::default();
        let root = idx.add(
            0,
            path.to_str().ok_or(io::ErrorKind::InvalidInput)?.to_owned(),
            true,
            0,
            modified(&meta),
        );
        idx.entries[root].created = meta.creation_time();
        let mut stack = vec![(root, fs::read_dir(path)?)];
        let mut last = Instant::now();
        let mut files = 0;
        while let Some((id, iter)) = stack.last_mut() {
            if last.elapsed().as_millis() >= 100 {
                if !progress(files, idx.entries.len() - files) {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                last = Instant::now();
            }
            let parent = *id;
            let Some(item) = iter.next() else {
                idx.finish(parent);
                stack.pop();
                continue;
            };
            let (item, m) = match item.and_then(|d| d.metadata().map(|m| (d, m))) {
                Ok(pair) => pair,
                Err(err) => {
                    idx.entries[parent].incomplete = true;
                    idx.issue(idx.path(parent), err);
                    continue;
                }
            };
            // Avoid following junctions, directory symlinks or cloud placeholders.
            if m.file_attributes() & 0x400 != 0 {
                idx.entries[parent].incomplete = true;
                idx.links += 1;
                continue;
            }
            let Ok(name) = item.file_name().into_string() else {
                idx.entries[parent].incomplete = true;
                idx.issue(idx.path(parent), io::ErrorKind::InvalidData.into());
                continue;
            };
            if name.eq_ignore_ascii_case("$Recycle.Bin") {
                idx.entries[parent].incomplete = true;
                continue;
            }
            let dir = m.is_dir();
            let child = idx.add(parent, name, dir, m.len(), modified(&m));
            idx.entries[child].created = m.creation_time();
            idx.entries[child].written = m.last_write_time();
            if dir {
                match fs::read_dir(item.path()) {
                    Ok(children) => stack.push((child, children)),
                    Err(err) => {
                        idx.entries[parent].incomplete = true;
                        idx.issue(item.path(), err);
                        idx.entries.pop();
                    }
                }
            } else {
                files += 1
            }
        }
        Ok(idx)
    }
    fn issue(&mut self, path: PathBuf, err: io::Error) {
        self.errors += 1;
        if self.issues.len() < 10 {
            self.issues.push(format!("{} — {err}", path.display()))
        }
    }
    pub fn path(&self, mut id: Id) -> PathBuf {
        let mut parts = vec![];
        loop {
            let e = &self.entries[id];
            parts.push(&e.name);
            if id == 0 {
                break;
            }
            id = e.parent;
        }
        parts.into_iter().rev().collect()
    }
    fn covering(&self, id: Id) -> Option<Id> {
        self.staged
            .range(..=id)
            .next_back()
            .copied()
            .filter(|&i| self.entries[i].end > id)
    }
    pub fn toggle(&mut self, id: Id) {
        if id == 0 || id >= self.entries.len() {
            return;
        }
        if let Some(existing) = self.covering(id) {
            if existing == id {
                self.staged.remove(&id);
            }
            return;
        }
        let end = self.entries[id].end;
        while let Some(&i) = self.staged.range(id..end).next() {
            self.staged.remove(&i);
        }
        self.staged.insert(id);
    }
    fn row(&self, id: Id) -> Value {
        let e = &self.entries[id];
        json!({"id":id,"name":e.name,"size":e.size,"dir":e.dir,"files":e.files,
            "children":e.end>id+1,"modified":e.modified,"category":category(&e.name),
            "parent":e.parent,"checked":self.covering(id),
            "partial":self.staged.range(id+1..e.end).next().is_some()})
    }
    fn sort(&self, ids: &mut [Id], v: &View) {
        if v.sort == "name" {
            ids.sort_by_cached_key(|&id| self.entries[id].name.to_lowercase());
            if !v.asc {
                ids.reverse()
            }
            return;
        }
        ids.sort_unstable_by(|&a, &b| {
            let x = &self.entries[a];
            let y = &self.entries[b];
            let ord = match v.sort.as_str() {
                "files" => x.files.cmp(&y.files),
                "date" => x.modified.cmp(&y.modified),
                _ => x.size.cmp(&y.size),
            };
            (if v.asc { ord } else { ord.reverse() })
                .then_with(|| x.name.cmp(&y.name))
                .then(a.cmp(&b))
        })
    }
    fn tree(
        &self,
        parent: Id,
        level: usize,
        v: &View,
        rows: &mut Vec<(Id, usize)>,
        last: &mut HashSet<Id>,
    ) {
        let mut ids = Vec::new();
        let mut i = parent + 1;
        while i < self.entries[parent].end {
            ids.push(i);
            i = self.entries[i].end;
        }
        self.sort(&mut ids, v);
        if let Some(&id) = ids.last() {
            last.insert(id);
        }
        for id in ids {
            rows.push((id, level));
            if v.expanded.contains(&id) {
                self.tree(id, level + 1, v, rows, last)
            }
        }
    }
    fn search(&self, v: &View) -> Vec<(Id, usize)> {
        let q = v.query.to_lowercase().replace('/', "\\");
        let terms: Vec<_> = q.split_whitespace().collect();
        let mut matches = vec![];
        let mut path = String::new();
        // Search the entire index, including parent names for path queries.
        let mut depths = vec![];
        for (i, e) in self.entries.iter().enumerate() {
            while let Some(&(end, len)) = depths.last() {
                if end > i {
                    break;
                }
                path.truncate(len);
                depths.pop();
            }
            let len = path.len();
            if !terms.is_empty() {
                if e.name.is_ascii() {
                    path.push_str(&e.name);
                    path[len..].make_ascii_lowercase();
                } else {
                    path.push_str(&e.name.to_lowercase());
                }
            }
            let name = &path[len..];
            if i > 0
                && match v.filter.as_str() {
                    "files" => !e.dir,
                    "folders" => e.dir,
                    "large" => !e.dir && e.size >= 100_000_000,
                    _ => true,
                }
                && terms.iter().all(|t| {
                    if t.contains('\\') {
                        path.contains(t)
                    } else {
                        name.contains(t)
                    }
                })
            {
                matches.push(i)
            }
            if e.dir {
                if !path.ends_with('\\') {
                    path.push('\\')
                }
                depths.push((e.end, len))
            } else {
                path.truncate(len)
            }
        }
        self.sort(&mut matches, v);
        matches.into_iter().map(|i| (i, 0)).collect()
    }
    pub fn display(&self, v: &View, cache: &mut DisplayCache) -> Value {
        let search = !v.query.trim().is_empty() || !v.filter.is_empty();
        let current = if search || !self.entries.get(v.folder).is_some_and(|e| e.dir) {
            0
        } else {
            v.folder
        };
        let key = View {
            page: 0,
            diff_page: 0,
            review: false,
            ..v.clone()
        };
        if cache.key.as_ref() != Some(&key) {
            let mut ids = Vec::new();
            cache.last_siblings.clear();
            if search {
                ids = self.search(v)
            } else {
                self.tree(current, 0, v, &mut ids, &mut cache.last_siblings)
            }
            cache.rows = ids;
            cache.key = Some(key)
        }
        let ids = &cache.rows;
        let len = ids.len();
        let page = v.page.min(len.saturating_sub(1) / PAGE);
        let rows: Vec<_> = ids
            .iter()
            .copied()
            .skip(page * PAGE)
            .take(PAGE)
            .map(|(id, level)| {
                let mut obj = self.row(id);
                obj["level"] = json!(level);
                if search || level > 0 {
                    obj["path"] = json!(self.path(self.entries[id].parent).to_string_lossy())
                }
                // Derive branch endings from the full sorted tree, even when
                // the parent or the next sibling is outside the visible page.
                if level > 0 {
                    let mut branch = Vec::with_capacity(level);
                    let mut child = id;
                    for _ in 0..level {
                        let parent = self.entries[child].parent;
                        branch.push((parent, !cache.last_siblings.contains(&child)));
                        child = parent;
                    }
                    branch.reverse();
                    obj["branch"] = json!(branch);
                }
                obj
            })
            .collect();
        let mut crumbs = vec![];
        let mut i = current;
        loop {
            let e = &self.entries[i];
            crumbs.push(json!({"id":i,"name":e.name}));
            if i == 0 {
                break;
            }
            i = e.parent;
        }
        crumbs.reverse();
        let e = &self.entries[current];
        let groups = if let Some((_, groups)) = cache.groups.filter(|(id, _)| *id == current) {
            groups
        } else {
            let mut groups = [0u64; 7];
            for file in &self.entries[current + 1..e.end] {
                if !file.dir {
                    groups[category(&file.name)] += file.size;
                }
            }
            cache.groups = Some((current, groups));
            groups
        };
        let mut obj = json!({"crumbs":crumbs,"size":e.size,"files":e.files,
            "folders":e.end-current-1-e.files,"total":self.entries[0].size,
            "errors":self.errors,"links":self.links,"issues":self.issues,"groups":groups,
            "search":search,"rows":rows,"len":len,"page":page,"pageSize":PAGE});
        obj["diff"] = self.diff(v);
        obj
    }
    fn diff(&self, v: &View) -> Value {
        let mut bytes = 0;
        let mut files = 0;
        let mut count = 0;
        let mut items = vec![];
        for &id in &self.staged {
            let e = &self.entries[id];
            bytes += e.size;
            files += e.files;
            count += e.end - id;
            let mut row = self.row(id);
            row["path"] = json!(self.path(e.parent).to_string_lossy());
            items.push(row);
        }
        let page = v.diff_page.min(count.saturating_sub(1) / PAGE);
        let mut lines = vec![];
        if v.review {
            for id in self
                .staged
                .iter()
                .flat_map(|&id| id..self.entries[id].end)
                .skip(page * PAGE)
                .take(PAGE)
            {
                let e = &self.entries[id];
                let relative = self.path(id);
                let path = relative
                    .strip_prefix(&self.entries[0].name)
                    .unwrap_or(&relative);
                lines.push(json!({"path":path.to_string_lossy(),"size":e.size,"dir":e.dir}))
            }
        }
        json!({"bytes":bytes,"files":files,"items":items,"count":count,"page":page,"lines":lines})
    }
}
