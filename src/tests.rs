use crate::index::{DisplayCache, Index, PAGE, View};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn render(idx: &Index, v: &View) -> Value {
    idx.display(v, &mut DisplayCache::default())
}

fn test_tree() -> (Index, View) {
    let mut idx = Index::default();
    idx.add(0, r"C:\Users\Alex".into(), true, 0, 0);
    let videos = idx.add(0, "Videos".into(), true, 0, 0);
    let clips = idx.add(videos, "Clips".into(), true, 0, 0);
    for i in 0..286 {
        idx.add(clips, format!("{i}.mp4"), false, 200_000_000, 0);
    }
    idx.finish(clips);
    idx.finish(videos);
    let downloads = idx.add(0, "Downloads".into(), true, 0, 0);
    let iso = idx.add(downloads, "ubuntu.iso".into(), false, 5_900_000_000, 0);
    let zip = idx.add(downloads, "assets.zip".into(), false, 3_250_000_000, 0);
    for i in 0..40 {
        idx.add(downloads, format!("{i}.txt"), false, 176_250_000, 0);
    }
    idx.finish(downloads);
    let backups = idx.add(0, "Backups".into(), true, 0, 0);
    for i in 0..18 {
        idx.add(
            backups,
            format!("{i}.zip"),
            false,
            if i == 0 { 500_000_000 } else { 700_000_000 },
            0,
        );
    }
    idx.finish(backups);
    idx.add(0, "Favorites".into(), true, 0, 0);
    idx.finish(0);
    for id in [iso, zip, backups] {
        idx.toggle(id)
    }
    (idx, View::default())
}

#[test]
fn scan_reads_real_source_without_modifying_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let before = fs::read(root.join("main.rs")).unwrap();
    let mut idx = Index::scan(&root, |_, _| true).unwrap();
    assert_eq!(idx.errors, 0);
    let expected: u64 = fs::read_dir(&root)
        .unwrap()
        .map(|f| f.unwrap().metadata().unwrap().len())
        .sum();
    assert_eq!(idx.entries[0].size, expected);
    let id = idx
        .entries
        .iter()
        .position(|e| e.name == "main.rs")
        .unwrap();
    idx.toggle(id);
    let data = render(
        &idx,
        &View {
            review: true,
            ..Default::default()
        },
    );
    assert_eq!(data["diff"]["lines"][0]["path"], "main.rs");
    assert_eq!(data["diff"]["bytes"], before.len());
    assert_eq!(fs::read(root.join("main.rs")).unwrap(), before);
}
#[test]
fn invalid_scan_root_is_an_error() {
    assert!(Index::scan(Path::new("Cargo.toml"), |_, _| true).is_err());
    assert!(Index::scan(Path::new("?:/missing"), |_, _| true).is_err());
}
#[test]
fn selecting_a_parent_replaces_descendants() {
    let (mut idx, view) = test_tree();
    let downloads = idx
        .entries
        .iter()
        .position(|e| e.name == "Downloads")
        .unwrap();
    let original = render(&idx, &view);
    assert_eq!(original["diff"]["bytes"], 21_550_000_000u64);
    assert_eq!(original["diff"]["files"], 20);
    idx.toggle(downloads);
    idx.toggle(downloads + 1);
    idx.toggle(0);
    idx.toggle(usize::MAX);
    let data = render(&idx, &view);
    assert_eq!(data["diff"]["items"].as_array().unwrap().len(), 2);
    assert_eq!(data["diff"]["bytes"], 28_600_000_000u64);
    assert_eq!(data["diff"]["files"], 60);
    idx.toggle(downloads);
    assert_eq!(render(&idx, &view)["diff"]["files"], 18);
}
#[test]
fn query_and_path_match_across_the_entire_scan() {
    let (idx, mut v) = test_tree();
    v.folder = 1;
    v.query = "DOWNloads/ubuntu .ISO".into();
    let data = render(&idx, &v);
    assert_eq!(data["len"], 1);
    assert_eq!(data["rows"][0]["path"], r"C:\Users\Alex\Downloads");
    v.filter = "folders".into();
    assert_eq!(render(&idx, &v)["len"], 0);
    v.query = "downloads".into();
    assert_eq!(render(&idx, &v)["len"], 1);
    v.filter = "large".into();
    v.query.clear();
    let large = render(&idx, &v);
    assert!(large["len"].as_u64().unwrap() > 0);
    assert!(
        large["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["dir"] == false && row["size"].as_u64().unwrap() >= 100_000_000)
    );
}
#[test]
fn totals_include_empty_directories_and_preserve_unusual_names() {
    let mut idx = Index::default();
    idx.add(0, r"C:\".into(), true, 0, 0);
    idx.add(0, "empty".into(), true, 0, 0);
    idx.add(0, "Á & ' .ZIP".into(), false, 105, 1234);
    idx.finish(0);
    idx.toggle(1);
    let v = View {
        query: "á".into(),
        review: true,
        ..Default::default()
    };
    let data = render(&idx, &v);
    assert_eq!(data["groups"], json!([0, 105, 0, 0, 0, 0, 0]));
    assert_eq!(data["files"], 1);
    assert_eq!(data["folders"], 1);
    assert_eq!(data["rows"][0]["name"], "Á & ' .ZIP");
    assert_eq!(data["diff"]["bytes"], 0);
    assert_eq!(data["diff"]["lines"][0]["path"], "empty");
}
#[test]
fn review_and_search_pages_are_bounded_and_staging_updates_cached_rows() {
    let (mut idx, mut v) = test_tree();
    idx.staged.clear();
    let mut cache = DisplayCache::default();
    v.filter = "files".into();
    let first = idx.display(&v, &mut cache);
    assert_eq!(first["rows"].as_array().unwrap().len(), PAGE);
    let big = first["rows"][0]["id"].as_u64().unwrap() as usize;
    idx.toggle(big);
    assert_eq!(idx.display(&v, &mut cache)["rows"][0]["checked"], big);
    v.page = 1;
    let second = idx.display(&v, &mut cache);
    assert_ne!(first["rows"][0]["id"], second["rows"][0]["id"]);
    idx.staged.clear();
    idx.toggle(1);
    v.review = true;
    v.diff_page = 1;
    let d = idx.display(&v, &mut cache);
    assert_eq!(d["diff"]["lines"].as_array().unwrap().len(), 88);
    assert_eq!(d["diff"]["count"], 288);
    v.filter.clear();
    v.page = 0;
    v.asc = true;
    let sorted = idx.display(&v, &mut cache);
    assert_eq!(sorted["rows"][0]["name"], "Favorites");
}

#[test]
fn branch_ends_follow_sort_and_span_page_boundaries() {
    let mut idx = Index::default();
    idx.add(0, r"C:\Example".into(), true, 0, 0);
    let a = idx.add(0, "A".into(), true, 0, 0);
    let b = idx.add(a, "B".into(), true, 0, 0);
    for n in 0..PAGE {
        idx.add(b, format!("file{n:03}"), false, 1, 0);
    }
    idx.finish(b);
    idx.add(a, "Z".into(), false, 1, 0);
    idx.finish(a);
    idx.finish(0);
    let mut v = View {
        sort: "name".into(),
        asc: true,
        expanded: [a, b].into_iter().collect(),
        ..Default::default()
    };
    let mut cache = DisplayCache::default();
    let page = idx.display(&v, &mut cache);
    assert_eq!(
        page["rows"][PAGE - 1]["branch"],
        json!([[a, true], [b, true]])
    );
    v.page = 1;
    let page = idx.display(&v, &mut cache);
    assert_eq!(page["rows"][0]["path"], r"C:\Example\A\B");
    assert_eq!(page["rows"][1]["branch"], json!([[a, true], [b, false]]));
    assert_eq!(page["rows"][2]["branch"], json!([[a, false]]));
    v.asc = false;
    let page = idx.display(&v, &mut cache);
    assert_eq!(page["rows"][2]["branch"], json!([[a, false], [b, false]]));
}
