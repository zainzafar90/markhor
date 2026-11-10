package local.markhor.mobile.app

import org.junit.Assert.assertEquals
import org.junit.Test

class SettingsDiagnosticsTest {
    @Test
    fun diagnosticsListVersionsOnly() {
        assertEquals(
            "Markhor 1.2\nCore 0.9\nAndroid 15\nDevice Google Pixel",
            diagnosticsText("1.2", "0.9", "15", "Google Pixel"),
        )
    }
}
