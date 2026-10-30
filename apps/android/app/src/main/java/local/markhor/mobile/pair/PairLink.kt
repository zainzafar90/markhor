package local.markhor.mobile.pair

import java.net.URI
import java.net.URLDecoder
import local.markhor.mobile.app.LinkSchemes

const val LinkLimit = 2048

/* pasted links wrap and carry spaces; the core gets one clean line */
fun cleanLink(raw: String): String = raw.filterNot { it.isWhitespace() }.take(LinkLimit)

fun usableScannedLink(raw: String): String? {
    val candidate = raw.trim()

    if (candidate.length > LinkLimit) {
        return null
    }

    return try {
        val uri = URI(candidate)
        val target = if (LinkSchemes.any { uri.scheme.equals(it, ignoreCase = true) } && uri.host == "pair") {
            val link = uri.rawQuery?.split("&")?.firstOrNull { it.startsWith("link=") }
                ?.substringAfter("=") ?: return null
            URI(URLDecoder.decode(link, "UTF-8"))
        } else {
            uri
        }
        val parts = target.rawFragment?.split("&").orEmpty()

        if (target.scheme.equals("https", ignoreCase = true) && !target.host.isNullOrEmpty() &&
            parts.any { it.startsWith("pair=") && it.length > 5 } &&
            parts.none { it.startsWith("token=") }
        ) candidate else null
    } catch (_: IllegalArgumentException) {
        null
    } catch (_: java.net.URISyntaxException) {
        null
    }
}
