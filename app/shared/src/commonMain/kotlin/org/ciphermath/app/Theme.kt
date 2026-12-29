package org.ciphermath.app

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

private val lightColors = lightColorScheme(
    primary = Color(0xFF315981),
    onPrimary = Color.White,
    primaryContainer = Color(0xFFD4E4F5),
    onPrimaryContainer = Color(0xFF0D2A45),
    secondary = Color(0xFF4F6274),
    onSecondary = Color.White,
    secondaryContainer = Color(0xFFE0ECF7),
    onSecondaryContainer = Color(0xFF22476C),
    tertiary = Color(0xFF3D5C4A),
    onTertiary = Color.White,
    tertiaryContainer = Color(0xFFD5E8DB),
    onTertiaryContainer = Color(0xFF1A3326),
    error = Color(0xFF9E192E),
    onError = Color.White,
    errorContainer = Color(0xFFFBE3E6),
    onErrorContainer = Color(0xFF9E192E),
    background = Color(0xFFF7F8FA),
    onBackground = Color(0xFF171A20),
    surface = Color(0xFFF7F8FA),
    onSurface = Color(0xFF171A20),
    surfaceVariant = Color(0xFFE4E8EE),
    onSurfaceVariant = Color(0xFF535B66),
    outline = Color(0xFF737B86),
    outlineVariant = Color(0xFFC5CCD4),
    inverseSurface = Color(0xFF2C3138),
    inverseOnSurface = Color(0xFFF0F2F5),
    inversePrimary = Color(0xFFA8C8E8),
    surfaceContainerLowest = Color.White,
    surfaceContainerLow = Color(0xFFF1F3F6),
    surfaceContainer = Color(0xFFECEFF3),
    surfaceContainerHigh = Color(0xFFE6EAEF),
    surfaceContainerHighest = Color(0xFFE0E5EB),
)

private val darkColors = darkColorScheme(
    primary = Color(0xFFA8C8E8),
    onPrimary = Color(0xFF0D2A45),
    primaryContainer = Color(0xFF22476C),
    onPrimaryContainer = Color(0xFFD4E4F5),
    secondary = Color(0xFFB7C6D4),
    onSecondary = Color(0xFF213140),
    secondaryContainer = Color(0xFF384858),
    onSecondaryContainer = Color(0xFFD4E4F5),
    tertiary = Color(0xFFB5D0C0),
    onTertiary = Color(0xFF1A3326),
    tertiaryContainer = Color(0xFF2C4A3A),
    onTertiaryContainer = Color(0xFFD5E8DB),
    error = Color(0xFFFF8F9A),
    onError = Color(0xFF5C1020),
    errorContainer = Color(0xFF3A171E),
    onErrorContainer = Color(0xFFFF8F9A),
    background = Color(0xFF121417),
    onBackground = Color(0xFFE4E7EB),
    surface = Color(0xFF121417),
    onSurface = Color(0xFFE4E7EB),
    surfaceVariant = Color(0xFF3A414A),
    onSurfaceVariant = Color(0xFFC0C6CE),
    outline = Color(0xFF8A929C),
    outlineVariant = Color(0xFF3A414A),
    inverseSurface = Color(0xFFE4E7EB),
    inverseOnSurface = Color(0xFF2C3138),
    inversePrimary = Color(0xFF315981),
    surfaceContainerLowest = Color(0xFF0C0E11),
    surfaceContainerLow = Color(0xFF1A1D21),
    surfaceContainer = Color(0xFF1E2227),
    surfaceContainerHigh = Color(0xFF282D33),
    surfaceContainerHighest = Color(0xFF333940),
)

@Composable
internal fun CiphermathTheme(content: @Composable () -> Unit) {
    MaterialExpressiveTheme(
        colorScheme = if (isSystemInDarkTheme()) darkColors else lightColors,
        motionScheme = MotionScheme.expressive(),
        content = content,
    )
}
