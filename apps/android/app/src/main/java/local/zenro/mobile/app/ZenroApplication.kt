/* Derived from Zeron (MIT, © 2026 Wing) */
package local.zenro.mobile.app

import android.app.Application

class ZenroApplication : Application() {
    lateinit var model: ZenroModel
        private set

    override fun onCreate() {
        super.onCreate()
        model = ZenroModel(this)
    }
}
