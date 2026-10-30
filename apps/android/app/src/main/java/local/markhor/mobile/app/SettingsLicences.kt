package local.markhor.mobile.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

private const val NOTICES = "THIRD_PARTY_NOTICES.md"

@Composable
fun SettingsLicences(onBack: () -> Unit) {
    val context = LocalContext.current
    val text = remember { readNotices(context) }

    Row(Modifier.padding(start = 8.dp, top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        IconTap(Icon.ChevronLeft, "Back", onBack)
        ZText("Licences", TextKind.Title, Design.colors.text)
    }

    Column(
        Modifier.heightIn(max = 520.dp).verticalScroll(rememberScrollState()).padding(horizontal = 20.dp).padding(bottom = 24.dp).navigationBarsPadding(),
    ) {
        ZText(text, TextKind.MonoMeta, Design.colors.muted)
    }
}

private fun readNotices(context: android.content.Context): String = try {
    context.assets.open(NOTICES).bufferedReader().use { it.readText() }
} catch (error: java.io.IOException) {
    android.util.Log.w("MarkhorLicences", "notices missing: ${error.javaClass.simpleName}")
    "Licence notices are missing from this build."
}
