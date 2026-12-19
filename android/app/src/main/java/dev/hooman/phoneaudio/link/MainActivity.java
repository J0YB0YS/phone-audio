package dev.hooman.phoneaudio.link;

import android.Manifest;
import android.app.Activity;
import android.content.ComponentName;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.os.PowerManager;
import android.provider.Settings;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

/** One simple screen: what the app needs, with an Allow button for each, and a test button. */
public class MainActivity extends Activity {
    private LinearLayout list;
    private TextView pc, status;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        getWindow().setStatusBarColor(0xFF0E1014);
        getWindow().setNavigationBarColor(0xFF0E1014);
        ScrollView sv = new ScrollView(this);
        sv.setBackgroundColor(0xFF0E1014);
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        int p = dp(20);
        root.setPadding(p, dp(36), p, p);
        sv.addView(root);

        TextView title = text(getString(R.string.app_name), 22, Color.WHITE);
        title.setTypeface(null, android.graphics.Typeface.BOLD);
        root.addView(title);
        TextView intro = text(getString(R.string.intro), 14, 0xFF8D94A3);
        intro.setPadding(0, dp(8), 0, dp(18));
        root.addView(intro);

        list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        root.addView(list);

        Button test = button(getString(R.string.test), 0xFF4F7CFF);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, dp(52));
        lp.topMargin = dp(18);
        root.addView(test, lp);
        status = text("", 13, 0xFF8D94A3);
        status.setPadding(0, dp(10), 0, 0);
        root.addView(status);
        pc = text("", 13, 0xFF8D94A3);
        pc.setPadding(0, dp(4), 0, 0);
        root.addView(pc);
        test.setOnClickListener(v -> {
            status.setText("…");
            CallListener.sendTest(this, ok -> runOnUiThread(() -> {
                status.setText(ok ? R.string.test_sent : R.string.test_fail);
                refresh();
            }));
        });
        setContentView(sv);
    }

    @Override protected void onResume() { super.onResume(); refresh(); }

    private void refresh() {
        list.removeAllViews();
        row(getString(R.string.p_notif), notifOk(), v -> startActivity(new Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)));
        row(getString(R.string.p_bt), granted(Manifest.permission.BLUETOOTH_CONNECT), v -> requestPermissions(new String[]{Manifest.permission.BLUETOOTH_CONNECT}, 1));
        row(getString(R.string.p_calls), granted(Manifest.permission.ANSWER_PHONE_CALLS),
                v -> requestPermissions(new String[]{Manifest.permission.ANSWER_PHONE_CALLS, Manifest.permission.READ_PHONE_STATE}, 2));
        PowerManager pm = getSystemService(PowerManager.class);
        row(getString(R.string.p_battery), pm.isIgnoringBatteryOptimizations(getPackageName()),
                v -> startActivity(new Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:" + getPackageName()))));
        pc.setText(Link.pcName == null ? getString(R.string.pc_none) : getString(R.string.pc, Link.pcName));
    }

    @Override public void onRequestPermissionsResult(int c, String[] p, int[] r) { refresh(); }

    private boolean granted(String perm) { return checkSelfPermission(perm) == PackageManager.PERMISSION_GRANTED; }

    private boolean notifOk() {
        String s = Settings.Secure.getString(getContentResolver(), "enabled_notification_listeners");
        return s != null && s.contains(new ComponentName(this, CallListener.class).flattenToString());
    }

    private void row(String label, boolean ok, View.OnClickListener allow) {
        LinearLayout r = new LinearLayout(this);
        r.setGravity(Gravity.CENTER_VERTICAL);
        r.setPadding(dp(14), dp(12), dp(14), dp(12));
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(0xFF14171D);
        bg.setCornerRadius(dp(12));
        r.setBackground(bg);
        TextView t = text(label, 15, Color.WHITE);
        r.addView(t, new LinearLayout.LayoutParams(0, -2, 1));
        if (ok) {
            r.addView(text(getString(R.string.ok), 20, 0xFF3DD68C));
        } else {
            Button btn = button(getString(R.string.allow), 0xFF4F7CFF);
            btn.setOnClickListener(allow);
            r.addView(btn, new LinearLayout.LayoutParams(-2, dp(40)));
        }
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.bottomMargin = dp(8);
        list.addView(r, lp);
    }

    private TextView text(String s, int sp, int color) {
        TextView t = new TextView(this);
        t.setText(s);
        t.setTextSize(sp);
        t.setTextColor(color);
        return t;
    }

    private Button button(String s, int color) {
        Button b = new Button(this);
        b.setText(s);
        b.setAllCaps(false);
        b.setTextColor(Color.WHITE);
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(color);
        bg.setCornerRadius(dp(10));
        b.setBackground(bg);
        b.setPadding(dp(16), 0, dp(16), 0);
        return b;
    }

    private int dp(int v) { return Math.round(v * getResources().getDisplayMetrics().density); }
}
