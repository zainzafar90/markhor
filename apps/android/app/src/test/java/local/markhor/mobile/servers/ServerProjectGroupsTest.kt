package local.markhor.mobile.servers

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.core.ServerProjects
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ServerProjectGroupsTest {
    private fun project(id: String) = ProjectOption(id, id, "~/$id", AgentKind.CLAUDE, null)

    private val mac = ServerProjects("s1", "Mac", true, listOf(project("a")))
    private val vps = ServerProjects("s2", "VPS", false, emptyList())

    @Test
    fun oneServerHasNoHeader() {
        assertNull(groupHeader(mac, several = false))
    }

    @Test
    fun severalServersGetHeadersAndOfflineIsMarked() {
        assertEquals("Mac", groupHeader(mac, several = true))
        assertEquals("VPS · Offline", groupHeader(vps, several = true))
    }

    @Test
    fun theFirstOnlineServerIsChosenFirst() {
        assertEquals("s1", firstOnline(listOf(vps, mac))?.serverId)
        assertNull(firstOnline(listOf(vps)))
    }

    @Test
    fun anAddedFolderLeadsItsOwnServerOnly() {
        val other = ServerProjects("s3", "Box", true, listOf(project("z")))
        val next = withProject(listOf(mac, other), "s1", project("new"))

        assertEquals(listOf("new", "a"), next[0].projects.map { it.id })
        assertEquals(listOf("z"), next[1].projects.map { it.id })
    }

    @Test
    fun anAddedFolderAlreadyListedMovesToTheTop() {
        val both = ServerProjects("s1", "Mac", true, listOf(project("a"), project("b")))
        val next = withProject(listOf(both), "s1", project("b"))

        assertEquals(listOf("b", "a"), next[0].projects.map { it.id })
    }

    @Test
    fun theChipNamesTheServerOnlyWithSeveral() {
        assertEquals("api · Mac", chipTitle("api", "Mac", several = true))
        assertEquals("api", chipTitle("api", "Mac", several = false))
        assertEquals("No project", chipTitle(null, "Mac", several = false))
    }
}
