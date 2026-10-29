package local.zenro.mobile.app

import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import local.zenro.mobile.core.coreVersion
import local.zenro.mobile.design.R4
import local.zenro.mobile.design.R4Palette

@Composable
fun CoreVersionScreen() {
    val palette: R4Palette = if (isSystemInDarkTheme()) R4.night else R4.paper

    Column(
        modifier = Modifier.fillMaxSize().background(Color(palette.ground or 0xFF000000)),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BasicText(
            text = "Zenro",
            style = TextStyle(color = Color(palette.text or 0xFF000000), fontSize = 34.sp, fontWeight = FontWeight.SemiBold),
        )
        BasicText(
            text = "core ${coreVersion()}",
            style = TextStyle(color = Color(palette.muted or 0xFF000000), fontSize = 14.sp),
        )
    }
}
