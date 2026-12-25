# Madify for Android keeps Kotlin models for kotlinx.serialization.
-keepclassmembers class com.madify.android.** { *; }
-keep class kotlinx.serialization.** { *; }
-dontwarn okhttp3.**
-dontwarn org.conscrypt.**
