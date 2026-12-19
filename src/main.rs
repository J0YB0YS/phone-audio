// Phone Audio: the PC becomes a Bluetooth speaker (and hands-free kit) for your phones.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod audio;
mod link;

use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::{fs, thread, time::Duration};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use windows::core::HSTRING;
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationUpdate, DeviceWatcher};
use windows::Foundation::TypedEventHandler;
use windows::Media::Audio::{AudioPlaybackConnection, AudioPlaybackConnectionOpenResultStatus, AudioPlaybackConnectionState};
use windows::Media::Devices::{AudioDeviceRole, MediaDevice};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Phone {
    name: String, conn: Option<AudioPlaybackConnection>, on: bool, busy: bool, err: String,
    since: u64, off_at: u64, routed: bool, ep_was: bool,
}
#[derive(Clone, PartialEq)]
struct Call { phone: String, cap: String, ren: String, mic: String, out: Option<String> }
struct App {
    cfg: Value, phones: HashMap<String, Phone>, quitting: bool,
    outputs: Vec<(String, String)>, inputs: Vec<(String, String)>, def_out: String, def_in: String,
    call: Option<Call>, last_out: Option<Option<String>>,
    rings: Vec<Ring>, link_phone: HashMap<u64, String>,
}
/// a call ringing on a phone, shown in the popup
#[derive(Clone)]
struct Ring { id: String, conn: u64, phone: String, name: String, app: String, video: bool, tel: bool }

static APP: OnceLock<Mutex<App>> = OnceLock::new();
static HANDLE: OnceLock<AppHandle> = OnceLock::new();
static TRAY: OnceLock<TrayIcon> = OnceLock::new();
static WATCH: OnceLock<DeviceWatcher> = OnceLock::new();

fn app() -> MutexGuard<'static, App> { APP.get().unwrap().lock().unwrap_or_else(|e| e.into_inner()) }
fn handle() -> &'static AppHandle { HANDLE.get().unwrap() }
fn mta() { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } }
fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }
fn spawn(f: impl FnOnce() + Send + 'static) { thread::spawn(move || { mta(); f(); }); }
fn s_of(v: &Value) -> String { v.as_str().unwrap_or("").to_string() }

// ---------- settings ----------
fn cfg_path() -> PathBuf { PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("Phone Audio").join("config.json") }
fn load_cfg() -> Value {
    let mut c: Value = fs::read_to_string(cfg_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({}));
    if !c.is_object() { c = json!({}); }
    for (k, v) in [("lang", json!("en")), ("single", json!(true)), ("startup", json!(true)), ("calls", json!(true)), ("callPopup", json!(true)),
                   ("output", json!("")), ("mic", json!("")), ("phones", json!({}))] {
        if c.get(k).is_none() { c[k] = v; }
    }
    c
}
fn save_cfg(c: &Value) {
    let p = cfg_path();
    if let Some(d) = p.parent() { let _ = fs::create_dir_all(d); }
    let _ = fs::write(p, serde_json::to_string_pretty(c).unwrap_or_default());
}
fn pbool(a: &App, id: &str, k: &str, def: bool) -> bool { a.cfg["phones"][id][k].as_bool().unwrap_or(def) }
fn listen_on(a: &App, id: &str) -> bool { pbool(a, id, "listen", true) }
fn auto_on(a: &App, id: &str) -> bool { pbool(a, id, "autoStart", false) }
/// chosen output for phone sound. "Windows default" (or an unplugged choice) is turned into the real default
/// device, because Windows plays nothing when "play through" is left empty for a phone.
fn out_target(a: &App) -> Option<String> {
    let o = s_of(&a.cfg["output"]);
    if !o.is_empty() && a.outputs.iter().any(|x| x.0 == o) { Some(o) }
    else if !a.def_out.is_empty() { Some(a.def_out.clone()) }
    else { None }
}

// small log for finding problems later: %APPDATA%\Phone Audio\log.txt
fn log(msg: &str) {
    let p = cfg_path().with_file_name("log.txt");
    if fs::metadata(&p).map(|m| m.len() > 300_000).unwrap_or(false) { let _ = fs::remove_file(&p); }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&p) {
        use std::io::Write;
        let _ = writeln!(f, "{} {}", now() / 1000, msg);
    }
}
fn mic_target(a: &App) -> String {
    let m = s_of(&a.cfg["mic"]);
    if !m.is_empty() && a.inputs.iter().any(|x| x.0 == m) { m } else { a.def_in.clone() }
}

fn set_startup(on: bool) {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let Ok((k, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run") else { return };
    if on {
        if let Ok(exe) = std::env::current_exe() { let _ = k.set_value("Phone Audio", &format!("\"{}\" --hidden", exe.display())); }
    } else { let _ = k.delete_value("Phone Audio"); }
}

// ---------- text for the tray (the window has its own) ----------
fn tr(k: &str, n: &str) -> String {
    let fa = app().cfg["lang"] == "fa";
    match (k, fa) {
        ("connect", false) => format!("Connect  {n}"),
        ("connect", true) => format!("وصل کن  {n}"),
        ("disconnect", false) => format!("Disconnect  {n}"),
        ("disconnect", true) => format!("قطع کن  {n}"),
        ("busy", false) => format!("Connecting…  {n}"),
        ("busy", true) => format!("در حال وصل شدن…  {n}"),
        ("none", false) => "No paired phones".into(),
        ("none", true) => "هیچ گوشی جفت‌شده‌ای نیست".into(),
        ("open", false) => "Open Phone Audio".into(),
        ("open", true) => "باز کردن Phone Audio".into(),
        ("quit", false) => "Quit".into(),
        ("quit", true) => "خروج".into(),
        _ => n.to_string(),
    }
}

// ---------- state for the window ----------
fn state_json() -> Value {
    let a = app();
    let mut list: Vec<Value> = a.phones.iter().map(|(id, p)| {
        let st = if p.on { "on" } else if p.busy { "busy" } else if p.conn.is_some() { "ready" } else { "off" };
        let call = a.call.as_ref().map(|c| &c.phone == id).unwrap_or(false);
        json!({ "id": id, "name": p.name, "state": st, "err": p.err, "listen": listen_on(&a, id), "autoStart": auto_on(&a, id), "call": call })
    }).collect();
    list.sort_by(|x, y| x["name"].as_str().unwrap_or("").to_lowercase().cmp(&y["name"].as_str().unwrap_or("").to_lowercase()));
    let name_of = |l: &Vec<(String, String)>, id: &str| l.iter().find(|x| x.0 == id).map(|x| x.1.clone()).unwrap_or_default();
    let out_now = out_target(&a).unwrap_or_else(|| a.def_out.clone());
    let mic_now = mic_target(&a);
    json!({
        "lang": a.cfg["lang"], "single": a.cfg["single"], "startup": a.cfg["startup"], "calls": a.cfg["calls"], "callPopup": a.cfg["callPopup"], "version": VERSION,
        "phones": list,
        "outputs": a.outputs.iter().map(|(i, n)| json!({ "id": i, "name": n })).collect::<Vec<_>>(),
        "inputs": a.inputs.iter().map(|(i, n)| json!({ "id": i, "name": n })).collect::<Vec<_>>(),
        "outSel": a.cfg["output"], "micSel": a.cfg["mic"],
        "outName": name_of(&a.outputs, &out_now), "micName": name_of(&a.inputs, &mic_now),
        "defOutName": name_of(&a.outputs, &a.def_out), "defInName": name_of(&a.inputs, &a.def_in),
    })
}
fn push() {
    if let Some(w) = handle().get_webview_window("main") { let _ = w.emit("state", state_json()); }
    update_tray();
}

// ---------- Bluetooth audio ----------
fn werr(x: windows::core::Error) -> String { x.message().to_string() }
fn is_open(c: &AudioPlaybackConnection) -> bool { c.State().map(|s| s == AudioPlaybackConnectionState::Opened).unwrap_or(false) }

// Makes a connection object for the phone and starts it. After this the phone can also connect by itself.
fn arm(id: &str) -> Result<AudioPlaybackConnection, String> {
    let conn = AudioPlaybackConnection::TryCreateFromId(&HSTRING::from(id)).map_err(werr)?;
    let idc = id.to_string();
    conn.StateChanged(&TypedEventHandler::new(move |s: &Option<AudioPlaybackConnection>, _| {
        if let Some(c) = s { let on = is_open(c); let idc = idc.clone(); spawn(move || on_state(&idc, on)); }
        Ok(())
    })).map_err(werr)?;
    conn.StartAsync().map_err(werr)?.get().map_err(werr)?;
    Ok(conn)
}

fn ensure_armed(id: &str) -> Result<AudioPlaybackConnection, String> {
    if let Some(c) = app().phones.get(id).and_then(|p| p.conn.clone()) { return Ok(c); }
    let c = arm(id)?;
    let mut a = app();
    match a.phones.get_mut(id) {
        Some(p) => {
            if let Some(old) = &p.conn { let old = old.clone(); drop(a); let _ = c.Close(); return Ok(old); }
            p.conn = Some(c.clone());
            Ok(c)
        }
        None => { drop(a); let _ = c.Close(); Err("gone".into()) }
    }
}
fn drop_conn(id: &str) {
    let c = app().phones.get_mut(id).and_then(|p| p.conn.take());
    if let Some(c) = c { let _ = c.Close(); }
}

fn on_state(id: &str, on: bool) {
    let mut others = vec![];
    {
        let mut a = app();
        let single = a.cfg["single"] != false;
        let Some(p) = a.phones.get_mut(id) else { return };
        if p.on == on { return; }
        log(&format!("event {} on={on}", p.name));
        // while connecting, the connect step decides (it waits to see the connection really holds)
        if p.busy && on { return; }
        p.on = on;
        if on { p.err.clear(); p.busy = false; p.since = now(); }
        if on && single { others = a.phones.iter().filter(|(k, q)| k.as_str() != id && q.on).map(|(k, _)| k.clone()).collect(); }
    }
    for o in others { disconnect(&o); }
    push();
}

fn try_open(id: &str) -> Result<(), String> {
    let conn = ensure_armed(id)?;
    if is_open(&conn) { return Ok(()); }
    let r = conn.OpenAsync().map_err(werr)?.get().map_err(werr)?;
    match r.Status().map_err(werr)? {
        AudioPlaybackConnectionOpenResultStatus::Success => Ok(()),
        AudioPlaybackConnectionOpenResultStatus::RequestTimedOut => Err("errTimeout".into()),
        AudioPlaybackConnectionOpenResultStatus::DeniedBySystem => Err("errDenied".into()),
        _ => Err(r.ExtendedError().map(|h| windows::core::Error::from(h).message().to_string()).unwrap_or_default()),
    }
}

fn connect(id: &str) {
    {
        let mut a = app();
        let Some(p) = a.phones.get_mut(id) else { return };
        if p.busy || p.on { return; }
        p.busy = true;
        p.err.clear();
    }
    push();
    // Phones that are asleep often miss the first request, so it tries up to 3 times with a fresh connection.
    let mut res = Err(String::new());
    for attempt in 0..3 {
        res = try_open(id);
        // Windows sometimes says "connected" and drops it a moment later (phone asleep or out of range):
        // only count it if the connection is still there after 2 seconds
        if res.is_ok() {
            thread::sleep(Duration::from_millis(2000));
            let held = app().phones.get(id).and_then(|p| p.conn.clone()).map(|c| is_open(&c)).unwrap_or(false);
            if !held { res = Err("errDropped".into()); }
        }
        log(&format!("connect {id} try {} -> {:?}", attempt + 1, res));
        if res.is_ok() { break; }
        let stop = app().phones.get(id).map(|p| !p.busy).unwrap_or(true);
        if stop { res = Ok(()); break; }
        drop_conn(id);
        if attempt < 2 { thread::sleep(Duration::from_millis(1200)); }
    }
    let ok = res.is_ok();
    {
        let mut a = app();
        if let Some(p) = a.phones.get_mut(id) {
            p.busy = false;
            if let Err(e) = res { p.err = if e.trim().is_empty() { "errUnknown".into() } else { e }; }
        }
    }
    if ok {
        let on = app().phones.get(id).and_then(|p| p.conn.clone()).map(|c| is_open(&c)).unwrap_or(false);
        if on { on_state(id, true); }
    } else {
        let rearm = { let a = app(); a.phones.get(id).map(|p| p.conn.is_none()).unwrap_or(false) && listen_on(&a, id) };
        if rearm { let _ = ensure_armed(id); }
    }
    push();
}

// Ends the connection. If the phone may connect by itself, a fresh one is made ready again.
fn disconnect(id: &str) {
    let conn = {
        let mut a = app();
        let Some(p) = a.phones.get_mut(id) else { return };
        p.on = false;
        p.busy = false;
        p.off_at = now();
        p.conn.take()
    };
    if let Some(c) = conn { let _ = c.Close(); }
    push();
    let re = { let a = app(); !a.quitting && a.phones.contains_key(id) && listen_on(&a, id) };
    if re {
        thread::sleep(Duration::from_millis(800));
        let _ = ensure_armed(id);
        push();
    }
}

fn phone_added(id: String, name: String) {
    let (listen, auto) = {
        let mut a = app();
        if a.phones.contains_key(&id) { return; }
        a.phones.insert(id.clone(), Phone { name, conn: None, on: false, busy: false, err: String::new(), since: 0, off_at: 0, routed: false, ep_was: false });
        (listen_on(&a, &id), auto_on(&a, &id))
    };
    push();
    if auto { connect(&id); }
    else if listen { let _ = ensure_armed(&id); push(); }
}

fn phone_removed(id: String) {
    let conn = app().phones.remove(&id).and_then(|p| p.conn);
    if let Some(c) = conn { let _ = c.Close(); }
    push();
}

fn watch() -> windows::core::Result<()> {
    let sel = AudioPlaybackConnection::GetDeviceSelector()?;
    let w = DeviceInformation::CreateWatcherAqsFilter(&sel)?;
    w.Added(&TypedEventHandler::new(|_, d: &Option<DeviceInformation>| {
        if let Some(d) = d { let (id, name) = (d.Id()?.to_string(), d.Name()?.to_string()); spawn(move || phone_added(id, name)); }
        Ok(())
    }))?;
    w.Updated(&TypedEventHandler::new(|_, _: &Option<DeviceInformationUpdate>| Ok(())))?;
    w.Removed(&TypedEventHandler::new(|_, d: &Option<DeviceInformationUpdate>| {
        if let Some(d) = d { let id = d.Id()?.to_string(); spawn(move || phone_removed(id)); }
        Ok(())
    }))?;
    w.Start()?;
    WATCH.set(w).ok();
    Ok(())
}

// ---------- the watcher loop: devices, "connected" state, sound routing, calls ----------
static POLL_LOCK: Mutex<()> = Mutex::new(());
fn poll() {
    let _one_at_a_time = POLL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let rend = audio::list(true);
    let capt = audio::list(false);
    let def_out = MediaDevice::GetDefaultAudioRenderId(AudioDeviceRole::Default).map(|s| audio::short_id(&s.to_string())).unwrap_or_default();
    let def_in = MediaDevice::GetDefaultAudioCaptureId(AudioDeviceRole::Communications).map(|s| audio::short_id(&s.to_string())).unwrap_or_default();
    let pick = |l: &Vec<audio::Ep>| {
        let mut v: Vec<(String, String)> = l.iter().filter(|e| e.active && !audio::is_phone_dev(&e.dev)).map(|e| (e.id.clone(), e.name.clone())).collect();
        v.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        v
    };
    let (outputs, inputs) = (pick(&rend), pick(&capt));
    let find = |l: &Vec<audio::Ep>, dev: String| l.iter().find(|e| e.dev == dev).cloned();

    let mut changes = vec![];
    let mut route = vec![];
    let mut call_want: Option<(String, String, String)> = None;
    let (out, mic, calls_on, old_call, lists_changed);
    {
        let mut a = app();
        lists_changed = a.outputs != outputs || a.inputs != inputs || a.def_out != def_out || a.def_in != def_in;
        a.outputs = outputs; a.inputs = inputs; a.def_out = def_out; a.def_in = def_in;
        // the chosen output changed (or got unplugged): send every connected phone to the new one
        let o = out_target(&a);
        if a.last_out.as_ref() != Some(&o) { a.last_out = Some(o); for p in a.phones.values_mut() { p.routed = false; } }
        let t = now();
        for (id, p) in a.phones.iter_mut() {
            let a2dp = find(&capt, format!("{} A2DP SNK", p.name));
            // "connected" comes only from the connection itself (also when the phone connected by itself).
            // The phone's Windows sound device can stay "active" after the sound already went back to the phone,
            // so it is not used for this any more.
            let on = p.conn.as_ref().map(is_open).unwrap_or(false);
            if on != p.on && !p.busy && t.saturating_sub(p.off_at) > 1500 { changes.push((id.clone(), on)); }
            // set where this phone's sound plays: at start, when the choice changes, and each time it connects
            if let Some(e) = a2dp {
                if e.active && !p.ep_was { p.routed = false; }
                p.ep_was = e.active;
                if !p.routed { p.routed = true; route.push(e.id); }
            }
            let hc = find(&capt, format!("{} Hands-Free HF Audio", p.name));
            let hr = find(&rend, format!("{} Hands-Free HF Audio", p.name));
            if let (Some(c), Some(r)) = (hc, hr) {
                if c.active && r.active && call_want.is_none() { call_want = Some((id.clone(), c.id, r.id)); }
            }
        }
        out = out_target(&a);
        mic = mic_target(&a);
        calls_on = a.cfg["calls"] != false;
        old_call = a.call.clone();
    }
    for (id, on) in changes { log(&format!("state {id} on={on}")); on_state(&id, on); }
    for ep in route { let ok = audio::set_listen(&ep, out.as_deref(), true); log(&format!("route {ep} -> {:?} ok={ok}", out)); }

    // calls: phone voice -> chosen output, chosen PC mic -> phone
    let want = if calls_on { call_want.map(|(phone, cap, ren)| Call { phone, cap, ren, mic: mic.clone(), out: out.clone() }) } else { None };
    let call_changed = want != old_call;
    if call_changed {
        log(&format!("call {} -> {}", old_call.as_ref().map(|c| c.phone.as_str()).unwrap_or("-"), want.as_ref().map(|c| c.phone.as_str()).unwrap_or("-")));
        if let Some(o) = &old_call {
            if want.as_ref().map(|w| w.mic != o.mic).unwrap_or(true) { audio::set_listen(&o.mic, None, false); }
        }
        if let Some(w) = &want {
            audio::set_listen(&w.cap, w.out.as_deref(), true);
            if !w.mic.is_empty() { audio::set_listen(&w.mic, Some(&w.ren), true); }
        }
        let mut a = app();
        a.cfg["callMic"] = json!(want.as_ref().map(|w| w.mic.clone()).unwrap_or_default());
        save_cfg(&a.cfg);
        a.call = want;
    }
    if lists_changed || call_changed { push(); }
}

// ---------- incoming calls from the phone app ("Phone Audio Link") ----------
fn link_msg(conn: u64, v: Value) {
    let t = s_of(&v["t"]);
    match t.as_str() {
        "hello" => { app().link_phone.insert(conn, s_of(&v["phone"])); }
        "call" => {
            let ring = {
                let mut a = app();
                if a.cfg["callPopup"] == false { return; }
                let id = s_of(&v["id"]);
                a.rings.retain(|r| r.id != id);
                let r = Ring {
                    id, conn, phone: a.link_phone.get(&conn).cloned().unwrap_or_default(), name: s_of(&v["name"]),
                    app: s_of(&v["app"]), video: v["video"] == true, tel: v["tel"] == true,
                };
                a.rings.push(r.clone());
                r
            };
            log(&format!("ring {} {} video={}", ring.app, ring.phone, ring.video));
            rings_changed();
        }
        "end" => { let id = s_of(&v["id"]); app().rings.retain(|r| r.id != id); rings_changed(); }
        _ => {}
    }
}
fn link_closed(conn: u64) {
    { let mut a = app(); a.link_phone.remove(&conn); a.rings.retain(|r| r.conn != conn); }
    rings_changed();
}
fn rings_json() -> Value {
    let a = app();
    json!({
        "lang": a.cfg["lang"],
        "rings": a.rings.iter().map(|r| json!({ "id": r.id, "phone": r.phone, "name": r.name, "app": r.app, "video": r.video, "tel": r.tel })).collect::<Vec<_>>(),
    })
}
// shows, updates or closes the small call popup in the corner of the screen
fn rings_changed() {
    let empty = app().rings.is_empty();
    let h = handle().clone();
    let h2 = h.clone();
    let _ = h.run_on_main_thread(move || {
        if let Some(w) = h2.get_webview_window("call") {
            if empty { let _ = w.destroy(); } else { let _ = w.emit("rings", rings_json()); }
            return;
        }
        if empty { return; }
        let (cw, ch) = (400.0, 132.0);
        let mut b = tauri::WebviewWindowBuilder::new(&h2, "call", tauri::WebviewUrl::App("call.html".into()))
            .title("Incoming call").inner_size(cw, ch).decorations(false).resizable(false).always_on_top(true)
            .skip_taskbar(true).focused(false).visible(true).shadow(true).background_color(tauri::window::Color(20, 23, 29, 255));
        if let Ok(Some(m)) = h2.primary_monitor() {
            let s = m.scale_factor();
            let (pos, size) = (m.position(), m.size());
            let x = pos.x as f64 / s + size.width as f64 / s - cw - 18.0;
            let y = pos.y as f64 / s + size.height as f64 / s - ch - 66.0;
            b = b.position(x, y);
        }
        let _ = b.build();
    });
}
#[tauri::command] fn get_rings() -> Value { rings_json() }
#[tauri::command] fn ring_action(id: String, act: String) {
    if act != "answer" && act != "decline" { return; }
    let r = { let mut a = app(); let r = a.rings.iter().find(|r| r.id == id).cloned(); a.rings.retain(|r| r.id != id); r };
    if let Some(r) = r {
        spawn(move || { let ok = link::send(r.conn, &json!({ "t": act, "id": r.id })); log(&format!("{act} -> {ok}")); });
    }
    rings_changed();
}

// ---------- window + tray ----------
fn show_win() {
    if let Some(w) = handle().get_webview_window("main") { let _ = w.unminimize(); let _ = w.show(); let _ = w.set_focus(); return; }
    make_window();
}
// The window only exists while it's open; closed to the tray the app uses just a few MB of memory.
fn make_window() {
    let h = handle().clone();
    let h2 = h.clone();
    let _ = h.run_on_main_thread(move || {
        if h2.get_webview_window("main").is_some() { return; }
        let Ok(w) = tauri::WebviewWindowBuilder::new(&h2, "main", tauri::WebviewUrl::App("index.html".into()))
            .title("Phone Audio").inner_size(860.0, 600.0).min_inner_size(760.0, 520.0).decorations(false).center()
            .background_color(tauri::window::Color(14, 16, 20, 255)).visible(true).focused(true).build() else { return };
        let w2 = w.clone();
        w.on_window_event(move |e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                if app().quitting { return; }
                api.prevent_close();
                let _ = w2.destroy();
            }
        });
    });
}

fn update_tray() {
    let Some(tray) = TRAY.get() else { return };
    let h = handle();
    let s = state_json();
    let phones = s["phones"].as_array().cloned().unwrap_or_default();
    let Ok(menu) = Menu::new(h) else { return };
    if phones.is_empty() {
        if let Ok(i) = MenuItem::with_id(h, "none", tr("none", ""), false, None::<&str>) { let _ = menu.append(&i); }
    }
    let mut on_names = vec![];
    for p in &phones {
        let (id, name, st) = (p["id"].as_str().unwrap_or(""), p["name"].as_str().unwrap_or(""), p["state"].as_str().unwrap_or(""));
        if st == "on" { on_names.push(name.to_string()); }
        let label = match st { "on" => tr("disconnect", name), "busy" => tr("busy", name), _ => tr("connect", name) };
        if let Ok(i) = MenuItem::with_id(h, format!("t:{id}"), label, st != "busy", None::<&str>) { let _ = menu.append(&i); }
    }
    if let Ok(sep) = PredefinedMenuItem::separator(h) { let _ = menu.append(&sep); }
    if let Ok(i) = MenuItem::with_id(h, "open", tr("open", ""), true, None::<&str>) { let _ = menu.append(&i); }
    if let Ok(i) = MenuItem::with_id(h, "quit", tr("quit", ""), true, None::<&str>) { let _ = menu.append(&i); }
    let tip = if on_names.is_empty() { "Phone Audio".to_string() } else { format!("Phone Audio — {}", on_names.join(", ")) };
    let tray = tray.clone();
    let _ = h.run_on_main_thread(move || { let _ = tray.set_menu(Some(menu)); let _ = tray.set_tooltip(Some(tip)); });
}

fn quit_app() {
    let (conns, call) = { let mut a = app(); a.quitting = true; (a.phones.values_mut().filter_map(|p| p.conn.take()).collect::<Vec<_>>(), a.call.take()) };
    if let Some(c) = call { audio::set_listen(&c.mic, None, false); let mut a = app(); a.cfg["callMic"] = json!(""); save_cfg(&a.cfg); }
    for c in conns { let _ = c.Close(); }
    if let Some(w) = WATCH.get() { let _ = w.Stop(); }
    handle().exit(0);
}

// ---------- commands from the window ----------
#[tauri::command] fn get_state() -> Value { state_json() }
#[tauri::command] fn connect_phone(id: String) { spawn(move || connect(&id)); }
#[tauri::command] fn disconnect_phone(id: String) { spawn(move || disconnect(&id)); }
#[tauri::command] fn set_phone(id: String, key: String, val: bool) {
    if key != "listen" && key != "autoStart" { return; }
    let on = {
        let mut a = app();
        if !a.cfg["phones"][&id].is_object() { a.cfg["phones"][&id] = json!({}); }
        a.cfg["phones"][&id][&key] = json!(val);
        save_cfg(&a.cfg);
        a.phones.get(&id).map(|p| p.on || p.busy).unwrap_or(false)
    };
    if key == "listen" {
        if val { spawn(move || { let _ = ensure_armed(&id); push(); }); }
        else if !on { drop_conn(&id); }
    }
    push();
}
#[tauri::command] fn set_global(key: String, val: bool) {
    if !["single", "startup", "calls", "callPopup"].contains(&key.as_str()) { return; }
    let extra: Vec<String> = {
        let mut a = app();
        a.cfg[&key] = json!(val);
        save_cfg(&a.cfg);
        if key == "single" && val {
            // keep only the phone that connected last
            let mut on: Vec<(u64, String)> = a.phones.iter().filter(|(_, p)| p.on).map(|(k, p)| (p.since, k.clone())).collect();
            on.sort();
            on.pop();
            on.into_iter().map(|x| x.1).collect()
        } else { vec![] }
    };
    if key == "startup" { set_startup(val); }
    for id in extra { spawn(move || disconnect(&id)); }
    if key == "calls" { spawn(poll); }
    push();
}
// which output the phone sound goes to / which mic is used in calls ("" = Windows default)
#[tauri::command] fn set_audio(key: String, id: String) {
    if key != "output" && key != "mic" { return; }
    { let mut a = app(); a.cfg[&key] = json!(id); save_cfg(&a.cfg); }
    spawn(poll);
    push();
}
#[tauri::command] fn set_lang(lang: String) {
    { let mut a = app(); a.cfg["lang"] = json!(if lang == "fa" { "fa" } else { "en" }); save_cfg(&a.cfg); }
    push();
}
#[tauri::command] fn open_settings(what: String) {
    let uri = if what == "sound" { "ms-settings:sound" } else { "ms-settings:bluetooth" };
    let _ = std::process::Command::new("explorer.exe").arg(uri).spawn();
}
#[tauri::command] fn win_action(what: String, window: tauri::WebviewWindow) {
    match what.as_str() { "min" => { let _ = window.minimize(); } "close" => { let _ = window.close(); } "drag" => { let _ = window.start_dragging(); } _ => {} }
}

fn main() {
    let cfg = load_cfg();
    let startup = cfg["startup"] != false;
    // if the app was closed during a call, the PC mic is still sending to the phone: undo that
    let left_mic = s_of(&cfg["callMic"]);
    APP.set(Mutex::new(App {
        cfg, phones: HashMap::new(), quitting: false, outputs: vec![], inputs: vec![], def_out: String::new(), def_in: String::new(),
        call: None, last_out: None, rings: vec![], link_phone: HashMap::new(),
    })).ok();
    let hidden = std::env::args().any(|a| a == "--hidden");

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_, args, _| {
            // "Phone Audio.exe --test-ring" shows a made-up incoming call, to check the popup
            if args.iter().any(|a| a == "--test-ring") {
                link_msg(0, json!({ "t": "call", "id": format!("test{}", now()), "name": "سارا 🌸 Sara さくら 사라", "app": "WhatsApp", "video": true, "tel": false }));
            } else { show_win(); }
        }))
        .invoke_handler(tauri::generate_handler![get_state, connect_phone, disconnect_phone, set_phone, set_global, set_audio, set_lang, open_settings, win_action, get_rings, ring_action])
        .setup(move |app_| {
            HANDLE.set(app_.handle().clone()).ok();
            set_startup(startup);
            let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png"))?;
            let tray = TrayIconBuilder::new().icon(icon).tooltip("Phone Audio").show_menu_on_left_click(false)
                .on_menu_event(|_, e| {
                    let id = e.id().as_ref().to_string();
                    if id == "open" { show_win(); }
                    else if id == "quit" { quit_app(); }
                    else if let Some(p) = id.strip_prefix("t:") {
                        let p = p.to_string();
                        let on = app().phones.get(&p).map(|x| x.on).unwrap_or(false);
                        spawn(move || if on { disconnect(&p) } else { connect(&p) });
                    }
                })
                .on_tray_icon_event(|_, e| { if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e { show_win(); } })
                .build(app_)?;
            TRAY.set(tray).ok();
            if !hidden { make_window(); }
            update_tray();
            spawn(move || {
                if !left_mic.is_empty() { audio::set_listen(&left_mic, None, false); let mut a = app(); a.cfg["callMic"] = json!(""); save_cfg(&a.cfg); }
                let _ = watch();
                match link::start(link_msg, link_closed) { Ok(()) => log("call link ready"), Err(e) => log(&format!("call link failed: {}", e.message())) }
                loop { poll(); thread::sleep(Duration::from_millis(1500)); }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Phone Audio failed to start")
        .run(|_, e| {
            // closing the window keeps the app running next to the clock; only "Quit" ends it
            if let tauri::RunEvent::ExitRequested { api, code, .. } = e { if code.is_none() { api.prevent_exit(); } }
        });
}
