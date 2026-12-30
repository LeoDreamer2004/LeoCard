package com.leodreamer.leocard;

import android.app.Dialog;
import android.content.Context;
import android.text.InputType;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputConnectionWrapper;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import java.util.function.Consumer;
import static android.view.ViewGroup.LayoutParams.MATCH_PARENT;
import static android.view.ViewGroup.LayoutParams.WRAP_CONTENT;

final class TextEditorDialog extends Dialog {
    TextEditorDialog(Context owner, String title, String value, boolean numeric, boolean multiline,
                     Consumer<String> submit) {
        super(owner);
        requestWindowFeature(Window.FEATURE_NO_TITLE);
        Context context = getContext();
        // 横屏键盘上方可能只够一行，标题和按钮不能再单独占行。
        LinearLayout row = new LinearLayout(context);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setBaselineAligned(false);
        int inset = Math.round(12 * context.getResources().getDisplayMetrics().density);
        row.setPaddingRelative(inset, 0, inset / 2, 0);

        Editor editor = new Editor(context, title, value, numeric, multiline);
        row.addView(editor, new LinearLayout.LayoutParams(0, WRAP_CONTENT, 1));
        addButton(row, "取消", this::cancel);
        Button confirm = addButton(row, "确定", () -> {
            submit.accept(editor.getText().toString());
            dismiss();
        });
        if (!multiline) {
            editor.setOnEditorActionListener((view, action, event) -> {
                if (event == null && action != EditorInfo.IME_ACTION_DONE && action != EditorInfo.IME_ACTION_SEND) {
                    return false;
                }
                if (event == null || event.getAction() == KeyEvent.ACTION_DOWN) confirm.performClick();
                return true;
            });
        }

        setContentView(row);
        Window window = getWindow();
        window.setLayout(MATCH_PARENT, WRAP_CONTENT);
        window.setGravity(Gravity.TOP);
        WindowManager.LayoutParams layout = window.getAttributes();
        layout.setFitInsetsTypes(layout.getFitInsetsTypes() | WindowInsets.Type.ime());
        window.setAttributes(layout);
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE);
        editor.requestFocus();
    }

    private Button addButton(LinearLayout row, String label, Runnable action) {
        Button button = new Button(getContext(), null, android.R.attr.buttonBarButtonStyle);
        button.setText(label);
        button.setOnClickListener(view -> {
            if (isShowing()) action.run();
        });
        row.addView(button, WRAP_CONTENT, WRAP_CONTENT);
        return button;
    }

    private static final class Editor extends EditText {
        Editor(Context context, String title, String value, boolean numeric, boolean multiline) {
            super(context);
            setHint(title);
            setSingleLine(!multiline);
            setInputType(numeric ? InputType.TYPE_CLASS_NUMBER :
                InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES |
                    (multiline ? InputType.TYPE_TEXT_FLAG_MULTI_LINE : 0));
            setImeOptions(EditorInfo.IME_FLAG_NO_FULLSCREEN |
                (multiline ? EditorInfo.IME_ACTION_NONE : EditorInfo.IME_ACTION_DONE));
            if (multiline) {
                setMaxLines(8);
                setGravity(Gravity.TOP | Gravity.START);
            }
            float density = getResources().getDisplayMetrics().density;
            setMinHeight(Math.round(48 * density));
            setPaddingRelative(getPaddingStart(), Math.round(2 * density), getPaddingEnd(), Math.round(4 * density));
            setText(value);
            setSelection(length());
        }

        @Override public InputConnection onCreateInputConnection(EditorInfo info) {
            InputConnection connection = super.onCreateInputConnection(info);
            if (connection == null) return null;
            return new InputConnectionWrapper(connection, false) {
                @Override public boolean sendKeyEvent(KeyEvent event) {
                    // 部分输入法用按键模拟退格，直接交给原生编辑框，避免转发到游戏窗口。
                    int key = event.getKeyCode();
                    if (key == KeyEvent.KEYCODE_DEL || key == KeyEvent.KEYCODE_FORWARD_DEL) {
                        return dispatchKeyEvent(event);
                    }
                    return super.sendKeyEvent(event);
                }
            };
        }
    }
}
