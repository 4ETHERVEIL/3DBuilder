package com.example.apk3d.server;

import com.example.apk3d.Engine;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;

/**
 * MCP server tertanam: menerima JSON-RPC 2.0 lewat HTTP di localhost.
 * AI klien (atau alat lain di HP) cukup POST ke http://127.0.0.1:8765/mcp
 * lalu request diteruskan ke engine Rust lewat JNI.
 */
public class McpHttpServer {
    private final int port;
    private volatile boolean running;
    private ServerSocket server;
    private Thread thread;

    public McpHttpServer(int port) { this.port = port; }

    public void start() {
        if (running) return;
        running = true;
        thread = new Thread(this::loop, "apk3d-mcp-http");
        thread.setDaemon(true);
        thread.start();
    }

    public void stop() {
        running = false;
        try { if (server != null) server.close(); } catch (Exception ignored) {}
    }

    private void loop() {
        try {
            server = new ServerSocket(port);
            while (running) {
                Socket client = server.accept();
                try { handle(client); }
                catch (Exception e) { /* koneksi putus: abaikan */ }
                finally {
                    try { client.close(); } catch (Exception ignored) {}
                }
            }
        } catch (Exception e) {
            android.util.Log.e("APK3D", "MCP server stopped: " + e.getMessage());
        }
    }

    private void handle(Socket socket) throws Exception {
        BufferedReader in = new BufferedReader(new InputStreamReader(socket.getInputStream(), StandardCharsets.UTF_8));
        String first = in.readLine();
        if (first == null || first.isEmpty()) return;
        String[] head = first.split(" ");
        String method = head.length > 0 ? head[0] : "GET";
        String path = head.length > 1 ? head[1] : "/";

        int length = 0;
        String line;
        while ((line = in.readLine()) != null && !line.isEmpty()) {
            if (line.toLowerCase(java.util.Locale.ROOT).startsWith("content-length:")) {
                try { length = Integer.parseInt(line.substring(15).trim()); } catch (Exception ignored) {}
            }
        }

        String body = "";
        if (length > 0) {
            char[] buf = new char[length];
            int read = 0;
            while (read < length) {
                int n = in.read(buf, read, length - read);
                if (n < 0) break;
                read += n;
            }
            body = new String(buf, 0, read);
        }

        String payload;
        if ("POST".equalsIgnoreCase(method) &&
            (path.startsWith("/mcp") || path.equals("/") || path.startsWith("/message"))) {
            if (body.trim().isEmpty()) {
                payload = "{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{\"code\":-32700,\"message\":\"Empty request\"}}";
            } else {
                String r = Engine.rawCall(body);
                payload = r.isEmpty() ? "{}" : r;
            }
        } else if (path.startsWith("/health")) {
            payload = "{\"status\":\"ok\",\"server\":\"apk3d-mcp\",\"transport\":\"http\"}";
        } else {
            payload = Engine.info().toString();
        }
        respond(socket, payload);
    }

    private static void respond(Socket socket, String payload) throws Exception {
        byte[] bytes = payload.getBytes(StandardCharsets.UTF_8);
        StringBuilder header = new StringBuilder();
        header.append("HTTP/1.1 200 OK\r\n");
        header.append("Content-Type: application/json; charset=utf-8\r\n");
        header.append("Content-Length: ").append(bytes.length).append("\r\n");
        header.append("Access-Control-Allow-Origin: *\r\n");
        header.append("Access-Control-Allow-Headers: Content-Type\r\n");
        header.append("Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n");
        header.append("Connection: close\r\n\r\n");
        OutputStream out = socket.getOutputStream();
        out.write(header.toString().getBytes(StandardCharsets.US_ASCII));
        out.write(bytes);
        out.flush();
    }
}
