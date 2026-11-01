package local.markhor.mobile.newchat

fun folderTitle(path: String?): String = path?.takeIf { it.isNotEmpty() }?.substringAfterLast('/') ?: "Home"

fun canGoUp(path: String?): Boolean = !path.isNullOrEmpty()

fun parentPath(path: String): String = path.substringBeforeLast('/', "")

fun childPath(path: String, name: String): String = if (path.isEmpty()) name else "$path/$name"

/* home itself is too broad for a project */
fun canUseFolder(path: String?, opening: Boolean, loading: Boolean): Boolean = canGoUp(path) && !opening && !loading
