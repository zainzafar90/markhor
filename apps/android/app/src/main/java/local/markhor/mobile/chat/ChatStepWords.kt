package local.markhor.mobile.chat

import local.markhor.mobile.core.ToolLine
import local.markhor.mobile.core.ToolStatus

enum class StepKind {
    Command, Read, Edit, Other;

    companion object {
        fun of(toolName: String): StepKind = when (toolName.lowercase()) {
            "bash", "shell", "commandexecution", "exec_command", "local_shell" -> Command
            "read", "view", "ls", "list" -> Read
            "edit", "write", "multiedit", "notebookedit", "filechange", "apply_patch", "patch" -> Edit
            else -> Other
        }
    }
}

/* a step in words: "Read features.png", "Running cargo test" */
fun stepWords(tool: ToolLine): String {
    val target = shortTarget(tool.summary)
    val running = tool.status == ToolStatus.RUNNING

    return when (StepKind.of(tool.name)) {
        StepKind.Command -> phrase(if (running) "Running" else "Ran", target, fallback = "a command")
        StepKind.Read -> phrase(if (running) "Reading" else "Read", target, fallback = "a file")
        StepKind.Edit -> phrase(if (running) "Editing" else "Edited", target, fallback = "a file")
        StepKind.Other -> phrase(if (running) "Using" else "Used", tool.name, target)
    }
}

private fun phrase(verb: String, objectText: String, detail: String = "", fallback: String = ""): String {
    val named = listOf(objectText, detail).filter { it.isNotEmpty() }.joinToString(" ")

    return "$verb ${named.ifEmpty { fallback }}"
}

/* a path shows its file name only */
private fun shortTarget(summary: String): String =
    if (summary.contains("/") && !summary.contains(" ")) summary.substringAfterLast("/") else summary
