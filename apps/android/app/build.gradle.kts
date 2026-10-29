/* Derived from Zeron (MIT, © 2026 Wing) */
plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.compose.compiler)
}

val ndkRelease = "27.2.12479018"
val repoRoot = rootProject.projectDir.resolve("../..").canonicalFile
val coreOut = layout.buildDirectory.dir("generated/zenro-core").get().asFile
val skipCore = providers.gradleProperty("zenroSkipCore").isPresent
/* release builds need the profile without debug assertions */
val coreProfile = if (gradle.startParameter.taskNames.any { it.contains("release", ignoreCase = true) }) "mobile-dist" else "mobile"

val buildCore by tasks.registering(Exec::class) {
    description = "Builds crates/mobile-core for Android and generates Kotlin bindings."
    val ndk = System.getenv("ANDROID_NDK_HOME")
        ?: androidComponents.sdkComponents.sdkDirectory.get().dir("ndk/$ndkRelease").asFile.path
    val libs = coreOut.resolve("jniLibs")
    val skip = skipCore
    workingDir = repoRoot
    commandLine("bash", "scripts/android/build-core.sh", coreOut.path)
    environment("ANDROID_NDK_HOME", ndk)
    environment("ZENRO_ANDROID_PROFILE", coreProfile)
    onlyIf { !skip || libs.walkTopDown().none { it.name == "libzenro_mobile.so" } }
}

val noticesOut = layout.buildDirectory.dir("generated/notices").get().asFile
val copyNotices by tasks.registering(Copy::class) {
    from(repoRoot.resolve("THIRD_PARTY_NOTICES.md"))
    into(noticesOut)
}

android {
    namespace = "local.zenro.mobile"
    compileSdk = 37
    ndkVersion = ndkRelease

    defaultConfig {
        applicationId = "local.zenro.mobile"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1"
        ndk { abiFilters += (System.getenv("ZENRO_ANDROID_ABIS") ?: "arm64-v8a x86_64").split(" ").filter { it.isNotBlank() } }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    testOptions { unitTests.isReturnDefaultValues = true }

    sourceSets["main"].apply {
        kotlin.directories.add(coreOut.resolve("kotlin").path)
        jniLibs.directories.add(coreOut.resolve("jniLibs").path)
        assets.directories.add(noticesOut.path)
    }
}

/* Kotlin exceptions own `message`; core should rename it in uniffi.toml */
val patchCoreBindings by tasks.registering {
    dependsOn(buildCore)
    val bindings = coreOut.resolve("kotlin/local/zenro/mobile/core/zenro_core.kt")
    doLast {
        if (bindings.exists()) {
            bindings.writeText(
                bindings.readText()
                    .replace("val `message`: kotlin.String", "val `detail`: kotlin.String")
                    .replace("message=\${ `message` }", "message=\${ `detail` }")
                    .replace("value.`message`", "value.`detail`"),
            )
        }
    }
}

tasks.named("preBuild") { dependsOn(patchCoreBindings, copyNotices) }
tasks.matching { it.name.endsWith("Assets") }.configureEach { dependsOn(copyNotices) }

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.foundation)
    implementation(libs.compose.material3)
    testImplementation(libs.junit)
    implementation("${libs.jna.get()}@aar")
}
