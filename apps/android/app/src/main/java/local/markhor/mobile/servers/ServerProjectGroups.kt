package local.markhor.mobile.servers

import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.core.ServerProjects

/* one server needs no header */
fun groupHeader(group: ServerProjects, several: Boolean): String? = when {
    !several -> null
    group.online -> group.name
    else -> "${group.name} · Offline"
}

fun firstOnline(groups: List<ServerProjects>): ServerProjects? = groups.firstOrNull { it.online }

fun withProject(groups: List<ServerProjects>, serverId: String, project: ProjectOption): List<ServerProjects> =
    groups.map { group ->
        if (group.serverId == serverId) {
            group.copy(projects = listOf(project) + group.projects.filter { it.id != project.id })
        } else {
            group
        }
    }

fun chipTitle(project: String?, server: String?, several: Boolean): String {
    val name = project ?: "No project"

    return if (several && server != null) "$name · $server" else name
}
