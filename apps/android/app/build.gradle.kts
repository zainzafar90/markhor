/* Derived from Zeron (MIT, © 2026 Wing) */
plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.compose.compiler)
}

val ndkRelease = "27.2.12479018"
val repoRoot = rootProject.projectDir.resolve("../..").canonicalFile
val skipCore = providers.gradleProperty("zenroSkipCore").isPresent

/* each variant gets its own core build; release never sees debug code */
val coreProfiles = mapOf("debug" to "mobile", "release" to "mobile-dist")

fun coreOut(variant: String) = layout.buildDirectory.dir("rustJniLibs/$variant").get().asFile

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

    sourceSets["main"].assets.directories.add(noticesOut.path)

    coreProfiles.keys.forEach { variant ->
        sourceSets[variant].apply {
            kotlin.directories.add(coreOut(variant).resolve("kotlin").path)
            jniLibs.directories.add(coreOut(variant).resolve("jniLibs").path)
        }
    }
}

coreProfiles.forEach { (variant, profile) ->
    val name = variant.replaceFirstChar { it.uppercase() }
    val out = coreOut(variant)

    val buildCore = tasks.register<Exec>("buildCore$name") {
        description = "Builds crates/mobile-core ($profile) for Android and generates Kotlin bindings."
        val ndk = System.getenv("ANDROID_NDK_HOME")
            ?: androidComponents.sdkComponents.sdkDirectory.get().dir("ndk/$ndkRelease").asFile.path
        val skip = skipCore
        workingDir = repoRoot
        commandLine("bash", "scripts/android/build-core.sh", out.path)
        environment("ANDROID_NDK_HOME", ndk)
        environment("ZENRO_ANDROID_PROFILE", profile)
        inputs.property("profile", profile)
        onlyIf { !skip || out.resolve("jniLibs").walkTopDown().none { it.name == "libzenro_mobile.so" } }
    }

    /* Kotlin exceptions own `message`; core should rename it in uniffi.toml */
    val patchBindings = tasks.register("patchCoreBindings$name") {
        dependsOn(buildCore)
        val bindings = out.resolve("kotlin/local/zenro/mobile/core/zenro_core.kt")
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

    tasks.matching { it.name == "pre${name}Build" }.configureEach { dependsOn(patchBindings) }
}

tasks.named("preBuild") { dependsOn(copyNotices) }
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
