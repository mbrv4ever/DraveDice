// DraveDice 1.0 - dobbelsteen-roller voor D&D en tafelspellen (Dravenlock, Roger & Claudio).
// Rust + WebView2. Het hele scherm staat in src/dice.html; dit bestand bewaart alleen instellingen.
#![windows_subsystem = "windows"]

use std::borrow::Cow;
use std::io::Write;
use std::path::PathBuf;

use base64::Engine;
use serde_json::{json, Map, Value};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::IconExtWindows;
use tao::window::{Icon, WindowBuilder};
use wry::{WebContext, WebViewBuilder};

const APP: &str = "DraveDice";
const VERSIE: &str = env!("CARGO_PKG_VERSION");
const PAGINA: &str = include_str!("dice.html");
const LOGO: &[u8] = include_bytes!("../assets/icon128.png");

fn app_map() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| PathBuf::from("."))
}
fn cfg_pad() -> PathBuf { app_map().join("dravedice_config.json") }
fn log_fout(s: &str) {
    let p = app_map().join("cache");
    let _ = std::fs::create_dir_all(&p);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p.join("error.log")) { let _ = writeln!(f, "{}", s); }
}
fn lees_cfg() -> Map<String, Value> {
    std::fs::read_to_string(cfg_pad()).ok()
        .and_then(|s| serde_json::from_str::<Value>(s.trim_start_matches('\u{feff}')).ok())
        .and_then(|v| v.as_object().cloned()).unwrap_or_default()
}
fn bewaar_cfg(c: &Map<String, Value>) {
    if let Ok(s) = serde_json::to_string_pretty(&Value::Object(c.clone())) { let _ = std::fs::write(cfg_pad(), s); }
}
#[link(name = "shell32")]
extern "system" { fn ShellExecuteW(h: isize, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize; }
fn open_extern(url: &str) {
    if url.starts_with("https://") {
        let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
        let (op, f) = (w("open"), w(url));
        unsafe { ShellExecuteW(0, op.as_ptr(), f.as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| log_fout(&format!("paniek: {info}"))));
    let mut cfg = lees_cfg();
    let zoom = cfg.get("zoom").and_then(|v| v.as_f64()).unwrap_or(1.0).clamp(0.8, 2.2);
    let mut init = cfg.clone();
    init.insert("version".into(), json!(VERSIE));
    init.insert("logo".into(), json!(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(LOGO))));
    let init = format!("window.__ddCfg = {};", Value::Object(init));

    let ev = EventLoopBuilder::<String>::with_user_event().build();
    let proxy = ev.create_proxy();
    let mut wb = WindowBuilder::new().with_title(APP).with_inner_size(tao::dpi::LogicalSize::new(1040.0, 760.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(480.0, 560.0));
    if let Ok(icon) = Icon::from_resource(1, None) { wb = wb.with_window_icon(Some(icon)); }
    let win = match wb.build(&ev) { Ok(w) => w, Err(e) => { log_fout(&format!("venster: {e}")); return; } };
    let data = app_map().join("cache").join("webview");
    let _ = std::fs::create_dir_all(&data);
    let mut ctx = WebContext::new(Some(data));
    let wv = match WebViewBuilder::new_with_web_context(&mut ctx)
        .with_initialization_script(&init)
        .with_custom_protocol("dravedice".into(), |_id, req| {
            if req.uri().path() == "/" {
                wry::http::Response::builder().header("Content-Type", "text/html; charset=utf-8").body(Cow::Borrowed(PAGINA.as_bytes())).unwrap()
            } else {
                wry::http::Response::builder().status(404).body(Cow::Borrowed(&b""[..])).unwrap()
            }
        })
        .with_url("http://dravedice.localhost/")
        .with_ipc_handler(move |req| { let _ = proxy.send_event(req.body().clone()); })
        .with_navigation_handler(|url| url.starts_with("http://dravedice.localhost") || url.starts_with("about:"))
        .with_devtools(false)
        .build(&win)
    {
        Ok(w) => w,
        Err(e) => { log_fout(&format!("webview: {e}")); return; }
    };
    let _ = wv.zoom(zoom);
    ev.run(move |event, _, cf| {
        *cf = ControlFlow::Wait;
        let _ = (&ctx, &win);
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *cf = ControlFlow::Exit,
            Event::UserEvent(s) => {
                let v: Value = match serde_json::from_str(&s) { Ok(v) => v, Err(_) => return };
                match v.get("cmd").and_then(|x| x.as_str()).unwrap_or("") {
                    "cfg" => {
                        if let Some(k) = v.get("key").and_then(|x| x.as_str()) {
                            cfg.insert(k.to_string(), v.get("value").cloned().unwrap_or(Value::Null));
                            bewaar_cfg(&cfg);
                        }
                    }
                    "zoom" => {
                        let f = v.get("f").and_then(|x| x.as_f64()).unwrap_or(1.0).clamp(0.8, 2.2);
                        let _ = wv.zoom(f);
                        cfg.insert("zoom".into(), json!(f));
                        bewaar_cfg(&cfg);
                    }
                    "open_url" => open_extern(v.get("url").and_then(|x| x.as_str()).unwrap_or("")),
                    _ => {}
                }
            }
            _ => {}
        }
    });
}
