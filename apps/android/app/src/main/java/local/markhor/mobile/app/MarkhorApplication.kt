/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.app

import android.app.Application

class MarkhorApplication : Application() {
    lateinit var model: MarkhorModel
        private set

    override fun onCreate() {
        super.onCreate()
        model = MarkhorModel(this)
    }
}
