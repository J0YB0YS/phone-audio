package dev.hooman.phoneaudio.link;

import android.annotation.SuppressLint;
import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothClass;
import android.bluetooth.BluetoothDevice;
import android.bluetooth.BluetoothManager;
import android.bluetooth.BluetoothSocket;
import android.content.Context;
import android.content.SharedPreferences;
import android.provider.Settings;
import android.util.Log;

import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * Bluetooth link to the Phone Audio app on the PC (already paired with this phone).
 * It only connects while a call is ringing, so it costs no battery the rest of the time.
 * Messages are one JSON object per line, UTF-8 (names in any language and emoji are fine).
 */
final class Link {
    static final UUID SERVICE = UUID.fromString("7a3f6c52-2d1e-4b8a-9c41-0f5e8d2b6a19");
    private static final String TAG = "PhoneAudioLink";
    private static final ExecutorService q = Executors.newSingleThreadExecutor();
    private static BluetoothSocket sock;
    private static OutputStream out;
    static volatile String pcName = null;

    interface OnCommand { void run(JSONObject cmd); }
    static volatile OnCommand onCommand;

    /** sends one message; connects first if needed. done(true/false) is called on the link thread. */
    static void send(Context c, JSONObject msg, java.util.function.Consumer<Boolean> done) {
        final Context app = c.getApplicationContext();
        q.execute(() -> {
            boolean ok = false;
            for (int i = 0; i < 2 && !ok; i++) {
                if (ensure(app)) {
                    try {
                        out.write((msg.toString() + "\n").getBytes(StandardCharsets.UTF_8));
                        out.flush();
                        ok = true;
                    } catch (Exception e) { Log.w(TAG, "write failed", e); closeNow(); }
                }
            }
            if (done != null) done.accept(ok);
        });
    }

    static void close() { q.execute(Link::closeNow); }

    private static void closeNow() {
        try { if (sock != null) sock.close(); } catch (Exception ignored) {}
        sock = null;
        out = null;
    }

    @SuppressLint("MissingPermission")
    private static boolean ensure(Context c) {
        if (sock != null && sock.isConnected() && out != null) return true;
        closeNow();
        BluetoothManager bm = c.getSystemService(BluetoothManager.class);
        BluetoothAdapter ad = bm == null ? null : bm.getAdapter();
        if (ad == null || !ad.isEnabled()) return false;
        SharedPreferences sp = c.getSharedPreferences("link", Context.MODE_PRIVATE);
        String last = sp.getString("pc", "");
        List<BluetoothDevice> pcs = new ArrayList<>();
        try {
            for (BluetoothDevice d : ad.getBondedDevices()) {
                BluetoothClass bc = d.getBluetoothClass();
                boolean computer = bc != null && bc.getMajorDeviceClass() == BluetoothClass.Device.Major.COMPUTER;
                if (!computer) continue;
                if (d.getAddress().equals(last)) pcs.add(0, d); else pcs.add(d);
            }
        } catch (SecurityException e) { return false; }
        try { ad.cancelDiscovery(); } catch (SecurityException ignored) {}
        for (BluetoothDevice d : pcs) {
            try {
                BluetoothSocket s = d.createRfcommSocketToServiceRecord(SERVICE);
                s.connect();
                sock = s;
                out = s.getOutputStream();
                sp.edit().putString("pc", d.getAddress()).apply();
                String n = d.getName();
                pcName = n == null ? d.getAddress() : n;
                startReader(s);
                JSONObject hello = new JSONObject();
                hello.put("t", "hello");
                hello.put("phone", phoneName(c));
                out.write((hello.toString() + "\n").getBytes(StandardCharsets.UTF_8));
                out.flush();
                return true;
            } catch (Exception e) {
                Log.i(TAG, "no Phone Audio on " + d.getAddress() + ": " + e.getMessage());
                closeNow();
            }
        }
        return false;
    }

    private static void startReader(BluetoothSocket s) {
        Thread t = new Thread(() -> {
            try (BufferedReader r = new BufferedReader(new InputStreamReader(s.getInputStream(), StandardCharsets.UTF_8))) {
                String line;
                while ((line = r.readLine()) != null) {
                    try {
                        JSONObject cmd = new JSONObject(line);
                        OnCommand h = onCommand;
                        if (h != null) h.run(cmd);
                    } catch (Exception e) { Log.w(TAG, "bad message", e); }
                }
            } catch (Exception ignored) {
            }
        }, "link-reader");
        t.setDaemon(true);
        t.start();
    }

    static String phoneName(Context c) {
        String n = null;
        try { n = Settings.Global.getString(c.getContentResolver(), Settings.Global.DEVICE_NAME); } catch (Exception ignored) {}
        return n == null || n.isEmpty() ? android.os.Build.MODEL : n;
    }
}
