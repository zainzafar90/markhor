package local.markhor.mobile.pair

private const val PRIMARY = "primary"

/* first slot keeps today's key; no migration */
fun vaultAccount(slot: String): String = if (slot == PRIMARY) "pairing-v2" else "pairing-v2-$slot"
