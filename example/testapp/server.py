from http.server import HTTPServer, BaseHTTPRequestHandler
import json
import os

VERSION = os.environ.get("APP_VERSION", "unknown")


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/health":
            self.respond(200, {"status": "ok", "version": VERSION})
        elif self.path == "/":
            self.respond(200, {"message": f"Hello from v{VERSION}"})
        else:
            self.respond(404, {"error": "not found"})

    def respond(self, status, body):
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(json.dumps(body).encode())


if __name__ == "__main__":
    port = int(os.environ.get("PORT", "8080"))
    server = HTTPServer(("0.0.0.0", port), Handler)
    print(f"Serving v{VERSION} on port {port}")
    server.serve_forever()
