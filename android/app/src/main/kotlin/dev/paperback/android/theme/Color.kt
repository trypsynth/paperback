package dev.paperback.android.theme

import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.ui.graphics.Color

// Material's fidelity scheme from the website's violet, #5B45C4, with that violet itself as the primary (#B9B0FF in dark mode, as on iOS). Primary on its surface is 6.5:1 in light mode and 9.5:1 in dark.
val PaperbackLightColors = lightColorScheme(
	primary = Color(0xFF5B45C4),
	onPrimary = Color(0xFFFFFFFF),
	primaryContainer = Color(0xFFE5DEFF),
	onPrimaryContainer = Color(0xFF1A0063),
	inversePrimary = Color(0xFFB9B0FF),
	secondary = Color(0xFF5F5889),
	onSecondary = Color(0xFFFFFFFF),
	secondaryContainer = Color(0xFFCEC5FE),
	onSecondaryContainer = Color(0xFF3A335F),
	tertiary = Color(0xFF6B3600),
	onTertiary = Color(0xFFFFFFFF),
	tertiaryContainer = Color(0xFFFFDCC5),
	onTertiaryContainer = Color(0xFF301400),
	error = Color(0xFFBA1A1A),
	onError = Color(0xFFFFFFFF),
	errorContainer = Color(0xFFFFDAD6),
	onErrorContainer = Color(0xFF93000A),
	background = Color(0xFFFDF8FF),
	onBackground = Color(0xFF1C1B22),
	surface = Color(0xFFFDF8FF),
	onSurface = Color(0xFF1C1B22),
	surfaceVariant = Color(0xFFE5E0F2),
	onSurfaceVariant = Color(0xFF484553),
	surfaceTint = Color(0xFF5B45C4),
	inverseSurface = Color(0xFF312F38),
	inverseOnSurface = Color(0xFFF4EFFA),
	outline = Color(0xFF797585),
	outlineVariant = Color(0xFFC9C4D6),
	scrim = Color(0xFF000000),
	surfaceBright = Color(0xFFFDF8FF),
	surfaceContainer = Color(0xFFF1ECF7),
	surfaceContainerHigh = Color(0xFFEBE6F1),
	surfaceContainerHighest = Color(0xFFE5E0EC),
	surfaceContainerLow = Color(0xFFF7F1FD),
	surfaceContainerLowest = Color(0xFFFFFFFF),
	surfaceDim = Color(0xFFDDD8E3)
)

val PaperbackDarkColors = darkColorScheme(
	primary = Color(0xFFB9B0FF),
	onPrimary = Color(0xFF2F0499),
	primaryContainer = Color(0xFF462DAF),
	onPrimaryContainer = Color(0xFFE5DEFF),
	inversePrimary = Color(0xFF5B45C4),
	secondary = Color(0xFFC9C0F8),
	onSecondary = Color(0xFF312A58),
	secondaryContainer = Color(0xFF474070),
	onSecondaryContainer = Color(0xFFE5DEFF),
	tertiary = Color(0xFFFFB781),
	onTertiary = Color(0xFF4E2600),
	tertiaryContainer = Color(0xFF6F3800),
	onTertiaryContainer = Color(0xFFFFDCC5),
	error = Color(0xFFFFB4AB),
	onError = Color(0xFF690005),
	errorContainer = Color(0xFF93000A),
	onErrorContainer = Color(0xFFFFDAD6),
	background = Color(0xFF14121A),
	onBackground = Color(0xFFE5E0EC),
	surface = Color(0xFF14121A),
	onSurface = Color(0xFFE5E0EC),
	surfaceVariant = Color(0xFF484553),
	onSurfaceVariant = Color(0xFFC9C4D6),
	surfaceTint = Color(0xFFB9B0FF),
	inverseSurface = Color(0xFFE5E0EC),
	inverseOnSurface = Color(0xFF312F38),
	outline = Color(0xFF938E9F),
	outlineVariant = Color(0xFF484553),
	scrim = Color(0xFF000000),
	surfaceBright = Color(0xFF3A3841),
	surfaceContainer = Color(0xFF201F26),
	surfaceContainerHigh = Color(0xFF2B2931),
	surfaceContainerHighest = Color(0xFF35343C),
	surfaceContainerLow = Color(0xFF1C1B22),
	surfaceContainerLowest = Color(0xFF0E0D15),
	surfaceDim = Color(0xFF14121A)
)

/** The website's warm paper page, as on iOS: about 15:1 in both modes. */
data class PaperColors(val page: Color, val text: Color)

val PaperLight = PaperColors(page = Color(0xFFFBF8F3), text = Color(0xFF23201B))

val PaperDark = PaperColors(page = Color(0xFF171513), text = Color(0xFFEEEAE3))
