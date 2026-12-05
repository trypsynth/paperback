plugins {
	alias(libs.plugins.android.application)
	alias(libs.plugins.compose.compiler)
	alias(libs.plugins.kotlin.serialization)
	alias(libs.plugins.ktlint)
	alias(libs.plugins.detekt)
}

android {
	namespace = "dev.paperback.android"
	// Compose 1.13 needs the 37.1 APIs to compile against. Only what the app can call changes: targetSdk and minSdk below set how it behaves and where it installs.
	compileSdk {
		version = release(37) { minorApiLevel = 1 }
	}
	// Bundle builds deliver per-ABI themselves; APK builds split by ABI instead. Gradle refuses
	// to configure both at once, so each build picks exactly one of them below.
	val isBundleBuild = gradle.startParameter.taskNames.any { it.contains("bundle", ignoreCase = true) }
	defaultConfig {
		applicationId = "dev.paperback.android"
		minSdk = 24
		targetSdk = 36
		versionCode = 8
		versionName = "1.1"
		if (isBundleBuild) {
			ndk {
				// A bundle packages every ABI present in jniLibs and in dependency AARs. JNA and
				// AndroidX ship 32-bit x86 slices we have no libpaperback_core.so for, so without
				// this Play would build an x86 split that installs and then crashes on the
				// missing library. The splits block below does the same job for APK builds.
				abiFilters += listOf("armeabi-v7a", "arm64-v8a", "x86_64")
			}
		}
	}

	splits {
		abi {
			isEnable = !isBundleBuild
			reset()
			include("armeabi-v7a", "arm64-v8a", "x86_64")
			isUniversalApk = false
		}
	}

	val keystorePath = System.getenv("ANDROID_KEYSTORE_PATH")
	if (keystorePath != null) {
		signingConfigs {
			create("release") {
				storeFile = file(keystorePath)
				storePassword = System.getenv("ANDROID_STORE_PASSWORD")
				keyAlias = System.getenv("ANDROID_KEY_ALIAS")
				keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
			}
		}
	}

	buildTypes {
		release {
			isMinifyEnabled = true
			isShrinkResources = true
			ndk {
				// Without this a native crash or ANR arrives as raw addresses. SYMBOL_TABLE
				// gives Play the function names to resolve them against; FULL would add line
				// numbers as well, at several times the upload size.
				debugSymbolLevel = "SYMBOL_TABLE"
			}
			proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
			signingConfig = if (keystorePath != null) {
				signingConfigs.getByName("release")
			} else {
				signingConfigs.getByName("debug")
			}
		}
	}
	compileOptions {
		sourceCompatibility = JavaVersion.VERSION_17
		targetCompatibility = JavaVersion.VERSION_17
	}
	buildFeatures {
		compose = true
		aidl = false
		buildConfig = false
		shaders = false
	}

	packaging {
		resources {
			excludes += "/META-INF/{AL2.0,LGPL2.1}"
		}
	}
	lint {
		warningsAsErrors = true
		// These go off whenever Google ships a newer SDK or plugin, failing a build that has not changed. Renovate raises those upgrades as pull requests instead.
		disable += setOf("OldTargetApi", "AndroidGradlePluginVersion", "GradleDependency", "NewerVersionAvailable")
	}
}

kotlin {
	jvmToolchain(17)
	compilerOptions {
		allWarningsAsErrors = true
	}
}

ktlint {
	filter {
		exclude("**/uniffi/**")
	}
}

detekt {
	buildUponDefaultConfig = true
	config.setFrom(rootProject.file("config/detekt/detekt.yml"))
	source.setFrom("src/main/kotlin", "src/test/kotlin", "src/androidTest/kotlin")
	// Release compiles the same sources as debug, so checking both would only report everything twice.
	ignoredBuildTypes = listOf("release")
}

tasks.withType<dev.detekt.gradle.Detekt>().configureEach {
	exclude("**/uniffi/**")
}

// Excluding the bindings also takes them out of type resolution under AGP's built-in Kotlin (detekt/detekt#9304), and every use of them then reads as a compiler error that throws off the type-aware rules. The compiled classes put them back as a library.
tasks.withType<dev.detekt.gradle.Detekt>().matching { it.name == "detektDebug" }.configureEach {
	val compileDebugKotlin = tasks.named<org.jetbrains.kotlin.gradle.tasks.KotlinJvmCompile>("compileDebugKotlin")
	libraries.from(compileDebugKotlin.flatMap { it.destinationDirectory })
}

dependencies {
	val composeBom = platform(libs.androidx.compose.bom)
	implementation(composeBom)
	androidTestImplementation(composeBom)
	// Core Android dependencies
	implementation(libs.androidx.core.ktx)
	implementation(libs.androidx.lifecycle.runtime.ktx)
	implementation(libs.androidx.activity.compose)
	// Arch Components
	implementation(libs.androidx.lifecycle.runtime.compose)
	implementation(libs.androidx.lifecycle.viewmodel.compose)
	implementation(libs.androidx.media3.session)
	// Compose
	implementation(libs.androidx.compose.ui)
	implementation(libs.androidx.compose.ui.tooling.preview)
	implementation(libs.androidx.compose.material3)
	implementation(libs.androidx.compose.material.icons.core)
	implementation(libs.androidx.compose.material.icons.extended)
	// Tooling
	debugImplementation(libs.androidx.compose.ui.tooling)
	// Instrumented tests
	androidTestImplementation(libs.androidx.compose.ui.test.junit4)
	debugImplementation(libs.androidx.compose.ui.test.manifest)
	// Local tests: jUnit, coroutines, Android runner
	testImplementation(libs.junit)
	testImplementation(libs.kotlinx.coroutines.test)
	// Instrumented tests: jUnit rules and runners
	androidTestImplementation(libs.androidx.test.core)
	androidTestImplementation(libs.androidx.test.ext.junit)
	androidTestImplementation(libs.androidx.test.runner)
	androidTestImplementation(libs.androidx.test.espresso.core)
	// Navigation
	implementation(libs.androidx.navigation3.ui)
	implementation(libs.androidx.navigation3.runtime)
	implementation(libs.androidx.lifecycle.viewmodel.navigation3)
	// JNA for UniFFI, as the .aar: only it carries the native libraries for Android.
	implementation(libs.jna) { artifact { type = "aar" } }
}
