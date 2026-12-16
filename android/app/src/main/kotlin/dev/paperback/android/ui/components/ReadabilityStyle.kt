package dev.paperback.android.ui.components

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.paperback.android.theme.PaperDark
import dev.paperback.android.theme.PaperLight

/** [background] stays [Color.Unspecified] when neither high contrast nor Paper Page is on, so the theme's surface shows through. */
@Immutable
data class ReadabilityStyle(
	val textStyle: TextStyle,
	val paragraphSpacing: Dp,
	val background: Color = Color.Unspecified
)

@Immutable
data class PageColors(val text: Color, val background: Color)

fun highContrastColors(darkTheme: Boolean): PageColors = if (darkTheme) {
	PageColors(text = Color.White, background = Color.Black)
} else {
	PageColors(text = Color.Black, background = Color.White)
}

/** The page behind book text and the text on it: high contrast wins over Paper Page, and with neither the theme's own colors stay. */
fun pageColors(highContrast: Boolean, paperPage: Boolean, darkTheme: Boolean): PageColors? = when {
	highContrast -> highContrastColors(darkTheme)
	paperPage -> (if (darkTheme) PaperDark else PaperLight).let { PageColors(text = it.text, background = it.page) }
	else -> null
}

/** Size multiplies the sp body style rather than setting points, so a device-wide font scale is kept and scaled further. */
@Composable
fun rememberReadabilityStyle(
	scalePercent: Int,
	lineSpacingChoice: Int,
	paragraphSpacingChoice: Int,
	alignmentChoice: Int,
	highContrast: Boolean,
	paperPage: Boolean,
	serif: Boolean
): ReadabilityStyle {
	val base = MaterialTheme.typography.bodyLarge
	val density = LocalDensity.current
	val darkTheme = isSystemInDarkTheme()
	return remember(
		base,
		density,
		scalePercent,
		lineSpacingChoice,
		paragraphSpacingChoice,
		alignmentChoice,
		highContrast,
		paperPage,
		serif,
		darkTheme
	) {
		val fontSize = base.fontSize * (scalePercent / 100f)
		// Added to the body line height rather than replacing it, since a bare multiple of the font size would make Normal tighter than the rest of the app.
		val extraLineSpacing = when (lineSpacingChoice) {
			1 -> 0.5f
			2 -> 1f
			else -> 0f
		}
		val paragraphSpacing = with(density) {
			when (paragraphSpacingChoice) {
				1 -> (fontSize * 0.35f).toDp()
				2 -> (fontSize * 0.7f).toDp()
				else -> 4.dp
			}
		}
		val alignment = when (alignmentChoice) {
			1 -> TextAlign.Center
			2 -> TextAlign.End
			3 -> TextAlign.Justify
			else -> TextAlign.Start
		}
		val contrast = pageColors(highContrast, paperPage, darkTheme)
		ReadabilityStyle(
			textStyle = base.copy(
				fontFamily = if (serif) FontFamily.Serif else base.fontFamily,
				fontSize = fontSize,
				lineHeight = fontSize * (base.lineHeight.value / base.fontSize.value + extraLineSpacing),
				textAlign = alignment,
				color = contrast?.text ?: base.color
			),
			paragraphSpacing = paragraphSpacing,
			background = contrast?.background ?: Color.Unspecified
		)
	}
}
