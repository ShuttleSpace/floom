// SPDX-License-Identifier: MIT
package dev.floom.android;

import android.app.Activity;
import android.content.Context;
import android.graphics.PixelFormat;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.Gravity;
import android.view.View;
import android.view.WindowManager;
import android.widget.EditText;
import android.widget.FrameLayout;
import java.util.ArrayList;
import java.util.List;

/**
 * One text field hosted by Android on Floom's behalf.
 *
 * <p>Floom's Android surface is the {@code NativeActivity} window surface: the
 * renderer draws straight into it, so a sibling {@code View} in the activity's
 * content frame is composited <em>into the same surface</em> and tears against
 * the GPU's writes. A panel window ({@link WindowManager.LayoutParams#TYPE_APPLICATION_PANEL})
 * is the one place the platform composites a view <em>above</em> that surface.
 *
 * <p>All fields of an activity share one such window, sized to their union. That
 * is not an optimisation: the input method follows the <em>window</em> that holds
 * focus, and a sub-window does not take that focus back when it is touched, so a
 * window per field makes every field but the last one unreachable. Inside one
 * window, a touch moves the caret and the keyboard the way it does everywhere
 * else on Android.
 *
 * <p>Adding a window needs the UI thread, which Rust does not have (Floom's loop
 * runs on its own thread), so every mutating call posts itself with
 * {@link Activity#runOnUiThread}; the readable state is copied into volatile
 * fields by a {@link TextWatcher}, so polling from Rust never touches views.
 *
 * <p>Offsets cross this boundary twice, in two units: Floom counts UTF-8 bytes,
 * Java counts UTF-16 units. The conversion lives on the Rust side
 * ({@code text_offsets::utf16_index}) because that is where the text is.
 */
public final class FloomTextField {
    /** The fields of the current activity, and the window that holds them. */
    private static Activity layerActivity;
    private static FrameLayout layer;
    private static WindowManager.LayoutParams layerParams;
    private static final List<FloomTextField> fields = new ArrayList<>();

    private final Activity activity;
    private final int slot;
    private EditText view;

    /** Placement, in screen pixels, as last handed over by Floom. */
    private int fx;
    private int fy;
    private int fwidth = 1;
    private int fheight = 1;
    private boolean fvisible;

    /** Mirror of what the user typed; updated on the UI thread only. */
    private volatile String text = "";
    /** Caret range in UTF-16 units, {@code -1} before the view exists. */
    private volatile int selectionStart = -1;
    private volatile int selectionEnd = -1;

    private FloomTextField(Activity activity, int slot) {
        this.activity = activity;
        this.slot = slot;
    }

    /** Create a field; its window appears with the first {@link #place}. */
    public static FloomTextField create(Activity activity, int slot) {
        FloomTextField field = new FloomTextField(activity, slot);
        activity.runOnUiThread(field::attach);
        return field;
    }

    private void attach() {
        if (view != null) {
            return;
        }
        EditText edit = new EditText(activity);
        float density = activity.getResources().getDisplayMetrics().density;
        edit.setBackgroundColor(0xFFFFFFFF);
        edit.setTextColor(0xFF1D1B20);
        edit.setHintTextColor(0xFF757575);
        edit.setTextSize(16f);
        int padH = Math.round(12 * density);
        int padV = Math.round(8 * density);
        edit.setPadding(padH, padV, padH, padV);
        edit.addTextChangedListener(
                new TextWatcher() {
                    @Override
                    public void beforeTextChanged(CharSequence s, int a, int b, int c) {}

                    @Override
                    public void onTextChanged(CharSequence s, int a, int b, int c) {}

                    @Override
                    public void afterTextChanged(Editable s) {
                        text = s.toString();
                        selectionStart = edit.getSelectionStart();
                        selectionEnd = edit.getSelectionEnd();
                    }
                });
        view = edit;
        fields.add(this);
    }

    /** Place the field, in Floom's content-relative device pixels. */
    public void place(int x, int y, int width, int height, boolean visible) {
        activity.runOnUiThread(
                () -> {
                    attach();
                    int[] origin = new int[2];
                    View content = activity.findViewById(android.R.id.content);
                    if (content != null) {
                        content.getLocationOnScreen(origin);
                    }
                    fx = x + origin[0];
                    fy = y + origin[1];
                    fwidth = Math.max(1, width);
                    fheight = Math.max(1, height);
                    fvisible = visible;
                    relayout(activity);
                });
    }

    /**
     * Size the shared window to the union of the fields and put each one in it.
     *
     * <p>The window is the only place Android composites a view above Floom's
     * surface, so its box is the smallest one that holds every field; a field
     * that is hidden keeps its place but takes no space of its own.
     */
    private static void relayout(Activity activity) {
        if (fields.isEmpty()) {
            return;
        }
        int left = Integer.MAX_VALUE;
        int top = Integer.MAX_VALUE;
        int right = Integer.MIN_VALUE;
        int bottom = Integer.MIN_VALUE;
        for (FloomTextField field : fields) {
            left = Math.min(left, field.fx);
            top = Math.min(top, field.fy);
            right = Math.max(right, field.fx + field.fwidth);
            bottom = Math.max(bottom, field.fy + field.fheight);
        }
        WindowManager windowManager = activity.getWindowManager();
        if (layer == null) {
            layerActivity = activity;
            Object token = layerActivity.getWindow().getDecorView().getWindowToken();
            if (token == null) {
                // The activity's window has no token until it is attached; Floom
                // calls `place` every frame, so the next call retries.
                return;
            }
            layer = new FrameLayout(layerActivity);
            layerParams =
                    new WindowManager.LayoutParams(
                            1,
                            1,
                            WindowManager.LayoutParams.TYPE_APPLICATION_PANEL,
                            WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL,
                            PixelFormat.TRANSLUCENT);
            layerParams.gravity = Gravity.TOP | Gravity.START;
            layerParams.token = (android.os.IBinder) token;
            layerParams.softInputMode = WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE;
        }
        layerParams.x = left;
        layerParams.y = top;
        layerParams.width = Math.max(1, right - left);
        layerParams.height = Math.max(1, bottom - top);
        for (FloomTextField field : fields) {
            EditText edit = field.view;
            if (edit == null) {
                continue;
            }
            FrameLayout.LayoutParams params =
                    new FrameLayout.LayoutParams(field.fwidth, field.fheight);
            if (edit.getParent() == layer) {
                edit.setLayoutParams(params);
            } else {
                if (edit.getParent() instanceof FrameLayout parent) {
                    parent.removeView(edit);
                }
                layer.addView(edit, params);
            }
            edit.setX(field.fx - left);
            edit.setY(field.fy - top);
            edit.setVisibility(field.fvisible ? View.VISIBLE : View.GONE);
        }
        if (layer.getParent() == null) {
            windowManager.addView(layer, layerParams);
        } else {
            windowManager.updateViewLayout(layer, layerParams);
        }
    }

    /** Update everything that does not move the field. */
    public void configure(String hint, boolean multiline, boolean enabled) {
        activity.runOnUiThread(
                () -> {
                    attach();
                    view.setHint(hint);
                    view.setSingleLine(!multiline);
                    view.setMinLines(multiline ? 2 : 1);
                    view.setGravity(
                            multiline ? Gravity.TOP | Gravity.START : Gravity.CENTER_VERTICAL);
                    view.setEnabled(enabled);
                });
    }

    /**
     * Push the authoritative value, in UTF-16 units for the selection.
     *
     * <p>Only called when the host's copy actually changed, so an edit the user
     * just made is not overwritten by the value the host had before it.
     */
    public void setValue(String value, int start, int end) {
        activity.runOnUiThread(
                () -> {
                    attach();
                    if (!view.getText().toString().equals(value)) {
                        view.setText(value);
                    }
                    int length = view.getText().length();
                    view.setSelection(clamp(start, length), clamp(end, length));
                });
    }

    private static int clamp(int value, int length) {
        return Math.max(0, Math.min(value, length));
    }

    public void focusField() {
        activity.runOnUiThread(
                () -> {
                    attach();
                    view.requestFocus();
                    android.view.inputmethod.InputMethodManager imm =
                            (android.view.inputmethod.InputMethodManager)
                                    activity.getSystemService(Context.INPUT_METHOD_SERVICE);
                    imm.showSoftInput(view, 0);
                });
    }

    public void blurField() {
        activity.runOnUiThread(
                () -> {
                    if (view != null) {
                        view.clearFocus();
                    }
                });
    }

    public void destroy() {
        activity.runOnUiThread(
                () -> {
                    fields.remove(this);
                    if (view != null) {
                        if (view.getParent() instanceof FrameLayout parent) {
                            parent.removeView(view);
                        }
                        view = null;
                    }
                    if (fields.isEmpty() && layer != null) {
                        if (layer.getParent() != null) {
                            layerActivity.getWindowManager().removeViewImmediate(layer);
                        }
                        layer = null;
                        layerParams = null;
                        layerActivity = null;
                    } else {
                        relayout(activity);
                    }
                });
    }

    /** What the user's field holds, or {@code ""} before it exists. */
    public String text() {
        return text;
    }

    /** Caret start in UTF-16 units, {@code -1} before the view exists. */
    public int selectionStart() {
        return selectionStart;
    }

    /** Caret end in UTF-16 units, {@code -1} before the view exists. */
    public int selectionEnd() {
        return selectionEnd;
    }
}
