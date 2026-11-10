package local.markhor.mobile.newchat

import java.net.URI
import java.net.URLDecoder
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import local.markhor.mobile.core.ServerProjects
import local.markhor.mobile.servers.LinkScheme

const val PromptLimit = 4_000
private const val ProjectLimit = 128

/* four-thousand chars, fully escaped */
private const val LinkMax = 16_384

/* never sent: it only fills the field */
data class NewChatPrefill(val prompt: String, val project: String?, val files: List<String> = emptyList())

internal fun clean(raw: String, limit: Int): String =
    raw.filter { !it.isISOControl() || it == '\n' || it == '\t' }.trim().take(limit)

private fun decode(raw: String): String = URLDecoder.decode(raw, "UTF-8")

private fun queryOf(uri: URI): Map<String, String> =
    uri.rawQuery.orEmpty().split("&").filter { it.contains("=") }.associate {
        decode(it.substringBefore("=")) to decode(it.substringAfter("="))
    }

/* null: not a new-chat link, or unreadable */
fun newChatPrefill(link: String?): NewChatPrefill? {
    if (link == null || link.length > LinkMax) {
        return null
    }

    return try {
        val uri = URI(link)

        if (uri.scheme != LinkScheme || uri.host != "new") {
            return null
        }

        val query = queryOf(uri)

        NewChatPrefill(
            clean(query["prompt"].orEmpty(), PromptLimit),
            clean(query["project"].orEmpty(), ProjectLimit).ifEmpty { null },
        )
    } catch (_: IllegalArgumentException) {
        null
    } catch (_: java.net.URISyntaxException) {
        null
    }
}

/* the server whose projects hold this id; unknown ids give null */
fun serverOfProject(groups: List<ServerProjects>, projectId: String?): String? =
    groups.firstOrNull { group -> group.projects.any { it.id == projectId } }?.serverId

/* handed over once, never kept */
class NewChatRequests {
    private val state = MutableStateFlow<NewChatPrefill?>(null)
    val pending: StateFlow<NewChatPrefill?> = state.asStateFlow()

    fun request(prefill: NewChatPrefill) {
        state.value = prefill
    }

    fun take(): NewChatPrefill? = state.value.also { state.value = null }
}
