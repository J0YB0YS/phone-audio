// Bluetooth service that the "Phone Audio Link" app on the phone connects to when a call is ringing.
// Messages are one JSON object per line (UTF-8), both ways.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use windows::core::GUID;
use windows::Devices::Bluetooth::Rfcomm::{RfcommServiceId, RfcommServiceProvider};
use windows::Foundation::TypedEventHandler;
use windows::Networking::Sockets::{SocketProtectionLevel, StreamSocket, StreamSocketListener, StreamSocketListenerConnectionReceivedEventArgs};
use windows::Storage::Streams::{DataReader, DataWriter, InputStreamOptions};

const SERVICE: GUID = GUID::from_u128(0x7a3f6c52_2d1e_4b8a_9c41_0f5e8d2b6a19);

struct Svc { _provider: RfcommServiceProvider, _listener: StreamSocketListener }
static SVC: OnceLock<Svc> = OnceLock::new();
static WRITERS: OnceLock<Mutex<HashMap<u64, DataWriter>>> = OnceLock::new();
static NEXT: Mutex<u64> = Mutex::new(1);

fn writers() -> std::sync::MutexGuard<'static, HashMap<u64, DataWriter>> {
    WRITERS.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner())
}

/// Starts the service. `on_msg(conn, json)` gets every message; `on_close(conn)` when a phone goes away.
pub fn start(on_msg: fn(u64, serde_json::Value), on_close: fn(u64)) -> windows::core::Result<()> {
    let id = RfcommServiceId::FromUuid(SERVICE)?;
    let provider = RfcommServiceProvider::CreateAsync(&id)?.get()?;
    let listener = StreamSocketListener::new()?;
    listener.ConnectionReceived(&TypedEventHandler::new(move |_, a: &Option<StreamSocketListenerConnectionReceivedEventArgs>| {
        if let Some(a) = a {
            let s = a.Socket()?;
            std::thread::spawn(move || { super::mta(); serve(s, on_msg, on_close); });
        }
        Ok(())
    }))?;
    listener.BindServiceNameWithProtectionLevelAsync(&id.AsString()?, SocketProtectionLevel::BluetoothEncryptionAllowNullAuthentication)?.get()?;
    // service name shown to phones (SDP attribute 0x100)
    let w = DataWriter::new()?;
    let name = "Phone Audio";
    w.WriteByte(0x25)?;
    w.WriteByte(name.len() as u8)?;
    w.WriteBytes(name.as_bytes())?;
    provider.SdpRawAttributes()?.Insert(0x100, &w.DetachBuffer()?)?;
    provider.StartAdvertising(&listener)?;
    SVC.set(Svc { _provider: provider, _listener: listener }).ok();
    Ok(())
}

fn serve(s: StreamSocket, on_msg: fn(u64, serde_json::Value), on_close: fn(u64)) {
    let conn = { let mut n = NEXT.lock().unwrap_or_else(|e| e.into_inner()); *n += 1; *n };
    let run = || -> windows::core::Result<()> {
        let r = DataReader::CreateDataReader(&s.InputStream()?)?;
        r.SetInputStreamOptions(InputStreamOptions::Partial)?;
        writers().insert(conn, DataWriter::CreateDataWriter(&s.OutputStream()?)?);
        let mut buf: Vec<u8> = vec![];
        loop {
            let n = r.LoadAsync(4096)?.get()?;
            if n == 0 { break; }
            let mut chunk = vec![0u8; n as usize];
            r.ReadBytes(&mut chunk)?;
            buf.extend_from_slice(&chunk);
            while let Some(i) = buf.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = buf.drain(..=i).collect();
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&line[..line.len() - 1]) { on_msg(conn, v); }
            }
        }
        Ok(())
    };
    let _ = run();
    writers().remove(&conn);
    let _ = s.Close();
    on_close(conn);
}

/// sends one message to a phone; false if it's gone
pub fn send(conn: u64, msg: &serde_json::Value) -> bool {
    let w = writers().get(&conn).cloned();
    let Some(w) = w else { return false };
    let line = format!("{msg}\n");
    (|| -> windows::core::Result<()> { w.WriteBytes(line.as_bytes())?; w.StoreAsync()?.get()?; Ok(()) })().is_ok()
}
