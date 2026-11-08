package local.markhor.mobile.composer

/* what was typed after the submitted text stays */
fun unsentAfter(current: String, submitted: String): String =
    if (current.startsWith(submitted)) current.removePrefix(submitted).trimStart('\n') else current
