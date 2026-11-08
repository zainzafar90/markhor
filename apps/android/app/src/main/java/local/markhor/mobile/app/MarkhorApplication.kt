/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.app

import android.app.Application
import local.markhor.mobile.composer.sweepUploadTemps

class MarkhorApplication : Application() {
    lateinit var model: MarkhorModel
        private set

    override fun onCreate() {
        super.onCreate()
        sweepUploadTemps(cacheDir)
        model = MarkhorModel(this)
    }
}
