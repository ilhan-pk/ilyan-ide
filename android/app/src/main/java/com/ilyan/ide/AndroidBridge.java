package com.ilyan.ide;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;

import androidx.core.content.FileProvider;

import java.io.File;
import java.util.Locale;

/**
 * JNI bridge called from Rust (see src/runner.rs).
 * The Rust core loads this class through the Activity classloader.
 */
public final class AndroidBridge {
    private AndroidBridge() {
    }

    public static String runJava(String source, String className) {
        return JavaRunner.run(source, className);
    }

    public static String compileJava(String source, String className) {
        return JavaRunner.compile(source, className);
    }

    public static String openFile(Object activityObj, String path) {
        try {
            Activity activity = (Activity) activityObj;
            File file = new File(path);
            if (!file.exists()) {
                return "File not found: " + path;
            }
            Uri uri = FileProvider.getUriForFile(activity, "com.ilyan.ide.fileprovider", file);
            Intent intent = new Intent(Intent.ACTION_VIEW);
            intent.setDataAndType(uri, mimeFor(file.getName()));
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_GRANT_READ_URI_PERMISSION);
            activity.runOnUiThread(() -> {
                try {
                    activity.startActivity(intent);
                } catch (Exception ignored) {
                    // Last-resort: nothing sensible to surface to Rust here.
                }
            });
            return "Opened in browser: " + file.getName();
        } catch (Exception e) {
            return "Could not open browser: " + e.getMessage();
        }
    }

    private static String mimeFor(String name) {
        String lower = name.toLowerCase(Locale.ROOT);
        if (lower.endsWith(".html") || lower.endsWith(".htm")) return "text/html";
        if (lower.endsWith(".css")) return "text/css";
        if (lower.endsWith(".js")) return "text/javascript";
        if (lower.endsWith(".txt") || lower.endsWith(".md")) return "text/plain";
        if (lower.endsWith(".png")) return "image/png";
        if (lower.endsWith(".jpg") || lower.endsWith(".jpeg")) return "image/jpeg";
        if (lower.endsWith(".json")) return "application/json";
        return "text/html";
    }
}
