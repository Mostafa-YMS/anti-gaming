#!/usr/bin/env python3
"""The helper: the browser starts it, sends one message, and it asks the stand-in service.

Message format (Chrome and Firefox): 4 bytes of length, then JSON, over stdin/stdout.
It tries each way of reaching the service, so we learn which ones a sandboxed browser allows.
"""
import json, os, socket, struct, subprocess, sys, urllib.request

def attempt(fn):
    try:
        return fn()
    except Exception as e:
        return f"{type(e).__name__}: {e}"

def tcp():
    with urllib.request.urlopen("http://127.0.0.1:47613/status", timeout=3) as r:
        return json.load(r)["service"]

def unix():
    s = socket.socket(socket.AF_UNIX); s.settimeout(3)
    s.connect(f"/run/user/{os.getuid()}/antigaming-spike.sock")
    return s.recv(16).decode()

def dbus():
    r = subprocess.run(["dbus-send", "--session", "--print-reply=literal", "--reply-timeout=3000",
                        "--dest=local.antigaming.Spike", "/", "local.antigaming.Spike.Status"],
                       capture_output=True, text=True, timeout=5)
    return r.stdout.strip() or r.stderr.strip()

n = struct.unpack("=I", sys.stdin.buffer.read(4))[0]
sys.stdin.buffer.read(n)
label = attempt(lambda: open("/proc/self/attr/current").read().strip())
ways = {"tcp": attempt(tcp), "unixSocket": attempt(unix), "dbus": attempt(dbus)}
reply = json.dumps({"startedFrom": sys.argv[1] if len(sys.argv) > 1 else "",
                    "service": "ok" if "ok" in ways.values() else "unreachable",
                    "sandbox": label, "ways": ways}).encode()
sys.stdout.buffer.write(struct.pack("=I", len(reply)) + reply)
sys.stdout.buffer.flush()
