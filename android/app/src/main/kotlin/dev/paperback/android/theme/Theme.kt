package dev.paperback.android.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable

/** Paperback's own violet rather than the wallpaper's colors, so the app is recognizably the same product as on iOS and the website. */
@Composable
fun PaperbackTheme(darkTheme: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
	MaterialTheme(
		colorScheme = if (darkTheme) PaperbackDarkColors else PaperbackLightColors,
		typography = Typography,
		content = content
	)
}
