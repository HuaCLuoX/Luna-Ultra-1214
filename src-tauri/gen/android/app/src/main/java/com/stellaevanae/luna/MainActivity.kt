package com.stellaevanae.luna

import android.os.Bundle
import androidx.activity.enableEdgeToEdge
import java.io.File

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    ensureBundledModel()
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  private fun ensureBundledModel() {
    val dest = File(applicationInfo.dataDir, "model.gguf")
    if (dest.exists() && dest.length() > 1_700_000_000L) return
    val tmp = File(applicationInfo.dataDir, "model.gguf.tmp")
    assets.open("resources/model.gguf").use { input ->
      tmp.outputStream().use { output ->
        input.copyTo(output)
      }
    }
    if (dest.exists()) dest.delete()
    if (!tmp.renameTo(dest)) {
      tmp.copyTo(dest, overwrite = true)
      tmp.delete()
    }
  }
}
