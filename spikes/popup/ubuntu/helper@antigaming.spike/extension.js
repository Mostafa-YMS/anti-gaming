// The GNOME helper. It runs inside GNOME itself, so it can see and raise windows.
const { Clutter, Gio } = imports.gi;

const XML = `<node><interface name="local.antigaming.Helper">
  <method name="Raise"><arg type="s" direction="in"/><arg type="b" direction="out"/></method>
  <method name="PressKey"/>
  <method name="Stack"><arg type="s" direction="out"/></method>
</interface></node>`;

class Helper {
    enable() {
        this._dbus = Gio.DBusExportedObject.wrapJSObject(XML, this);
        this._dbus.export(Gio.DBus.session, '/local/antigaming/Helper');
        this._name = Gio.bus_own_name_on_connection(Gio.DBus.session, 'local.antigaming.Helper', 0, null, null);
    }
    disable() {
        Gio.bus_unown_name(this._name);
        this._dbus.unexport();
        this._dbus = null;
    }
    _windows() { // bottom to top, as drawn on screen
        return global.display.sort_windows_by_stacking(
            global.get_window_actors().map(a => a.meta_window));
    }
    Raise(title) {
        const w = this._windows().find(x => x.get_title() === title);
        if (!w) return false;
        w.make_above();
        w.stick();
        w.activate(global.get_current_time());
        return true;
    }
    PressKey() { // test only: pretend the player pressed "w" in the game
        this._keys = this._keys || Clutter.get_default_backend().get_default_seat()
            .create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE);
        const now = global.get_current_time() * 1000 || Date.now() * 1000;
        this._keys.notify_keyval(now, Clutter.KEY_w, Clutter.KeyState.PRESSED);
        this._keys.notify_keyval(now, Clutter.KEY_w, Clutter.KeyState.RELEASED);
    }
    Stack() {
        const focus = global.display.focus_window;
        return JSON.stringify(this._windows().map(w => ({
            title: w.get_title(), fullscreen: w.is_fullscreen(), above: w.is_above(),
            layer: w.get_layer(), focused: w === focus, x11: w.get_client_type() === 1,
        })));
    }
}
function init() { return new Helper(); }
