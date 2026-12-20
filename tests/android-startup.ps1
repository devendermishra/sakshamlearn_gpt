param(
    [string]$ActivityPath = (Join-Path (Split-Path $PSScriptRoot) 'android/MainActivity.kt'),
    [string]$GradleHome = (Join-Path $env:USERPROFILE '.gradle')
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$cache = Join-Path $GradleHome 'caches/modules-2/files-2.1'
function Find-Jar([string]$Module, [string]$Version = '') {
    $directory = Join-Path $cache $Module
    if ($Version) { $directory = Join-Path $directory $Version }
    $jar = Get-ChildItem -LiteralPath $directory -Recurse -Filter '*.jar' |
        Where-Object { $_.Name -notmatch '-(sources|javadoc)\.jar$' } | Select-Object -First 1
    if (!$jar) { throw "Missing cached Kotlin dependency: $Module. Build Android once first." }
    return $jar.FullName
}
$compiler = Find-Jar 'org.jetbrains.kotlin/kotlin-compiler-embeddable' '2.0.20'
$stdlib = Find-Jar 'org.jetbrains.kotlin/kotlin-stdlib' '2.0.20'
$annotations = Find-Jar 'org.jetbrains/annotations'
$compilerJars = @($compiler, $stdlib, $annotations,
    (Find-Jar 'org.jetbrains.kotlin/kotlin-script-runtime'),
    (Find-Jar 'org.jetbrains.kotlin/kotlin-reflect'),
    (Find-Jar 'org.jetbrains.intellij.deps/trove4j'),
    (Find-Jar 'org.jetbrains.kotlinx/kotlinx-coroutines-core-jvm'))
$java = if ($env:JAVA_HOME) { Join-Path $env:JAVA_HOME 'bin/java.exe' } else { (Get-Command java -ErrorAction Stop).Source }
$output = Join-Path $root ('target/android-startup-test-' + [guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($output)

# Execute the actual Activity against deterministic lifecycle doubles. The fake
# PhoneWindow reproduces Android 11/12's null-decor insets getter. This is not an
# emulator: framework integration and OEM behaviour still require device checks.
$sources = @{
    'Os.kt' = @'
package android.os
class Bundle
object Build {
    object VERSION { @JvmField var SDK_INT = 30 }
    object VERSION_CODES { const val R = 30; const val O = 26 }
}
'@
    'Graphics.kt' = @'
package android.graphics
class Rect { var bottom = 0 }
'@
    'Log.kt' = @'
package android.util
object Log { fun w(tag: String, message: String, error: Throwable): Int = 0 }
'@
    'View.kt' = @'
package android.view
import android.graphics.Rect
class ViewTreeObserver {
    fun interface OnGlobalLayoutListener { fun onGlobalLayout() }
    val listeners = mutableListOf<OnGlobalLayoutListener>()
    var isAlive = true
    fun addOnGlobalLayoutListener(listener: OnGlobalLayoutListener) { listeners.add(listener) }
    fun removeOnGlobalLayoutListener(listener: OnGlobalLayoutListener) { listeners.remove(listener) }
    fun fire() { listeners.toList().forEach { it.onGlobalLayout() } }
}
open class View {
    companion object {
        const val SYSTEM_UI_FLAG_FULLSCREEN = 4
        const val SYSTEM_UI_FLAG_HIDE_NAVIGATION = 2
        const val SYSTEM_UI_FLAG_IMMERSIVE_STICKY = 4096
    }
    var isAttachedToWindow = false
    val rootView: View get() = this
    var height = 800
    var visibleBottom = 800
    var systemUiVisibility = 0
    var windowInsetsController: WindowInsetsController? = WindowInsetsController()
    val viewTreeObserver = ViewTreeObserver()
    private val pending = mutableListOf<Runnable>()
    fun post(task: Runnable): Boolean { pending.add(task); return true }
    fun removeCallbacks(task: Runnable): Boolean = pending.removeAll { it === task }
    fun runPosted() { val tasks = pending.toList(); pending.clear(); tasks.forEach { it.run() } }
    fun getWindowVisibleDisplayFrame(rect: Rect) { rect.bottom = visibleBottom }
}
class Window {
    private var decor: View? = null
    val decorView: View get() = decor ?: View().also { decor = it }
    fun peekDecorView(): View? = decor
    fun setDecorFitsSystemWindows(value: Boolean) { }
    // PhoneWindow on Android 11/12 dereferences mDecor inside this getter.
    val insetsController: WindowInsetsController? get() = decor!!.windowInsetsController
}
class WindowInsets { object Type { fun systemBars(): Int = 3 } }
class WindowInsetsController {
    companion object { const val BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE = 2 }
    var systemBarsBehavior = 0
    var hideCount = 0
    var reject = false
    fun hide(types: Int) { if (reject) throw IllegalStateException("OEM rejected insets"); hideCount++ }
}
'@
    'WebView.kt' = @'
package android.webkit
open class WebView : android.view.View() {
    class Settings {
        var javaScriptCanOpenWindowsAutomatically = true
        var mediaPlaybackRequiresUserGesture = false
        var safeBrowsingEnabled = true
        fun setGeolocationEnabled(value: Boolean) { }
    }
    val settings = Settings()
    var pauses = 0; var resumes = 0; var timerPauses = 0; var timerResumes = 0
    val scripts = mutableListOf<String>()
    fun onPause() { pauses++ }
    fun onResume() { resumes++ }
    fun pauseTimers() { timerPauses++ }
    fun resumeTimers() { timerResumes++ }
    fun evaluateJavascript(script: String, callback: ((String) -> Unit)?) {
        scripts.add(script); callback?.invoke("null")
    }
}
'@
    'BuildConfig.kt' = @'
package org.saksham.learn
class BuildConfig
'@
    'WryActivity.kt' = @'
package dev.dioxus.main
open class WryActivity {
    val window = android.view.Window()
    var isFinishing = false
    var isDestroyed = false
    open fun onCreate(state: android.os.Bundle?) { }
    open fun onContentChanged() { }
    open fun onWebViewCreate(view: android.webkit.WebView) { }
    open fun onPause() { }
    open fun onResume() { }
    open fun onWindowFocusChanged(focus: Boolean) { }
    open fun onDestroy() { isDestroyed = true }
    open fun onActivityResult(requestCode: Int, resultCode: Int, data: android.content.Intent?) { }
}
'@
    'Intent.kt' = @'
package android.content
class Intent
'@
    'SakshamDocuments.kt' = @'
package dev.dioxus.main
object SakshamDocuments {
    fun choose(activity: WryActivity) { }
    fun takeSelection(): String = ""
    fun share(activity: WryActivity, name: String) { }
    fun takeShare(): String = ""
    fun result(activity: WryActivity, requestCode: Int, resultCode: Int, data: android.content.Intent?) { }
}
'@
    'StartupTest.kt' = @'
import android.os.Build
import android.view.View
import android.webkit.WebView
import dev.dioxus.main.MainActivity

fun startup(api: Int, nullController: Boolean = false, rejectingController: Boolean = false) {
    Build.VERSION.SDK_INT = api
    val activity = MainActivity()
    // WryActivity.create starts native initialization before setContentView.
    // The old MainActivity throws here on API 30+ with no decor installed.
    activity.onCreate(null)
    check(activity.window.peekDecorView() == null) { "onCreate must not force decor creation" }
    activity.onResume()
    activity.onWindowFocusChanged(true)
    check(activity.window.peekDecorView() == null) { "Early resume/focus must wait for content" }
    val webView = WebView()
    activity.onWebViewCreate(webView)
    val decor = activity.window.decorView
    val controller = decor.windowInsetsController!!
    controller.reject = rejectingController
    if (nullController) decor.windowInsetsController = null
    activity.onContentChanged()
    decor.runPosted()
    check(controller.hideCount == 0) { "Fullscreen must wait for attachment" }
    decor.isAttachedToWindow = true
    activity.onWindowFocusChanged(true)
    decor.runPosted()
    if (api >= 30 && !nullController && !rejectingController) {
        check(controller.hideCount == 1)
        check(controller.systemBarsBehavior == 2)
    } else {
        check(decor.systemUiVisibility == (View.SYSTEM_UI_FLAG_FULLSCREEN or
            View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY))
    }
    check(decor.viewTreeObserver.listeners.size == 1)
    activity.onContentChanged()
    check(decor.viewTreeObserver.listeners.size == 1) { "Do not duplicate layout listeners" }
    decor.runPosted()
    val beforeKeyboard = controller.hideCount
    decor.visibleBottom = 400; decor.viewTreeObserver.fire()
    decor.visibleBottom = 800; decor.viewTreeObserver.fire(); decor.runPosted()
    if (api >= 30 && !nullController && !rejectingController) check(controller.hideCount == beforeKeyboard + 1)
    val afterKeyboard = controller.hideCount
    decor.viewTreeObserver.fire(); decor.runPosted()
    check(controller.hideCount == afterKeyboard) { "Fullscreen must not trigger a layout loop" }
    activity.onPause()
    check(webView.pauses == 1 && webView.timerPauses == 1)
    check(webView.scripts.last().contains("saksham:pause"))
    activity.onResume(); decor.runPosted()
    check(webView.resumes == 1 && webView.timerResumes == 1)
    check(webView.scripts.last().contains("saksham:resume"))
    activity.onWindowFocusChanged(true)
    val beforeDestroy = controller.hideCount
    activity.onDestroy(); decor.runPosted()
    check(decor.viewTreeObserver.listeners.isEmpty()) { "Destroy must remove listeners" }
    check(controller.hideCount == beforeDestroy) { "Destroy must cancel pending fullscreen work" }
}
fun main() {
    for (api in listOf(30, 31, 35, 24, 26, 29)) startup(api)
    startup(30, nullController = true)
    startup(31, rejectingController = true)
    println("Android startup lifecycle checks passed: deferred content, attachment, API 24-35, null/OEM insets, keyboard, resume, destroy.")
}
'@
}
$paths = @()
foreach ($name in $sources.Keys) {
    $file = Join-Path $output $name
    [IO.File]::WriteAllText($file, $sources[$name], [Text.UTF8Encoding]::new($false))
    $paths += $file
}
$jar = Join-Path $output 'startup-tests.jar'
& $java -cp ($compilerJars -join ';') org.jetbrains.kotlin.cli.jvm.K2JVMCompiler `
    -no-stdlib -no-reflect -nowarn -classpath "$stdlib;$annotations" -jvm-target 17 -d $jar $ActivityPath @paths
if ($LASTEXITCODE -ne 0) { throw 'Could not compile Android startup lifecycle checks.' }
& $java -cp "$jar;$stdlib" StartupTestKt
if ($LASTEXITCODE -ne 0) { throw 'Android startup lifecycle regression detected.' }
