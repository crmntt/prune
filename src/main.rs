#![cfg_attr(not(feature = "smoke"), windows_subsystem = "windows")]
mod index;
mod recycle;
#[cfg(feature = "smoke")]
mod smoke;
#[cfg(test)]
mod tests;
use index::{Index, View};
use serde_json::{Value, json};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::IconExtWindows,
    window::{Icon, WindowBuilder},
};
#[cfg(not(feature = "smoke"))]
use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Layout {
    collapsed: bool,
    widths: Option<[u16; 4]>,
}

#[cfg(not(feature = "smoke"))]
fn roots() -> Vec<(String, std::path::PathBuf)> {
    let mut list = Vec::new();
    for (label, path) in [
        ("Home", dirs::home_dir()),
        ("Desktop", dirs::desktop_dir()),
        ("Downloads", dirs::download_dir()),
        ("Documents", dirs::document_dir()),
    ] {
        if let Some(path) = path {
            list.push((label.to_string(), path))
        }
    }
    let drives = unsafe { GetLogicalDrives() };
    for n in 0..26 {
        if drives & (1 << n) == 0 {
            continue;
        }
        let path = format!("{}:\\", (b'A' + n) as char);
        let wide: Vec<_> = path.encode_utf16().chain([0]).collect();
        let kind = match unsafe { GetDriveTypeW(wide.as_ptr()) } {
            2 => "Removable",
            3 => "Local disk",
            4 => "Network",
            6 => "RAM disk",
            _ => continue,
        };
        list.push((format!("{kind} ({})", &path[..2]), path.into()));
    }
    list
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let smoke = cfg!(feature = "smoke");
    let tree_only = smoke && !std::env::args().any(|a| a == "--recycle-test");
    let compact = tree_only && std::env::args().any(|a| a == "--compact");
    let events = EventLoopBuilder::<String>::with_user_event().build();
    let win = WindowBuilder::new()
        .with_title("Prune")
        .with_visible(!smoke)
        .with_window_icon(Icon::from_resource(1, Some(tao::dpi::PhysicalSize::new(32, 32))).ok())
        .with_theme(Some(tao::window::Theme::Dark))
        .with_inner_size(if compact {
            tao::dpi::LogicalSize::new(940., 600.)
        } else {
            tao::dpi::LogicalSize::new(1380., 864.)
        })
        .with_min_inner_size(tao::dpi::LogicalSize::new(940., 600.))
        .build(&events)?;
    let local = dirs::data_local_dir()
        .ok_or("Local application data unavailable")?
        .join("Prune");
    let mut context =
        wry::WebContext::new(Some(local.join(if smoke { "TestView" } else { "WebView" })));
    let layout_path = local.join("layout.json");
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    let proxy = events.create_proxy();
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    thread::spawn(move || {
        #[cfg(feature = "smoke")]
        let locations = smoke::locations(tree_only);
        #[cfg(not(feature = "smoke"))]
        let locations = roots();
        let mut idx = Index::default();
        let mut cache = index::DisplayCache::default();
        let mut review = None;
        let mut serial = 0u64;
        for req in rx {
            let mut v: View = serde_json::from_value(req["view"].clone()).unwrap_or_default();
            let send = |name: &str, value: Value| {
                let _ = proxy.send_event(format!("window.{name}({value})"));
            };
            let id = req["id"].as_u64().unwrap_or(u64::MAX) as usize;
            let op = req["op"].as_str().unwrap_or_default();
            if op == "layout" {
                if !smoke
                    && let Ok(layout) = serde_json::from_value::<Layout>(req["layout"].clone())
                {
                    let _ = std::fs::write(&layout_path, json!(layout).to_string());
                }
                continue;
            }
            if idx.entries.is_empty() && !matches!(op, "init" | "scan" | "pick") {
                continue;
            }
            // Only the immediately preceding review may authorize a move.
            // No paths or lists of files are accepted from the renderer.
            let last_review = review.take();
            let mut report = None;
            match op {
                "recycle" => {
                    if last_review.is_none() || last_review != req["ticket"].as_u64() {
                        send("expired", Value::Null);
                        continue;
                    }
                    report = Some(recycle::apply(&mut idx, |n, total| {
                        send("moving", json!([n, total]));
                    }));
                    v = View::default();
                }
                "init" => {
                    send(
                        "locations",
                        json!(
                            locations
                                .iter()
                                .map(|(name, p)| json!([name, p.to_string_lossy()]))
                                .collect::<Vec<_>>()
                        ),
                    );
                    let saved = if smoke {
                        None
                    } else {
                        std::fs::read(&layout_path)
                            .ok()
                            .and_then(|bytes| serde_json::from_slice::<Layout>(&bytes).ok())
                    };
                    send("restoreLayout", json!(saved.unwrap_or_default()));
                    continue;
                }
                "scan" | "refresh" | "pick" => {
                    let path = match op {
                        "scan" => locations.get(id).map(|(_, path)| path.clone()),
                        "refresh" => Some(idx.path(0)),
                        _ => rfd::FileDialog::new()
                            .set_title("Scan a folder or drive")
                            .pick_folder(),
                    };
                    let Some(path) = path else {
                        send("stopped", Value::Null);
                        continue;
                    };
                    send("progress", json!([0, 0, path.to_string_lossy()]));
                    let result = Index::scan(&path, |files, folders| {
                        send("progress", json!([files, folders]));
                        !stop.load(Ordering::Relaxed)
                    });
                    if stop.load(Ordering::Relaxed) {
                        send("stopped", Value::Null);
                        continue;
                    }
                    match result {
                        Ok(new) => {
                            idx = new;
                            v = View::default();
                        }
                        Err(err) => {
                            send(
                                "stopped",
                                json!(format!("Could not scan {}. {err}", path.display())),
                            );
                            continue;
                        }
                    }
                }
                "toggle" => idx.toggle(id),
                "clear" => idx.staged.clear(),
                "view" => {}
                _ => continue,
            }
            let reset = matches!(op, "refresh" | "scan" | "pick" | "recycle");
            if reset {
                cache = index::DisplayCache::default()
            }
            let mut data = idx.display(&v, &mut cache);
            if op == "view" && v.review && !idx.staged.is_empty() {
                serial += 1;
                review = Some(serial);
                data["ticket"] = json!(serial);
            }
            if let Some(report) = report {
                data["report"] = report;
            }
            if reset {
                data["reset"] = json!(v.expanded);
            }
            send("receive", data);
        }
    });
    let mut html = include_str!("ui.html")
        .replace("/*css*/", include_str!("style.css"))
        .replace("/*layout*/", include_str!("layout.js"))
        .replace("/*js*/", include_str!("app.js"));
    #[cfg(feature = "smoke")]
    {
        html = html.replace(
            "</body>",
            &format!(
                "<script>window.treeOnly={tree_only};{}</script></body>",
                include_str!("smoke.js")
            ),
        );
        thread::spawn(|| {
            thread::sleep(std::time::Duration::from_secs(35));
            std::process::exit(3)
        });
    }
    let first = std::cell::Cell::new(true);
    let view = wry::WebViewBuilder::new_with_web_context(&mut context)
        .with_html(std::mem::take(&mut html))
        .with_background_color((17, 19, 22, 255))
        .with_navigation_handler(move |url| {
            first.replace(false) && (url == "about:blank" || url.starts_with("data:text/html"))
        })
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_ipc_handler(move |req| {
            let msg = req.body();
            #[cfg(feature = "smoke")]
            if !msg.starts_with('{') && msg != "cancel" {
                if let Some(html) = msg.strip_prefix("snapshot:") {
                    std::fs::write("target/preview.html", html).unwrap();
                    return;
                }
                if let Some(html) = msg.strip_prefix("review:") {
                    std::fs::write("target/review.html", html).unwrap();
                    return;
                }
                if let Some(html) = msg.strip_prefix("wide:") {
                    std::fs::write("target/wide.html", html).unwrap();
                    return;
                }
                println!("{msg}");
                std::process::exit(if msg == "PASS" { 0 } else { 2 });
            }
            if msg == "cancel" {
                cancel.store(true, Ordering::Relaxed);
                return;
            }
            let Ok(req) = serde_json::from_str::<Value>(msg) else {
                return;
            };
            if matches!(req["op"].as_str(), Some("scan" | "pick" | "refresh")) {
                cancel.store(false, Ordering::Relaxed);
            }
            let _ = tx.send(req);
        })
        .build(&win)?;
    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let _ = &win;
        match event {
            Event::UserEvent(js) => {
                let _ = view.evaluate_script(&js);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *flow = ControlFlow::Exit,
            _ => {}
        }
    })
}
fn main() {
    if let Err(e) = run() {
        if cfg!(feature = "smoke") {
            panic!("{e}")
        }
        rfd::MessageDialog::new()
            .set_title("Prune")
            .set_description(e.to_string())
            .show();
    }
}
