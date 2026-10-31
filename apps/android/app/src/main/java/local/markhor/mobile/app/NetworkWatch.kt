package local.markhor.mobile.app

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.os.Handler
import android.os.Looper

/* a new default network strands the open stream */
class NetworkWatch(context: Context, private val onChange: () -> Unit) : ConnectivityManager.NetworkCallback() {
    private val connectivity = context.getSystemService(ConnectivityManager::class.java)
    private var current: Network? = connectivity.activeNetwork

    init {
        connectivity.registerDefaultNetworkCallback(this, Handler(Looper.getMainLooper()))
    }

    override fun onAvailable(network: Network) {
        if (network != current) {
            current = network
            onChange()
        }
    }

    override fun onLost(network: Network) {
        current = null
    }

    fun stop() {
        connectivity.unregisterNetworkCallback(this)
    }
}
