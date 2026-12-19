package dev.hooman.phoneaudio.link;

import android.Manifest;
import android.app.ActivityOptions;
import android.app.Notification;
import android.app.PendingIntent;
import android.app.Person;
import android.content.Context;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;
import android.telecom.TelecomManager;
import android.util.Log;

import org.json.JSONObject;

import java.util.HashMap;
import java.util.Locale;
import java.util.Map;

/**
 * Watches notifications for ringing calls (phone, WhatsApp, Telegram, Instagram...), sends them to the PC,
 * and presses Answer / Decline when the PC says so.
 */
@SuppressWarnings("deprecation")
public class CallListener extends NotificationListenerService {
    private static final String TAG = "PhoneAudioLink";
    private static final int CALL_INCOMING = 1, CALL_ONGOING = 2, CALL_SCREENING = 3;
    private final Map<String, StatusBarNotification> ringing = new HashMap<>();
    private final Handler main = new Handler(Looper.getMainLooper());
    static volatile CallListener me;

    @Override public void onListenerConnected() {
        me = this;
        Link.onCommand = cmd -> main.post(() -> command(cmd));
    }
    @Override public void onListenerDisconnected() { if (me == this) me = null; }

    @Override public void onNotificationPosted(StatusBarNotification sbn) {
        try { handle(sbn); } catch (Exception e) { Log.w(TAG, "handle", e); }
    }

    @Override public void onNotificationRemoved(StatusBarNotification sbn) {
        if (ringing.remove(sbn.getKey()) != null) sendEnd(sbn.getKey());
    }

    private void handle(StatusBarNotification sbn) throws Exception {
        Notification n = sbn.getNotification();
        Bundle x = n.extras;
        int type = x.getInt(Notification.EXTRA_CALL_TYPE, 0);
        boolean isCall = type != 0 || Notification.CATEGORY_CALL.equals(n.category);
        if (!isCall) return;
        String key = sbn.getKey();
        boolean incoming = type == CALL_INCOMING || type == CALL_SCREENING || (type == 0 && looksIncoming(n));
        if (!incoming) {
            // answered somewhere or became an ongoing call: the PC popup can go away
            if (ringing.remove(key) != null) sendEnd(key);
            return;
        }
        boolean isNew = !ringing.containsKey(key);
        ringing.put(key, sbn);
        if (!isNew) return;

        String pkg = sbn.getPackageName();
        String name = null;
        Person p = (Person) x.getParcelable(Notification.EXTRA_CALL_PERSON);
        if (p != null && p.getName() != null) name = p.getName().toString();
        if (name == null || name.isEmpty()) name = str(x.getCharSequence(Notification.EXTRA_TITLE));
        String text = str(x.getCharSequence(Notification.EXTRA_TEXT));
        boolean video = x.getBoolean(Notification.EXTRA_CALL_IS_VIDEO, false) || looksVideo(text) || looksVideo(str(x.getCharSequence(Notification.EXTRA_SUB_TEXT)));
        boolean tel = isPhoneApp(pkg);

        JSONObject m = new JSONObject();
        m.put("t", "call");
        m.put("id", key);
        m.put("name", name);
        m.put("text", text);
        m.put("app", tel ? "Phone" : appLabel(pkg));
        m.put("pkg", pkg);
        m.put("video", video);
        m.put("tel", tel);
        Link.send(this, m, null);
    }

    private void sendEnd(String key) {
        try {
            JSONObject m = new JSONObject();
            m.put("t", "end");
            m.put("id", key);
            Link.send(this, m, ok -> { if (ringing.isEmpty()) Link.close(); });
        } catch (Exception ignored) {}
    }

    /** "answer" or "decline" from the PC */
    private void command(JSONObject cmd) {
        String t = cmd.optString("t"), id = cmd.optString("id");
        StatusBarNotification sbn = ringing.get(id);
        if (sbn == null || !(t.equals("answer") || t.equals("decline"))) return;
        boolean answer = t.equals("answer");
        Notification n = sbn.getNotification();
        boolean done = false;
        // normal phone calls: Android's own call controls are the most reliable
        if (isPhoneApp(sbn.getPackageName()) && checkSelfPermission(Manifest.permission.ANSWER_PHONE_CALLS) == PackageManager.PERMISSION_GRANTED) {
            try {
                TelecomManager tm = getSystemService(TelecomManager.class);
                if (answer) tm.acceptRingingCall(); else done = tm.endCall();
                done = true;
            } catch (Exception e) { Log.w(TAG, "telecom", e); }
        }
        // other apps (WhatsApp, Telegram...): press the notification's own Answer / Decline
        if (!done) {
            PendingIntent pi = (PendingIntent) n.extras.getParcelable(answer ? Notification.EXTRA_ANSWER_INTENT : Notification.EXTRA_DECLINE_INTENT);
            if (pi == null && !answer) pi = (PendingIntent) n.extras.getParcelable(Notification.EXTRA_HANG_UP_INTENT);
            if (pi == null) pi = findAction(n, answer);
            if (pi != null) done = fire(pi);
        }
        Log.i(TAG, t + " " + id + " -> " + done);
    }

    private boolean fire(PendingIntent pi) {
        try {
            Bundle opts = null;
            if (Build.VERSION.SDK_INT >= 34) {
                ActivityOptions ao = ActivityOptions.makeBasic();
                ao.setPendingIntentBackgroundActivityStartMode(ActivityOptions.MODE_BACKGROUND_ACTIVITY_START_ALLOWED);
                opts = ao.toBundle();
            }
            pi.send(this, 0, null, null, null, null, opts);
            return true;
        } catch (Exception e) { Log.w(TAG, "fire", e); return false; }
    }

    private static PendingIntent findAction(Notification n, boolean answer) {
        if (n.actions == null) return null;
        for (Notification.Action a : n.actions) {
            String s = str(a.title).toLowerCase(Locale.ROOT);
            boolean yes = s.contains("answer") || s.contains("accept") || s.contains("پاسخ") || s.contains("جواب") || s.contains("応答") || s.contains("받기");
            boolean no = s.contains("decline") || s.contains("reject") || s.contains("dismiss") || s.contains("hang up") || s.contains("رد") || s.contains("拒否") || s.contains("거절");
            if (answer ? yes : no) return a.actionIntent;
        }
        return null;
    }

    private static boolean looksIncoming(Notification n) {
        if (n.fullScreenIntent != null) return true;
        return findAction(n, true) != null;
    }

    private static boolean looksVideo(String s) {
        String l = s.toLowerCase(Locale.ROOT);
        return l.contains("video") || l.contains("تصویری") || l.contains("ویدیو") || l.contains("ビデオ") || l.contains("영상");
    }

    static boolean isPhoneApp(String pkg) {
        return pkg.contains("incallui") || pkg.equals("com.android.server.telecom") || pkg.contains("dialer") || pkg.equals("com.android.phone");
    }

    private String appLabel(String pkg) {
        try {
            PackageManager pm = getPackageManager();
            ApplicationInfo ai = pm.getApplicationInfo(pkg, 0);
            return pm.getApplicationLabel(ai).toString();
        } catch (Exception e) { return pkg; }
    }

    private static String str(CharSequence c) { return c == null ? "" : c.toString(); }

    /** a fake call, so the user can check the PC popup without anyone calling */
    static void sendTest(Context c, java.util.function.Consumer<Boolean> done) {
        try {
            JSONObject m = new JSONObject();
            m.put("t", "call");
            m.put("id", "test");
            m.put("name", "Test ✨ تست");
            m.put("text", "");
            m.put("app", "Phone Audio Link");
            m.put("pkg", "test");
            m.put("video", false);
            m.put("tel", false);
            Link.send(c, m, done);
        } catch (Exception e) { done.accept(false); }
    }
}
