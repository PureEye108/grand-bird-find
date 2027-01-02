package art.pureeye.grandbirdfind;

import android.app.Activity;
import android.content.Intent;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.webkit.JavascriptInterface;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import java.io.InputStream;
import java.util.HashMap;
import java.util.Map;

/** Shows the program from the app's own files (folder assets/app). Links to bird pages open in the browser. */
public class Main extends Activity {
    static final String HOST = "birds.pureeye.app";
    static final String HOME = "https://" + HOST + "/app/grand-bird-learning.html";
    WebView web;

    @Override
    public void onCreate(Bundle saved) {
        super.onCreate(saved);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        if (Build.VERSION.SDK_INT >= 28) {
            getWindow().getAttributes().layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        }
        web = new WebView(this);
        web.setBackgroundColor(Color.rgb(207, 230, 189));
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(false);
        s.setAllowFileAccess(false);
        s.setAllowContentAccess(false);
        s.setTextZoom(100);
        s.setUserAgentString(s.getUserAgentString() + " GrandBirdLearningApp/0.7.8");
        web.setOverScrollMode(View.OVER_SCROLL_NEVER);
        web.setWebChromeClient(new WebChromeClient());
        web.setWebViewClient(new WebViewClient() {
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest r) {
                if (!HOST.equals(r.getUrl().getHost())) {
                    return empty(403);
                }
                String p = r.getUrl().getPath();
                if (p == null || !p.startsWith("/app/") || p.contains("..")) {
                    return empty(404);
                }
                p = p.substring(1);
                try {
                    InputStream in = getAssets().open(p);
                    String ext = p.substring(p.lastIndexOf('.') + 1);
                    String mime = TYPES.containsKey(ext) ? TYPES.get(ext) : "application/octet-stream";
                    boolean text = mime.startsWith("text/") || mime.contains("javascript") || mime.contains("json");
                    return new WebResourceResponse(mime, text ? "utf-8" : null, in);
                } catch (Exception e) {
                    return empty(404);
                }
            }

            /** Android stopped the picture process, for example because memory was short: start again, the program has saved. */
            @Override
            public boolean onRenderProcessGone(WebView v, RenderProcessGoneDetail d) {
                android.util.Log.w("GrandBirdLearning", "picture process gone, crash=" + (Build.VERSION.SDK_INT >= 26 && d.didCrash()));
                ((ViewGroup) v.getParent()).removeView(v);
                v.destroy();
                web = null;
                recreate();
                return true;
            }

            @Override
            public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest r) {
                if (HOST.equals(r.getUrl().getHost())) {
                    return false;
                }
                // the page of a bird or of the author: in the browser of the phone
                if ("https".equals(r.getUrl().getScheme()) && r.isForMainFrame()) {
                    try {
                        startActivity(new Intent(Intent.ACTION_VIEW, r.getUrl()));
                    } catch (Exception e) {
                        // no browser on this device
                    }
                }
                return true;
            }
        });
        web.addJavascriptInterface(new Object() {
            @JavascriptInterface
            public void quit() {
                runOnUiThread(new Runnable() {
                    @Override
                    public void run() {
                        finish();
                    }
                });
            }
        }, "GBFApp");
        setContentView(web);
        web.loadUrl(HOME);
    }

    static final Map<String, String> TYPES = new HashMap<>();
    static {
        TYPES.put("html", "text/html");
        TYPES.put("css", "text/css");
        TYPES.put("js", "text/javascript");
        TYPES.put("json", "application/json");
        TYPES.put("wasm", "application/wasm");
        TYPES.put("ogg", "audio/ogg");
        TYPES.put("webp", "image/webp");
        TYPES.put("png", "image/png");
        TYPES.put("mp3", "audio/mpeg");
        TYPES.put("jpg", "image/jpeg");
        TYPES.put("woff2", "font/woff2");
    }

    static WebResourceResponse empty(int code) {
        return new WebResourceResponse("text/plain", "utf-8", code, code == 404 ? "Not Found" : "Forbidden", new HashMap<String, String>(), new java.io.ByteArrayInputStream(new byte[0]));
    }

    void hideBars() {
        if (web == null) {
            return;
        }
        web.setSystemUiVisibility(View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }

    @Override
    public void onWindowFocusChanged(boolean has) {
        super.onWindowFocusChanged(has);
        if (has) {
            hideBars();
        }
    }

    @Override
    protected void onPause() {
        super.onPause();
        if (web != null) {
            web.onPause();
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (web == null) {
            return;
        }
        web.onResume();
        hideBars();
    }

    /** Back: the same as the key Esc in the program, so it never closes the program by mistake. */
    @Override
    public void onBackPressed() {
        if (web == null) {
            return;
        }
        web.evaluateJavascript("(function(){for(const t of ['keydown','keyup'])setTimeout(()=>document.getElementById('glcanvas').dispatchEvent(new KeyboardEvent(t,{key:'Escape',code:'Escape',keyCode:27,bubbles:true})),t==='keyup'?120:0)})()", null);
    }
}
