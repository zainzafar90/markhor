package local.markhor.mobile.newchat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.bind
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.pullrequest.PullRequestFeed
import local.markhor.mobile.pullrequest.PullRequestScreen

@Composable
internal fun NewChatPages(
    model: MarkhorModel,
    state: NewChatState,
    start: () -> Unit,
    pick: (String, String?) -> Unit,
    added: (String, ProjectOption) -> Unit,
) {
    when (val page = state.page) {
        NewChatPage.Form -> NewChatForm(model, state, start)
        NewChatPage.Projects -> NewChatProjectPicker(state, pick, onAddFolder = { state.page = NewChatPage.Folders(it) }, onNewProject = { state.page = NewChatPage.NewProject(it) }, onPullRequests = { server, id, name -> state.page = NewChatPage.PullRequests(server, id, name) })
        is NewChatPage.Folders -> {
            val browser = remember(page.serverId) { FolderBrowser(model, model.bind(page.serverId)) }

            NewChatFolderPicker(browser, onBack = { state.page = NewChatPage.Projects }, onUse = { added(page.serverId, it) })
        }
        is NewChatPage.PullRequests -> {
            val feed = remember(page) { PullRequestFeed(model, model.bind(page.serverId), page.projectId) }

            PullRequestScreen(feed, page.name, onBack = { state.page = NewChatPage.Projects })
        }
        is NewChatPage.NewProject -> {
            val adder = remember(page.serverId) { NewProjectAdder(model, model.bind(page.serverId)) }

            NewChatProjectForm(adder, onBack = { state.page = NewChatPage.Projects }, onDone = { added(page.serverId, it) })
        }
    }
}
