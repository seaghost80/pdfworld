package com.seaghostcreative.pdfworld;

import com.google.androidgamesdk.GameActivity;

import android.content.Intent;
import android.os.Bundle;

public class MainActivity extends GameActivity {

    static {
        // Loads the Rust cdylib (the AndroidManifest's android.app.lib_name=main).
        System.loadLibrary("main");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        // Opened from a file manager ("Open with PdfWorld" / "Share"): a recreated activity already
        // took its intent the first time.
        if (savedInstanceState == null) {
            SafBridge.receive(this, getIntent());
        }
    }

    /** PdfWorld is singleTask: a PDF opened from another app while PdfWorld runs arrives here. */
    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        SafBridge.receive(this, intent);
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == SafBridge.REQUEST_OPEN || requestCode == SafBridge.REQUEST_SAVE) {
            SafBridge.onResult(this, requestCode, resultCode == RESULT_OK ? data : null);
        }
    }

    /*
     * Rust calls these instance methods: calling a method on an object we already hold needs no
     * class lookup, which a natively attached thread cannot do for application classes. Bulk data
     * travels through files in filesDir, not JNI.
     */

    public void safPickOpen(boolean many) {
        SafBridge.pickOpen(this, many);
    }

    public boolean safOpenDone() {
        return SafBridge.isOpenDone();
    }

    public void safPickSave(String name) {
        SafBridge.pickSave(this, name);
    }

    public boolean safSaveDone() {
        return SafBridge.isSaveDone();
    }

    public boolean safWriteUri(String path, String uri, boolean quiet) {
        return SafBridge.writeToUri(this, path, uri, quiet);
    }

    public boolean safShare(String path) {
        return SafBridge.share(this, path);
    }

    public boolean safOpenUrl(String url) {
        return SafBridge.openUrl(this, url);
    }

    /** One line of text in a system dialog; the answer lands in filesDir/text-prompt.txt. */
    public void askText(String title, String initial) {
        TextPrompt.ask(this, title, initial);
    }

    public boolean askTextDone() {
        return TextPrompt.isDone();
    }

    /**
     * Fetch a small text over HTTPS (the website build's update announcement) on a thread of its
     * own; the body lands in {@code filesDir/<file>} (written whole, then renamed), nothing on failure.
     */
    public void ambilTeks(String url, String file) {
        new Thread(() -> {
            java.net.HttpURLConnection conn = null;
            try {
                conn = (java.net.HttpURLConnection) new java.net.URL(url).openConnection();
                conn.setConnectTimeout(10000);
                conn.setReadTimeout(15000);
                conn.setUseCaches(false);
                conn.setRequestProperty("Cache-Control", "no-cache");
                if (conn.getResponseCode() != 200) return;
                java.io.ByteArrayOutputStream body = new java.io.ByteArrayOutputStream();
                try (java.io.InputStream in = conn.getInputStream()) {
                    byte[] buffer = new byte[8192];
                    int read;
                    while ((read = in.read(buffer)) > 0) {
                        body.write(buffer, 0, read);
                        if (body.size() > 64 * 1024) return;
                    }
                }
                java.io.File out = new java.io.File(getFilesDir(), file);
                java.io.File part = new java.io.File(getFilesDir(), file + ".part");
                try (java.io.FileOutputStream sink = new java.io.FileOutputStream(part)) {
                    sink.write(body.toByteArray());
                }
                if (!part.renameTo(out)) android.util.Log.w("PdfWorld", "cannot rename " + part);
            } catch (Exception e) {
                android.util.Log.i("PdfWorld", "fetch failed: " + e);
            } finally {
                if (conn != null) conn.disconnect();
            }
        }, "pdfworld-ambil").start();
    }

    /** The device's language is Indonesian (the first-run interface language). */
    public boolean bahasaIndonesia() {
        return SafBridge.indonesian();
    }

    /**
     * The native loop has ended (Exit): close this activity and its task, then end the process so
     * the next launch starts a fresh native loop instead of resuming a dead screen.
     */
    public void keluar() {
        runOnUiThread(() -> {
            finishAndRemoveTask();
            new android.os.Handler(android.os.Looper.getMainLooper())
                    .postDelayed(() -> android.os.Process.killProcess(android.os.Process.myPid()), 300);
        });
    }
}
