package com.seaghostcreative.pdfworld;

import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.util.Log;

import androidx.core.content.FileProvider;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.OutputStreamWriter;
import java.io.Writer;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/**
 * Storage Access Framework bridge. PdfCraft's engine works with real file paths, so
 *
 * <ul>
 *   <li><b>open</b>: a picked or handed-over document is copied into the app's own files
 *       directory ({@code buka/<n>/<name>}, keeping its name for the tab title); the manifest line
 *       carries the source URI and whether it may be written back, so Save can update the original;</li>
 *   <li><b>save as</b>: {@code ACTION_CREATE_DOCUMENT} gives a destination URI; the engine writes a
 *       local copy and {@link #writeToUri} publishes its bytes there.</li>
 * </ul>
 *
 * <p>Called from Rust ({@code src/saf.rs}) on background threads. Pickers are posted to the UI
 * thread and the Rust side polls the {@code is*} flags; results travel through small files in
 * {@code filesDir} rather than JNI marshalling.
 */
public final class SafBridge {
    public static final int REQUEST_OPEN = 0x5AF;
    public static final int REQUEST_SAVE = 0x5B0;
    private static final String TAG = "PdfWorldSaf";
    private static final String OPEN_DIR = "buka";
    static final String OPEN_MANIFEST = "buka-manifest.txt";
    static final String HANDED_MANIFEST = "dibuka-manifest.txt";
    static final String SAVE_URI = "simpan-uri.txt";

    private static volatile boolean openDone = true;
    private static volatile boolean saveDone = true;
    private static int counter = 0;

    private SafBridge() {}

    static boolean indonesian() {
        String lang = Locale.getDefault().getLanguage();
        return "in".equals(lang) || "id".equals(lang);
    }

    static String t(String id, String en) {
        return indonesian() ? id : en;
    }

    private static void toast(Activity activity, String text) {
        activity.runOnUiThread(() -> android.widget.Toast.makeText(activity, text, android.widget.Toast.LENGTH_SHORT).show());
    }

    // ---------------------------------------------------------------- open

    /** The document picker for PDFs (and images, which PdfCraft turns into PDFs). Poll {@link #isOpenDone}. */
    public static void pickOpen(Activity activity, boolean many) {
        new File(activity.getFilesDir(), OPEN_MANIFEST).delete();
        openDone = false;
        activity.runOnUiThread(() -> {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.setType("*/*");
            intent.putExtra(Intent.EXTRA_MIME_TYPES, new String[] {
                "application/pdf", "image/*", "application/octet-stream", "application/x-pdf"});
            intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, many);
            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION
                    | Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                    | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
            try {
                activity.startActivityForResult(intent, REQUEST_OPEN);
            } catch (Exception e) {
                Log.w(TAG, "picker failed: " + e);
                openDone = true;
            }
        });
    }

    public static boolean isOpenDone() {
        return openDone;
    }

    // ---------------------------------------------------------------- save as

    /** Where a new file should go ({@code ACTION_CREATE_DOCUMENT}); the URI lands in {@code simpan-uri.txt}. */
    public static void pickSave(Activity activity, String name) {
        new File(activity.getFilesDir(), SAVE_URI).delete();
        saveDone = false;
        activity.runOnUiThread(() -> {
            Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.setType(mimeOf(name));
            intent.putExtra(Intent.EXTRA_TITLE, name);
            try {
                activity.startActivityForResult(intent, REQUEST_SAVE);
            } catch (Exception e) {
                Log.w(TAG, "save picker failed: " + e);
                saveDone = true;
            }
        });
    }

    public static boolean isSaveDone() {
        return saveDone;
    }

    /** The type of a file by its extension (anything unknown: any type). */
    static String mimeOf(String name) {
        String n = name.toLowerCase(Locale.ROOT);
        if (n.endsWith(".pdf")) return "application/pdf";
        if (n.endsWith(".jpg") || n.endsWith(".jpeg")) return "image/jpeg";
        if (n.endsWith(".png")) return "image/png";
        if (n.endsWith(".tif") || n.endsWith(".tiff")) return "image/tiff";
        if (n.endsWith(".webp")) return "image/webp";
        if (n.endsWith(".txt")) return "text/plain";
        if (n.endsWith(".html") || n.endsWith(".htm")) return "text/html";
        if (n.endsWith(".rtf")) return "application/rtf";
        if (n.endsWith(".docx")) return "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
        if (n.endsWith(".xlsx")) return "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
        if (n.endsWith(".pptx")) return "application/vnd.openxmlformats-officedocument.presentationml.presentation";
        if (n.endsWith(".csv")) return "text/csv";
        if (n.endsWith(".xml") || n.endsWith(".xfdf")) return "application/xml";
        if (n.endsWith(".fdf")) return "application/vnd.fdf";
        if (n.endsWith(".zip")) return "application/zip";
        return "application/octet-stream";
    }

    /** The chosen document for writing, emptied first ("wt"); a provider without "wt" gets "w". */
    private static OutputStream openTruncated(Activity activity, Uri uri) throws java.io.FileNotFoundException {
        try {
            return activity.getContentResolver().openOutputStream(uri, "wt");
        } catch (IllegalArgumentException | java.io.FileNotFoundException | UnsupportedOperationException e) {
            Log.i(TAG, "\"wt\" refused (" + e + "), writing with \"w\"");
            return activity.getContentResolver().openOutputStream(uri, "w");
        }
    }

    /** Copy the file at {@code path} over the document at {@code uri}; true when the bytes are in place. */
    public static boolean writeToUri(Activity activity, String path, String uri, boolean quiet) {
        try (InputStream in = new FileInputStream(path);
             OutputStream out = openTruncated(activity, Uri.parse(uri))) {
            if (out == null) {
                Log.w(TAG, "no output stream for " + uri);
                if (!quiet) toast(activity, t("Gagal menyimpan", "Couldn't save"));
                return false;
            }
            byte[] buffer = new byte[1 << 16];
            int read;
            while ((read = in.read(buffer)) > 0) {
                out.write(buffer, 0, read);
            }
            Log.i(TAG, "wrote " + path + " -> " + uri);
            if (!quiet) toast(activity, t("Tersimpan", "Saved"));
            return true;
        } catch (Exception e) {
            Log.w(TAG, "write failed: " + e);
            if (!quiet) toast(activity, t("Gagal menyimpan: ", "Couldn't save: ") + e.getMessage());
            return false;
        }
    }

    // ---------------------------------------------------------------- share

    /** Share a file of the app's own (a saved PDF) with another app. */
    public static boolean share(Activity activity, String path) {
        try {
            File file = new File(path);
            Uri uri = FileProvider.getUriForFile(activity, activity.getPackageName() + ".berkas", file);
            Intent send = new Intent(Intent.ACTION_SEND);
            send.setType(mimeOf(file.getName()));
            send.putExtra(Intent.EXTRA_STREAM, uri);
            send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            Intent chooser = Intent.createChooser(send, t("Bagikan", "Share"));
            activity.runOnUiThread(() -> {
                try {
                    activity.startActivity(chooser);
                } catch (Exception e) {
                    Log.w(TAG, "share failed: " + e);
                    toast(activity, t("Tidak bisa membagikan", "Couldn't share"));
                }
            });
            return true;
        } catch (Exception e) {
            Log.w(TAG, "share failed: " + e);
            toast(activity, t("Tidak bisa membagikan", "Couldn't share"));
            return false;
        }
    }

    // ---------------------------------------------------------------- handed over

    /**
     * Documents another app handed over ("Open with" / "Share"): copied off the UI thread, then
     * listed in {@code dibuka-manifest.txt} (written whole, then renamed), which the Rust side
     * watches and opens.
     */
    @SuppressWarnings("deprecation")
    public static void receive(Activity activity, Intent intent) {
        if (intent == null || intent.getAction() == null) {
            return;
        }
        List<Uri> uris = new ArrayList<>();
        String action = intent.getAction();
        if (Intent.ACTION_VIEW.equals(action) || Intent.ACTION_EDIT.equals(action)) {
            if (intent.getData() != null) uris.add(intent.getData());
        } else if (Intent.ACTION_SEND.equals(action)) {
            Uri uri = intent.getParcelableExtra(Intent.EXTRA_STREAM);
            if (uri != null) uris.add(uri);
        } else if (Intent.ACTION_SEND_MULTIPLE.equals(action)) {
            ArrayList<Uri> list = intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM);
            if (list != null) uris.addAll(list);
        }
        if (intent.getClipData() != null && uris.isEmpty()) {
            for (int i = 0; i < intent.getClipData().getItemCount(); i++) {
                Uri uri = intent.getClipData().getItemAt(i).getUri();
                if (uri != null) uris.add(uri);
            }
        }
        if (uris.isEmpty()) {
            return;
        }
        // Only an edit (or a view whose sender granted writing) may be written back.
        boolean editing = Intent.ACTION_EDIT.equals(action);
        Log.i(TAG, "handed over: " + uris.size() + " file(s) by " + action);
        new Thread(() -> {
            List<String> lines = new ArrayList<>();
            for (Uri uri : uris) {
                String line = copyIn(activity, uri, editing || canWrite(activity, uri));
                if (line != null) lines.add(line);
            }
            if (lines.isEmpty()) {
                toast(activity, t("Berkas tidak bisa dibuka", "The file couldn't be opened"));
                return;
            }
            File list = new File(activity.getFilesDir(), HANDED_MANIFEST);
            File part = new File(activity.getFilesDir(), HANDED_MANIFEST + ".part");
            synchronized (SafBridge.class) {
                StringBuilder text = new StringBuilder();
                if (list.exists()) {
                    try {
                        text.append(new String(java.nio.file.Files.readAllBytes(list.toPath()), StandardCharsets.UTF_8));
                    } catch (Exception e) {
                        Log.w(TAG, "cannot read " + list + ": " + e);
                    }
                }
                for (String line : lines) text.append(line).append('\n');
                if (!writeText(part, text.toString())) return;
                if (!part.renameTo(list)) Log.w(TAG, "cannot rename " + part);
            }
        }, "pdfworld-dibuka").start();
    }

    private static boolean canWrite(Activity activity, Uri uri) {
        if (!"content".equals(uri.getScheme())) return false;
        return activity.checkCallingOrSelfUriPermission(uri, Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
                == PackageManager.PERMISSION_GRANTED;
    }

    // ---------------------------------------------------------------- links

    /** Open an https URL in whatever handles it (Help / About buttons). */
    public static boolean openUrl(Activity activity, String url) {
        if (!url.startsWith("https://")) {
            return false;
        }
        activity.runOnUiThread(() -> {
            try {
                activity.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
            } catch (Exception e) {
                Log.w(TAG, "cannot open " + url + ": " + e);
            }
        });
        return true;
    }

    // ---------------------------------------------------------------- results

    /** Called from {@code MainActivity.onActivityResult} for both request codes. */
    public static void onResult(Activity activity, int requestCode, Intent data) {
        if (requestCode == REQUEST_SAVE) {
            String uri = data == null || data.getData() == null ? "" : data.getData().toString();
            writeText(new File(activity.getFilesDir(), SAVE_URI), uri);
            saveDone = true;
            Log.i(TAG, "save destination: " + uri);
            return;
        }
        List<Uri> uris = new ArrayList<>();
        if (data != null) {
            if (data.getClipData() != null) {
                for (int i = 0; i < data.getClipData().getItemCount(); i++) {
                    uris.add(data.getClipData().getItemAt(i).getUri());
                }
            } else if (data.getData() != null) {
                uris.add(data.getData());
            }
        }
        if (uris.isEmpty()) {
            writeText(new File(activity.getFilesDir(), OPEN_MANIFEST), "");
            openDone = true;
            return;
        }
        // Copying a large PDF takes a moment: off the UI thread.
        new Thread(() -> {
            StringBuilder text = new StringBuilder();
            try {
                for (Uri uri : uris) {
                    boolean writable = false;
                    try {
                        activity.getContentResolver().takePersistableUriPermission(uri,
                                Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
                        writable = true;
                    } catch (Exception e) {
                        writable = canWrite(activity, uri);
                    }
                    String line = copyIn(activity, uri, writable);
                    if (line != null) text.append(line).append('\n');
                }
            } finally {
                writeText(new File(activity.getFilesDir(), OPEN_MANIFEST), text.toString());
                openDone = true;
            }
        }, "pdfworld-buka").start();
    }

    private static boolean writeText(File file, String text) {
        try (Writer out = new OutputStreamWriter(new FileOutputStream(file), StandardCharsets.UTF_8)) {
            out.write(text);
            return true;
        } catch (Exception e) {
            Log.w(TAG, "cannot write " + file + ": " + e);
            return false;
        }
    }

    /** Copies {@code uri} into its own folder under {@code buka/}; the manifest line {@code path \t uri \t 1|0}. */
    private static synchronized String copyIn(Activity activity, Uri uri, boolean writable) {
        try {
            String name = displayName(activity, uri);
            File dir;
            do {
                counter++;
                dir = new File(new File(activity.getFilesDir(), OPEN_DIR), System.currentTimeMillis() + "-" + counter);
            } while (dir.exists());
            if (!dir.mkdirs()) {
                Log.w(TAG, "cannot create " + dir);
                return null;
            }
            File out = new File(dir, name);
            try (InputStream in = activity.getContentResolver().openInputStream(uri);
                 FileOutputStream sink = new FileOutputStream(out)) {
                if (in == null) {
                    return null;
                }
                byte[] buffer = new byte[1 << 16];
                int read;
                while ((read = in.read(buffer)) > 0) {
                    sink.write(buffer, 0, read);
                }
            }
            Log.i(TAG, "copied " + uri + " -> " + out.getAbsolutePath() + (writable ? " (writable)" : ""));
            return out.getAbsolutePath() + "\t" + uri + "\t" + (writable ? "1" : "0");
        } catch (Exception e) {
            Log.w(TAG, "copy failed for " + uri + ": " + e);
            return null;
        }
    }

    private static String displayName(Activity activity, Uri uri) {
        try (Cursor cursor = activity.getContentResolver().query(uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                String name = cursor.getString(0);
                if (name != null && !name.isEmpty()) {
                    return name.replace('/', '_').replace('\t', ' ').replace('\n', ' ');
                }
            }
        } catch (Exception e) {
            Log.w(TAG, "display name lookup failed: " + e);
        }
        String fallback = uri.getLastPathSegment();
        if (fallback == null || fallback.isEmpty()) return "dokumen.pdf";
        fallback = fallback.replace('/', '_').replace('\t', ' ').replace(':', '_');
        return fallback.contains(".") ? fallback : fallback + ".pdf";
    }
}
