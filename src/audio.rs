#![allow(non_snake_case)]
// Windows audio devices + "Listen to this device" routing.
// When a phone connects, Windows makes a hidden recording device for it ("<phone> A2DP SNK") and the
// Windows audio service plays it with "Listen to this device". Changing that setting's "play through"
// device sends the phone's sound to any output, with no extra work for this app.
// Calls use the same trick: the phone's Hands-Free input -> chosen output, chosen PC mic -> phone's Hands-Free output.
use std::ffi::c_void;
use windows::core::{interface, IUnknown, IUnknown_Vtbl, GUID, HRESULT, PCWSTR};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

#[derive(Clone, Debug)]
pub struct Ep { pub id: String, pub name: String, pub dev: String, pub active: bool }

/// every audio endpoint Windows knows (render = outputs, otherwise inputs), read from the registry (cheap, no admin needed)
pub fn list(render: bool) -> Vec<Ep> {
    let (flow, prefix) = if render { ("Render", "{0.0.0.00000000}.") } else { ("Capture", "{0.0.1.00000000}.") };
    let Ok(root) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(format!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\MMDevices\\Audio\\{flow}")) else { return vec![] };
    let mut out = vec![];
    for g in root.enum_keys().flatten() {
        let Ok(k) = root.open_subkey(&g) else { continue };
        let st: u32 = k.get_value("DeviceState").unwrap_or(0);
        let Ok(p) = k.open_subkey("Properties") else { continue };
        let desc: String = p.get_value("{a45c254e-df1c-4efd-8020-67d146a850e0},2").unwrap_or_default();
        let dev: String = p.get_value("{b3f8fa53-0004-438e-9003-51a46e139bfc},6").unwrap_or_default();
        if dev.is_empty() { continue; }
        let name = if desc.is_empty() { dev.clone() } else { format!("{desc} ({dev})") };
        out.push(Ep { id: format!("{prefix}{}", g.to_lowercase()), name, dev, active: st == 1 });
    }
    out
}

pub fn is_phone_dev(dev: &str) -> bool { dev.ends_with(" A2DP SNK") || dev.contains("Hands-Free") }

/// "\\?\SWD#MMDEVAPI#{0.0.0.00000000}.{guid}#{...}" -> "{0.0.0.00000000}.{guid}"
pub fn short_id(s: &str) -> String { s.split('#').find(|p| p.starts_with("{0.0.")).unwrap_or("").to_lowercase() }

#[repr(C)] struct PK { g: GUID, pid: u32 }
#[repr(C)] struct PV { vt: u16, r: [u16; 3], val: usize, pad: usize }

#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn r0(&self) -> HRESULT; fn r1(&self) -> HRESULT; fn r2(&self) -> HRESULT; fn r3(&self) -> HRESULT;
    fn r4(&self) -> HRESULT; fn r5(&self) -> HRESULT; fn r6(&self) -> HRESULT; fn r7(&self) -> HRESULT;
    fn GetPropertyValue(&self, id: PCWSTR, fx: i32, key: *const c_void, pv: *mut c_void) -> HRESULT;
    fn SetPropertyValue(&self, id: PCWSTR, fx: i32, key: *const c_void, pv: *const c_void) -> HRESULT;
}
const CLSID_POLICY: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
const LISTEN: GUID = GUID::from_u128(0x24dbb0fc_9311_4b3d_9cf0_18ff155639d4);

/// Sets "Listen to this device" of input `src`: play through `target` (None = Windows default output), on or off.
pub fn set_listen(src: &str, target: Option<&str>, on: bool) -> bool {
    let Ok(pc) = (unsafe { CoCreateInstance::<_, IPolicyConfig>(&CLSID_POLICY, None, CLSCTX_ALL) }) else { return false };
    let src_w: Vec<u16> = src.encode_utf16().chain([0]).collect();
    let tgt_w: Vec<u16> = target.unwrap_or("").encode_utf16().chain([0]).collect();
    let k0 = PK { g: LISTEN, pid: 0 };
    let k1 = PK { g: LISTEN, pid: 1 };
    let v0 = if target.is_some() { PV { vt: 31, r: [0; 3], val: tgt_w.as_ptr() as usize, pad: 0 } } else { PV { vt: 0, r: [0; 3], val: 0, pad: 0 } };
    let off = PV { vt: 11, r: [0; 3], val: 0, pad: 0 };
    let onv = PV { vt: 11, r: [0; 3], val: 0xFFFF, pad: 0 };
    let id = PCWSTR(src_w.as_ptr());
    let p = |x: &PK| x as *const PK as *const c_void;
    let v = |x: &PV| x as *const PV as *const c_void;
    unsafe {
        let a = pc.SetPropertyValue(id, 0, p(&k0), v(&v0));
        // switching listening off and on makes Windows use the new device right away
        let _ = pc.SetPropertyValue(id, 0, p(&k1), v(&off));
        if on { let _ = pc.SetPropertyValue(id, 0, p(&k1), v(&onv)); }
        a.is_ok()
    }
}
