#!/usr/bin/env python3
"""Only for invisible-test.sh: says "done" when the invisible GNOME asks systemd to start its X11 helpers."""
from gi.repository import Gio, GLib
XML = """<node><interface name='org.freedesktop.systemd1.Manager'>
<method name='StartUnit'><arg direction='in' type='s'/><arg direction='in' type='s'/><arg direction='out' type='o'/></method>
<method name='StopUnit'><arg direction='in' type='s'/><arg direction='in' type='s'/><arg direction='out' type='o'/></method>
<method name='Subscribe'/><signal name='JobRemoved'><arg type='u'/><arg type='o'/><arg type='s'/><arg type='s'/></signal>
</interface></node>"""
def call(conn, sender, path, iface, method, args, inv):
    if method == "Subscribe":
        return inv.return_value(None)
    inv.return_value(GLib.Variant("(o)", ("/job/1",)))
    GLib.timeout_add(100, lambda: conn.emit_signal(None, "/org/freedesktop/systemd1", iface, "JobRemoved",
        GLib.Variant("(uoss)", (1, "/job/1", args[0], "done"))) and False)
def on_bus(conn, _):
    conn.register_object("/org/freedesktop/systemd1", Gio.DBusNodeInfo.new_for_xml(XML).interfaces[0], call, None, None)
Gio.bus_own_name(Gio.BusType.SESSION, "org.freedesktop.systemd1", Gio.BusNameOwnerFlags.NONE, on_bus, None, None)
GLib.MainLoop().run()
