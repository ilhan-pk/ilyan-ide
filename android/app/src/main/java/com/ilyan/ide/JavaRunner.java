package com.ilyan.ide;

import org.codehaus.janino.SimpleCompiler;

import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;

/**
 * Compiles and runs single-project Java sources on-device using Janino.
 * Output (stdout) is captured and returned to the Rust core over JNI.
 */
public final class JavaRunner {
    private JavaRunner() {
    }

    public static String run(String source, String className) {
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        PrintStream originalOut = System.out;
        try {
            SimpleCompiler compiler = newCompiler();
            compiler.cook(source);
            Class<?> cls = Class.forName(className, true, compiler.getClassLoader());
            Method main = cls.getMethod("main", String[].class);
            PrintStream capture = new PrintStream(buffer, true, "UTF-8");
            System.setOut(capture);
            try {
                main.invoke(null, (Object) new String[0]);
                capture.flush();
            } finally {
                System.setOut(originalOut);
            }
            return truncate(buffer.toString("UTF-8"));
        } catch (Exception e) {
            System.setOut(originalOut);
            Throwable cause = (e instanceof InvocationTargetException && e.getCause() != null)
                    ? e.getCause() : e;
            StringBuilder sb = new StringBuilder();
            String produced = buffer.toString();
            if (!produced.isEmpty()) {
                sb.append(produced);
                if (!produced.endsWith("\n")) sb.append("\n");
            }
            sb.append("[error] ").append(cause.toString()).append("\n");
            for (StackTraceElement frame : cause.getStackTrace()) {
                sb.append("    at ").append(frame.toString()).append("\n");
                if (sb.length() > 8000) break;
            }
            return truncate(sb.toString());
        }
    }

    public static String compile(String source, String className) {
        try {
            SimpleCompiler compiler = newCompiler();
            compiler.cook(source);
            // Ensure the entry class was produced.
            Class.forName(className, false, compiler.getClassLoader());
            return "Compilation OK: " + className;
        } catch (Exception e) {
            Throwable cause = (e instanceof InvocationTargetException && e.getCause() != null)
                    ? e.getCause() : e;
            StringBuilder sb = new StringBuilder();
            sb.append("[error] ").append(cause.toString()).append("\n");
            for (StackTraceElement frame : cause.getStackTrace()) {
                sb.append("    at ").append(frame.toString()).append("\n");
                if (sb.length() > 8000) break;
            }
            return truncate(sb.toString());
        }
    }

    private static SimpleCompiler newCompiler() {
        SimpleCompiler compiler = new SimpleCompiler();
        compiler.setParentClassLoader(JavaRunner.class.getClassLoader());
        return compiler;
    }

    private static String truncate(String s) {
        int max = 100_000;
        if (s.length() <= max) return s;
        return s.substring(0, max) + "\n[output truncated]";
    }
}
