package com.madify.android

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import com.madify.android.core.MadifyViewModel
import com.madify.android.ui.MadifyRoot

class MainActivity : ComponentActivity() {

    private val vm: MadifyViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        handleIntent(intent)
        setContent {
            MadifyRoot(vm)
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handleIntent(intent)
    }

    private fun handleIntent(intent: Intent?) {
        if (intent == null) return
        when (intent.action) {
            Intent.ACTION_VIEW -> intent.dataString?.let { vm.addTab(ember = false, url = it) }
            Intent.ACTION_SEND -> {
                if (intent.type == "text/plain") {
                    val text = intent.getStringExtra(Intent.EXTRA_TEXT) ?: ""
                    Regex("https?://\\S+").find(text)?.value?.let {
                        vm.addTab(ember = false, url = it)
                    }
                }
            }
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        vm.shutdown()
    }
}
