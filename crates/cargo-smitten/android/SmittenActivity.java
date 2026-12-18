package org.smitten.app;

import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;
import android.content.res.AssetManager;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;

import org.libsdl.app.SDLActivity;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;

/**
 * The Activity of a game packaged by `cargo smitten package --android`:
 * SDL's, with the game's assets copied out of the APK.
 *
 * The game reads its assets as files, as it does on the desktop, so on the
 * first launch of each install the APK's game/ folder is copied into the
 * app's own storage. The game is then started from that folder: SDL_main
 * (`smitten::android_main!`) gets it as its first argument.
 */
public class SmittenActivity extends SDLActivity {
    private static final String TAG = "smitten";
    /** The folder in the APK, and in the app's storage, holding assets/. */
    private static final String GAME = "game";
    /** Names the install the copy was made from, inside the game folder. */
    private static final String STAMP = ".installed";

    /** A game has the whole screen: the status and navigation bars stay
     *  hidden, and a swipe from the edge shows them for a moment. Done
     *  again whenever the game comes back, as the system shows them when
     *  it leaves. */
    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemBars();
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        hideSystemBars();
    }

    /** SDL shows the bars again when its window is not fullscreen: the
     *  game's still is, so they are hidden again straight after. */
    @Override
    protected boolean sendCommand(int command, Object data) {
        boolean sent = super.sendCommand(command, data);
        if (command == COMMAND_CHANGE_WINDOW_STYLE) {
            // posted after SDL's own handling of the command
            new Handler(Looper.getMainLooper()).post(this::hideSystemBars);
        }
        return sent;
    }

    private void hideSystemBars() {
        Window window = getWindow();
        if (window == null) {
            return;
        }
        if (Build.VERSION.SDK_INT >= 30 /* Android 11 */) {
            window.setDecorFitsSystemWindows(false);
            WindowInsetsController controller = window.getInsetsController();
            if (controller != null) {
                controller.hide(WindowInsets.Type.systemBars());
                controller.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            window.getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE);
        }
    }

    /** The orientation the manifest asks for holds: SDL would otherwise
     *  let its resizable window turn every way. With none asked for
     *  (`orientation = "any"`), SDL chooses as it would. */
    @Override
    public void setOrientationBis(int w, int h, boolean resizable, String hint) {
        if (getRequestedOrientation() == ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED) {
            super.setOrientationBis(w, h, resizable, hint);
        }
    }

    @Override
    protected String[] getLibraries() {
        return new String[] { "SDL3", "main" };
    }

    @Override
    protected String[] getArguments() {
        return new String[] { gameFolder().getPath() };
    }

    /** Runs on SDL's thread, before the game: the copy keeps the UI free. */
    @Override
    protected void main() {
        try {
            installAssets();
        } catch (IOException e) {
            Log.e(TAG, "could not copy the game's assets", e);
        }
        super.main();
    }

    private File gameFolder() {
        return new File(getFilesDir(), GAME);
    }

    /** Copies the APK's game/ folder out, unless this install already did. */
    private void installAssets() throws IOException {
        File folder = gameFolder();
        File stamp = new File(folder, STAMP);
        String install = installId();
        if (install.equals(read(stamp))) {
            return;
        }
        Log.i(TAG, "copying the game's assets to " + folder);
        delete(folder);
        copy(getAssets(), GAME, folder);
        try (OutputStream out = new FileOutputStream(stamp)) {
            out.write(install.getBytes(StandardCharsets.UTF_8));
        }
    }

    /** Changes with every install or update of the app. */
    private String installId() {
        try {
            return Long.toString(getPackageManager()
                    .getPackageInfo(getPackageName(), 0).lastUpdateTime);
        } catch (PackageManager.NameNotFoundException e) {
            return "";
        }
    }

    private static void copy(AssetManager assets, String path, File to) throws IOException {
        String[] children = assets.list(path);
        if (children != null && children.length > 0) {
            if (!to.isDirectory() && !to.mkdirs()) {
                throw new IOException("could not make " + to);
            }
            for (String child : children) {
                copy(assets, path + "/" + child, new File(to, child));
            }
            return;
        }
        byte[] buffer = new byte[64 * 1024];
        try (InputStream in = assets.open(path); OutputStream out = new FileOutputStream(to)) {
            int n;
            while ((n = in.read(buffer)) > 0) {
                out.write(buffer, 0, n);
            }
        }
    }

    private static String read(File file) {
        if (!file.isFile()) {
            return null;
        }
        try (InputStream in = new FileInputStream(file)) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            byte[] buffer = new byte[256];
            int n;
            while ((n = in.read(buffer)) > 0) {
                bytes.write(buffer, 0, n);
            }
            return new String(bytes.toByteArray(), StandardCharsets.UTF_8);
        } catch (IOException e) {
            return null;
        }
    }

    private static void delete(File file) {
        File[] children = file.listFiles();
        if (children != null) {
            for (File child : children) {
                delete(child);
            }
        }
        file.delete();
    }
}
