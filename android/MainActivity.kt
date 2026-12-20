package dev.dioxus.main

import android.webkit.WebView
import android.os.Build
import android.graphics.Rect
import android.util.Log
import android.view.View
import android.view.ViewTreeObserver
import android.view.WindowInsets
import android.view.WindowInsetsController

typealias BuildConfig = org.saksham.learn.BuildConfig

class MainActivity : WryActivity() {
    fun chooseSakshamFile() { SakshamDocuments.choose(this) }
    fun takeSakshamFile(): String = SakshamDocuments.takeSelection()
    fun shareSakshamFile(name: String) { SakshamDocuments.share(this, name) }
    fun takeSakshamShare(): String = SakshamDocuments.takeShare()
    @Deprecated("Activity result API used by the Wry host")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: android.content.Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        SakshamDocuments.result(this, requestCode, resultCode, data)
    }
    private var sakshamWebView: WebView? = null
    private var resumed = false
    private var lifecycleGeneration = 0
    private var fullscreenDecor: View? = null
    private var keyboardVisible = false
    private val fullscreenRequest = Runnable { enterFullscreen() }
    private val keyboardLayoutListener = ViewTreeObserver.OnGlobalLayoutListener {
        val decor = fullscreenDecor ?: return@OnGlobalLayoutListener
        val visible = Rect()
        decor.getWindowVisibleDisplayFrame(visible)
        val height = decor.rootView.height
        val showing = height > 0 && height - visible.bottom > height * 0.15
        if (keyboardVisible && !showing) requestFullscreen()
        keyboardVisible = showing
    }

    override fun onContentChanged() {
        super.onContentChanged()
        // Wry creates its WebView asynchronously, after Activity.onCreate.
        // PhoneWindow.getInsetsController() can throw before decor creation;
        // a nullable controller check does not protect that getter call.
        val decor = window.decorView
        if (fullscreenDecor !== decor) {
            removeFullscreenListeners()
            fullscreenDecor = decor
            decor.viewTreeObserver.addOnGlobalLayoutListener(keyboardLayoutListener)
        }
        requestFullscreen()
    }

    private fun requestFullscreen() {
        if (isFinishing || isDestroyed) return
        val decor = fullscreenDecor ?: return
        // View.post also defers work until attachment when content is not yet
        // attached. Coalesce resume, focus, and keyboard requests.
        decor.removeCallbacks(fullscreenRequest)
        decor.post(fullscreenRequest)
    }

    private fun removeFullscreenListeners() {
        fullscreenDecor?.let { decor ->
            decor.removeCallbacks(fullscreenRequest)
            if (decor.viewTreeObserver.isAlive) {
                decor.viewTreeObserver.removeOnGlobalLayoutListener(keyboardLayoutListener)
            }
        }
        fullscreenDecor = null
        keyboardVisible = false
    }

    @Suppress("DEPRECATION")
    private fun enterFullscreen() {
        if (isFinishing || isDestroyed) return
        val decor = fullscreenDecor ?: return
        if (!decor.isAttachedToWindow) return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            try {
                // Query the attached view, never an uninitialized PhoneWindow.
                decor.windowInsetsController?.let { controller ->
                    controller.systemBarsBehavior =
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                    controller.hide(WindowInsets.Type.systemBars())
                    return
                }
            } catch (error: RuntimeException) {
                // A cosmetic fullscreen request must not prevent learning on
                // devices whose window-insets implementation rejects it.
                Log.w("Saksham", "Window insets unavailable; using immersive flags", error)
            }
        }
        decor.systemUiVisibility =
            View.SYSTEM_UI_FLAG_FULLSCREEN or
            View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
    }

    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        sakshamWebView = webView
        webView.settings.setGeolocationEnabled(false)
        webView.settings.javaScriptCanOpenWindowsAutomatically = false
        webView.settings.mediaPlaybackRequiresUserGesture = true
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            webView.settings.safeBrowsingEnabled = false
        }
        if (!resumed) {
            webView.onPause()
            webView.pauseTimers()
        }
    }

    override fun onPause() {
        resumed = false
        val generation = ++lifecycleGeneration
        // Dispatch first so active strokes enter the existing local save channel.
        // onPause alone does not suspend JavaScript timers.
        sakshamWebView?.let { webView ->
            webView.evaluateJavascript(
                "window.dispatchEvent(new Event('saksham:pause'));"
            ) {
                if (!resumed && generation == lifecycleGeneration) webView.pauseTimers()
            }
            webView.onPause()
        }
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        requestFullscreen()
        resumed = true
        lifecycleGeneration++
        sakshamWebView?.let { webView ->
            webView.resumeTimers()
            webView.onResume()
            webView.evaluateJavascript(
                "window.dispatchEvent(new Event('saksham:resume'));" +
                    "window.dispatchEvent(new Event('saksham:android-focus'));", null
            )
        }
    }

    override fun onDestroy() {
        removeFullscreenListeners()
        lifecycleGeneration++
        sakshamWebView = null
        super.onDestroy()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) {
            requestFullscreen()
            sakshamWebView?.evaluateJavascript(
                "window.dispatchEvent(new Event('saksham:android-focus'));",
                null
            )
        }
    }
}

