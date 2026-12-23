# Luixiang Android R8 / ProGuard rules

# Preserve data models, enums, and Moshi KSP-generated JsonAdapters
-keep class com.luixiang.deskdeck.data.model.** { *; }
-keep class com.luixiang.deskdeck.data.bridge.** { *; }
-keepclassmembers class * extends com.squareup.moshi.JsonAdapter {
    public <init>(com.squareup.moshi.Moshi);
    public <init>(com.squareup.moshi.Moshi, java.lang.reflect.Type[]);
}
-keepclassmembers enum * {
    public static **[] values();
    public static ** valueOf(java.lang.String);
}

# Preserve Kotlin metadata & annotations used by Moshi / Ktor / Compose
-keepattributes Signature, InnerClasses, EnclosingMethod, RuntimeVisibleAnnotations, RuntimeVisibleParameterAnnotations

# OkHttp / Ktor optional platform integrations not present on Android runtime
-dontwarn okhttp3.**
-dontwarn okio.**
-dontwarn org.conscrypt.**
-dontwarn org.bouncycastle.**
-dontwarn org.openjsse.**
-dontwarn io.ktor.**
-dontwarn org.slf4j.**
-dontwarn java.lang.invoke.**
-dontwarn javax.annotation.**
-dontwarn com.google.errorprone.annotations.**
