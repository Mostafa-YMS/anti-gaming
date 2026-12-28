# Step 1 tests (throwaway)

Small tests of the risky parts. None of this is the real app, and the whole folder can be deleted.

| Test | Where | How |
| --- | --- | --- |
| Extension reaches the app | `extension/` | `ext/` is the extension, `host.py` the helper the browser starts, `service.py` a stand-in for the Rust service |
| Popup over a full-screen window | `popup/ubuntu/` | `invisible-test.sh wayland` or `x11` runs in a second GNOME with no screen. `real-screen-test.sh` uses your screen for 20 seconds |
| Shared file | `shared-file/` | `shared.py check`, `write` or `remove`, then the mounted Windows drive |
| Everything on Windows | `windows/` | See `windows/README.txt` |

## Results so far (Ubuntu 22.04, GNOME 42.9, 28 December 2026)

- Chromium 148: the helper starts and reaches the service by D-Bus, unix socket and local TCP.
- Brave 159 (Snap): the helper starts, but inside Brave's sandbox. D-Bus and the unix socket are refused. Local TCP works.
- Firefox 161 (Snap): the extension loads and local TCP works. The helper is not tested yet.
- Popup: it opened above a full-screen window and took focus, with X11 and Wayland windows, with and without the GNOME helper. This was an invisible GNOME with a pretend game, not a real one.
- Shared file and Windows: not run yet. The Windows scripts were written on Ubuntu and have never been run.
