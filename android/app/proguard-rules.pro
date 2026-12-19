# ILYAN IDE — keep the JNI bridge and Janino reachable by reflection.
-keep class com.ilyan.ide.AndroidBridge { *; }
-keep class com.ilyan.ide.JavaRunner { *; }
-keep class org.codehaus.janino.** { *; }
-keep class org.codehaus.commons.compiler.** { *; }
