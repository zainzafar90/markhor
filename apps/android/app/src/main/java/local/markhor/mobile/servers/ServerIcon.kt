package local.markhor.mobile.servers

enum class ServerKind { Laptop, Server }

/* the server sends no machine kind */
fun serverKind(name: String, host: String): ServerKind =
    if ("$name $host".lowercase().contains("mac")) ServerKind.Laptop else ServerKind.Server
