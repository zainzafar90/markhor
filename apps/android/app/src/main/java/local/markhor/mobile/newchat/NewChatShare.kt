package local.markhor.mobile.newchat

import android.content.Context
import android.net.Uri
import androidx.compose.runtime.snapshotFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.composer.uploadUri

const val ShareFileLimit = 10
private const val ActionSend = "android.intent.action.SEND"
private const val ActionSendMany = "android.intent.action.SEND_MULTIPLE"
private const val AgentWaitMs = 10_000L

/* shared text only fills the field; files upload as picked ones do */
fun sharedPrefill(action: String?, text: String?, uris: List<String>): NewChatPrefill? {
    if (action != ActionSend && action != ActionSendMany) {
        return null
    }

    val prompt = clean(text.orEmpty(), PromptLimit)
    val files = uris.filter { it.startsWith("content://") }.take(ShareFileLimit)

    return if (prompt.isEmpty() && files.isEmpty()) null else NewChatPrefill(prompt, null, files)
}

/* waits for an agent so the upload binds a real chat */
fun uploadShared(context: Context, model: MarkhorModel, state: NewChatState, files: List<String>) {
    if (files.isEmpty()) return

    val scope = model.newChatStarter.scope

    scope.launch {
        val ready = withTimeoutOrNull(AgentWaitMs) { snapshotFlow { state.agent }.first { it != null } }

        if (ready == null) {
            state.error = "Could not attach the shared files."

            return@launch
        }

        val target = newChatUploadTarget(model, state)

        files.forEach { uploadUri(context, Uri.parse(it), target, scope) }
    }
}
