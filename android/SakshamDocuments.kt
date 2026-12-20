package dev.dioxus.main

import android.app.Activity
import android.content.ClipData
import android.content.Intent
import android.net.Uri
import java.io.File
import java.io.InputStream
import java.io.OutputStream

internal const val SAKSHAM_MAX_BYTES = 24L * 1024 * 1024
internal fun copySaksham(input: InputStream, output: OutputStream) {
    val buffer = ByteArray(32 * 1024)
    var total = 0L
    while (true) {
        val count = input.read(buffer)
        if (count < 0) break
        total += count
        require(total <= SAKSHAM_MAX_BYTES) { "This Saksham file is too large." }
        output.write(buffer, 0, count)
    }
}
internal fun sharedSakshamFile(root: File, name: String): File {
    require(name.matches(Regex("[A-Za-z0-9_-]+\\.saksham"))) { "Invalid learning file name." }
    val directory = File(root, "shared-saksham").canonicalFile
    val file = File(directory, name).canonicalFile
    require(file.parentFile == directory) { "Invalid learning file path." }
    return file
}

object SakshamDocuments {
    private const val REQUEST = 7621
    @Volatile private var selected = ""
    @Volatile private var shared = ""

    @JvmStatic fun choose(activity: Activity) {
        selected = "pending"
        activity.runOnUiThread {
            try {
                val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                    addCategory(Intent.CATEGORY_OPENABLE)
                    type = "*/*"
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                activity.startActivityForResult(intent, REQUEST)
            } catch (error: Exception) { selected = "error:${error.message ?: "Could not open the file picker."}" }
        }
    }
    @JvmStatic @Synchronized fun takeSelection(): String {
        val result = selected
        if (result != "pending") selected = ""
        return result
    }
    @JvmStatic fun result(activity: Activity, request: Int, code: Int, data: Intent?) {
        if (request != REQUEST) return
        val uri = data?.data
        if (code != Activity.RESULT_OK || uri == null) { selected = ""; return }
        selected = "pending"
        Thread {
            val temporary = File(activity.filesDir, "incoming-saksham.tmp")
            try {
                activity.contentResolver.openInputStream(uri).use { input ->
                    requireNotNull(input) { "The selected file could not be read." }
                    temporary.outputStream().use { output -> copySaksham(input, output); output.fd.sync() }
                }
                val destination = File(activity.filesDir, "incoming.saksham")
                if (destination.exists()) check(destination.delete()) { "Could not replace the staged file." }
                check(temporary.renameTo(destination)) { "Could not stage the selected file." }
                selected = "file:${destination.absolutePath}"
            } catch (error: Exception) {
                temporary.delete()
                selected = "error:${error.message ?: "Could not read the selected file."}"
            }
        }.start()
    }
    @JvmStatic fun share(activity: Activity, name: String) {
        shared = "pending"
        activity.runOnUiThread {
            try {
                val file = sharedSakshamFile(activity.filesDir, name)
                require(file.isFile && file.length() <= SAKSHAM_MAX_BYTES) { "Learning file is unavailable." }
                val uri = Uri.Builder().scheme("content").authority("${activity.packageName}.saksham.files").appendPath(name).build()
                val intent = Intent(Intent.ACTION_SEND).apply {
                    type = "application/octet-stream"
                    putExtra(Intent.EXTRA_STREAM, uri)
                    clipData = ClipData.newUri(activity.contentResolver, name, uri)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                activity.startActivity(Intent.createChooser(intent, "Share Saksham learning file"))
                shared = "ok"
            } catch (error: Exception) { shared = "error:${error.message ?: "Could not open sharing."}" }
        }
    }
    @JvmStatic @Synchronized fun takeShare(): String {
        val result = shared
        if (result != "pending") shared = ""
        return result
    }
}
