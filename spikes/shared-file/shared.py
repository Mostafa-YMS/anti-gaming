#!/usr/bin/env python3
"""shared.py check|write|remove <mounted Windows drive>

check   only reads: was Windows left asleep by Fast Startup, and what did it write?
write   adds 1 to Ubuntu's number and keeps Windows' number, the way the real app will
remove  deletes the test folder
"""
import json, os, shutil, sys, time
cmd, drive = sys.argv[1], sys.argv[2]
folder = os.path.join(drive, "ProgramData", "AntiGamingTest"); path = os.path.join(folder, "shared.json")

def mount_line():
    for l in open("/proc/mounts"):
        p = l.split()
        if p[1].replace("\\040", " ") == os.path.realpath(drive): return p[2] + " " + p[3]
    return "not mounted"

if cmd == "check":
    print("Mounted as:", mount_line())
    try:
        head = open(os.path.join(drive, "hiberfil.sys"), "rb").read(4)
        print("Windows state:", "ASLEEP, do not write" if head.lower() == b"hibr" else f"fully shut down ({head!r})")
    except FileNotFoundError: print("Windows state: no sleep file, so fully shut down")
    print("Shared file:", open(path, encoding="utf-8-sig").read().strip() if os.path.exists(path) else "not there yet")
elif cmd == "write":
    data = json.load(open(path, encoding="utf-8-sig")) if os.path.exists(path) else {"windows": 0, "ubuntu": 0}
    data["ubuntu"] += 1; data["last"] = "ubuntu " + time.strftime("%F %T")
    os.makedirs(folder, exist_ok=True)
    with open(path + ".new", "w") as f:            # write a new file first, then swap it in,
        json.dump(data, f); f.flush(); os.fsync(f.fileno())
    os.replace(path + ".new", path)                # so a power cut never leaves half a file
    print("Wrote:", open(path).read())
elif cmd == "remove":
    shutil.rmtree(folder, ignore_errors=True); print("Removed" if not os.path.exists(folder) else "Could not remove")
