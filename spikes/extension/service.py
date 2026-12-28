#!/usr/bin/env python3
"""Stand-in for the real Rust service. Answers "ok" by HTTP, unix socket and D-Bus, and prints reports."""
import json, os, socket, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from gi.repository import Gio, GLib

class H(BaseHTTPRequestHandler):
    def _send(self, body):
        self.send_response(200)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Content-Type", "application/json")
        self.end_headers(); self.wfile.write(json.dumps(body).encode())
    def do_GET(self): self._send({"service": "ok"})
    def do_POST(self):
        print(self.rfile.read(int(self.headers["Content-Length"])).decode(), flush=True)
        self._send({})
    def log_message(self, *a): pass

threading.Thread(target=ThreadingHTTPServer(("127.0.0.1", 47613), H).serve_forever, daemon=True).start()

path = f"/run/user/{os.getuid()}/antigaming-spike.sock"
if os.path.exists(path): os.unlink(path)
srv = socket.socket(socket.AF_UNIX); srv.bind(path); srv.listen()
def serve():
    while True:
        c, _ = srv.accept(); c.sendall(b"ok"); c.close()
threading.Thread(target=serve, daemon=True).start()

XML = "<node><interface name='local.antigaming.Spike'><method name='Status'><arg direction='out' type='s'/></method></interface></node>"
def on_bus(conn, _name):
    conn.register_object("/", Gio.DBusNodeInfo.new_for_xml(XML).interfaces[0],
                         lambda c, s, p, i, m, a, inv: inv.return_value(GLib.Variant("(s)", ("ok",))), None, None)
Gio.bus_own_name(Gio.BusType.SESSION, "local.antigaming.Spike", Gio.BusNameOwnerFlags.NONE, on_bus, None, None)
print("service ready", file=sys.stderr, flush=True)
try: GLib.MainLoop().run()
finally: os.unlink(path)
