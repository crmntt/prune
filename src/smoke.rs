//! Real filesystem fixtures for the hidden WebView tests only.
use std::{
    fs,
    path::{Path, PathBuf},
};

fn files(root: &Path, folder: &str, ext: &str, count: usize, kb: u64) {
    let folder = root.join(folder);
    fs::create_dir_all(&folder).unwrap();
    for i in 0..count {
        let file = fs::File::create_new(folder.join(format!("asset-{i:02}.{ext}"))).unwrap();
        file.set_len(kb * 1024).unwrap();
    }
}

pub fn locations(tree_only: bool) -> Vec<(String, PathBuf)> {
    let parent = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!(
            "prune-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
        ));
    fs::create_dir(&parent).unwrap();
    let root = parent.join("Workspace");
    fs::create_dir(&root).unwrap();
    if tree_only {
        files(
            &root,
            "Studio/Atlas/Builds/Windows/Release/x64/Resources/Assets/Textures/Terrain/Mountain/Summer/High resolution/Source/Layers",
            "png",
            12,
            500,
        );
        files(&root, "Studio/Atlas/Source", "ts", 50, 60);
        files(&root, "Studio/Website", "jpg", 24, 140);
        files(&root, "Screen recordings", "mp4", 6, 1500);
        files(&root, "Old exports", "zip", 3, 1900);
        files(&root, "Design files", "psd", 10, 340);
        files(&root, "Documents", "pdf", 15, 120);
        files(&root, "Installers", "msi", 2, 1700);
        files(&root, "Audio", "wav", 5, 300);
        fs::File::create_new(root.join("backup.zip"))
            .unwrap()
            .set_len(2400000)
            .unwrap();
    } else {
        let folder = root.join("Prune disposable folder");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("nested.txt"), "Temporary fixture").unwrap();
        fs::write(root.join("Prune disposable file.txt"), "Another fixture").unwrap();
        fs::write(root.join("Keep.txt"), "Unselected").unwrap();
    }
    vec![("Workspace".to_string(), root)]
}
