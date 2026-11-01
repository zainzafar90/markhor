package local.markhor.mobile.servers

/* ticket changes with every pairing saved */
data class ServerBinding(val serverId: String, val ticket: String?)
