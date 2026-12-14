# JNI method names must not be obfuscated/removed.
-keepclasseswithmembernames class * {
    native <methods>;
}
-keep class com.example.apk3d.Engine { *; }
