package local.markhor.mobile.newchat

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.call
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.deck.failureText
import local.markhor.mobile.servers.ServerBinding

enum class NewProjectKind(val title: String) {
    Folder("New folder"),
    Clone("Clone from URL"),
}

suspend fun MarkhorModel.createProject(server: ServerBinding, name: String): Result<ProjectOption> =
    call("create project", server) { it.createProject(name) }

suspend fun MarkhorModel.cloneProject(server: ServerBinding, url: String, name: String, parent: String): Result<ProjectOption> =
    call("clone project", server) { it.cloneProject(url, name, parent) }

/* the core checks the input; errors show as text */
class NewProjectAdder(private val model: MarkhorModel, private val server: ServerBinding) {
    var kind by mutableStateOf(NewProjectKind.Folder)
    var name by mutableStateOf("")
    var url by mutableStateOf("")
    var parent by mutableStateOf("")
    var working by mutableStateOf(false)
        private set
    var error by mutableStateOf<String?>(null)
        private set

    val canSubmit: Boolean
        get() = !working && (if (kind == NewProjectKind.Folder) name.isNotBlank() else url.isNotBlank())

    suspend fun submit(): ProjectOption? {
        if (!canSubmit) {
            return null
        }

        working = true
        error = null

        val result = if (kind == NewProjectKind.Folder) model.createProject(server, name) else model.cloneProject(server, url, name, parent)

        working = false

        return result.fold(onSuccess = { it }, onFailure = { error = failureText(it); null })
    }
}
