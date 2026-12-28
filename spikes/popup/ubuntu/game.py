#!/usr/bin/env python3
"""A pretend game: a full-screen window. Closes itself after the given seconds, or with Esc."""
import sys, gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk, Gdk, GLib
w = Gtk.Window(title="Pretend game")
css = Gtk.CssProvider(); css.load_from_data(b"window{background:#1c3b2a} label{color:white;font-size:40px}")
Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(), css, 600)
w.add(Gtk.Label(label="Pretend full-screen game\nPress Esc to leave"))
w.connect("destroy", Gtk.main_quit)
w.connect("key-press-event", lambda _w, e: e.keyval == Gdk.KEY_Escape and w.destroy())
w.fullscreen(); w.show_all()
GLib.timeout_add_seconds(int(sys.argv[1]) if len(sys.argv) > 1 else 20, Gtk.main_quit)
Gtk.main()
