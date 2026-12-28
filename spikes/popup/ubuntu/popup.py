#!/usr/bin/env python3
"""Usage: popup.py [seconds on screen] [seconds to wait first]. The popup. GTK 3 with WebKit is what Tauri uses on Ubuntu, so it behaves the same as a window."""
import os, sys, gi
gi.require_version("Gtk", "3.0"); gi.require_version("WebKit2", "4.0")
from gi.repository import Gtk, GLib, WebKit2
GLib.set_prgname("antigaming-spike-popup")
w = Gtk.Window(title="Anti Gaming popup test")
w.set_default_size(460, 240); w.set_position(Gtk.WindowPosition.CENTER)
w.set_keep_above(True)
v = WebKit2.WebView()
v.load_html("<body style='font:20px sans-serif;background:#F6F7F4;color:#1B2326;text-align:center;padding-top:40px'>"
            "<b>Anti Gaming popup test</b><p>Can you see this over the game?</p></body>", None)
w.add(v); w.connect("destroy", Gtk.main_quit); 
seconds, wait = (list(map(int, sys.argv[1:])) + [10, 0][len(sys.argv) - 1:])[:2]
# The real app is already running before the game starts, so the window can open later than the program.
GLib.timeout_add_seconds(wait, w.show_all)
GLib.timeout_add_seconds(wait + seconds, Gtk.main_quit)
Gtk.main()
