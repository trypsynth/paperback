package dev.paperback.android.ui.dialogs

import android.app.AlertDialog
import android.graphics.Color
import android.webkit.WebView
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import dev.paperback.android.t

/** One formula on its own, drawn as math; [page] is core's formula page. A platform dialog, since TalkBack can't reach a web view inside a Compose one. */
@Composable
fun FormulaDialog(page: String, onDismiss: () -> Unit) {
	val context = LocalContext.current
	val dismiss by rememberUpdatedState(onDismiss)
	// TRANSLATORS: Title of the screen showing one formula on its own, drawn as math
	val title = t("Formula View")
	val close = t("Close")
	// The web view takes the app for light whatever its theme, so the math is given the app's own text color.
	val color = String.format("#%06X", MaterialTheme.colorScheme.onSurface.toArgb() and 0xFFFFFF)
	val theme = if (MaterialTheme.colorScheme.surface.luminance() < 0.5f) {
		android.R.style.Theme_DeviceDefault_Dialog_Alert
	} else {
		android.R.style.Theme_DeviceDefault_Light_Dialog_Alert
	}
	DisposableEffect(page) {
		val web = WebView(context).apply {
			setBackgroundColor(Color.TRANSPARENT)
			loadDataWithBaseURL(null, "$page<style>body { color: $color; }</style>", "text/html", "utf-8", null)
		}
		val dialog = AlertDialog
			.Builder(context, theme)
			.setTitle(title)
			.setView(web)
			.setPositiveButton(close) { _, _ -> }
			.setOnDismissListener { dismiss() }
			.show()
		onDispose {
			dialog.setOnDismissListener(null)
			dialog.dismiss()
			web.destroy()
		}
	}
}
