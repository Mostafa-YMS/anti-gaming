#!/bin/bash
# Runs the popup test in a second GNOME that has no screen. Your own desktop is not touched.
# Usage: invisible-test.sh wayland|x11   (which kind of window the game and popup are)
cd "$(dirname "$0")"; export KIND=$1
export T=$(mktemp -d); export XDG_CONFIG_HOME=$T/config XDG_DATA_HOME=$T/data XDG_CACHE_HOME=$T/cache XDG_RUNTIME_DIR=$T/run
mkdir -p -m700 $T/config $T/data/gnome-shell/extensions $T/cache $T/run
cp -r helper@antigaming.spike $T/data/gnome-shell/extensions/
unset DISPLAY WAYLAND_DISPLAY; export GSETTINGS_BACKEND=keyfile
cat > $T/run.sh <<'IN'
gsettings set org.gnome.shell enabled-extensions "['helper@antigaming.spike']"
gsettings set org.gnome.shell welcome-dialog-last-shown-version 99
python3 fake-systemd.py & F=$!; sleep 1
gnome-shell --headless --wayland --virtual-monitor 1280x720 --wayland-display ag-test >$T/shell.log 2>&1 & G=$!
h() { gdbus call --session --timeout 5 -d local.antigaming.Helper -o /local/antigaming/Helper -m local.antigaming.Helper."$@"; }
for i in $(seq 60); do h Stack >/dev/null 2>&1 && break; sleep .25; done
export WAYLAND_DISPLAY=ag-test GDK_BACKEND=$KIND
export DISPLAY=$(grep -oiEm1 'X11 display :[0-9]+' $T/shell.log | grep -o ':.*')
echo "x display:   $DISPLAY"
export XAUTHORITY=$(ls $T/run/.mutter-Xwaylandauth* 2>/dev/null | head -1)
python3 popup.py 12 7 2>$T/popup.log & P=$!
python3 game.py 19 2>$T/game.log & A=$!
sleep 5; echo "game only:   $(h Stack)"
h PressKey >/dev/null; sleep 1; h PressKey >/dev/null   # the player is busy when the popup opens
sleep 4; echo "no helper:   $(h Stack)"
echo "raise says:  $(h Raise 'Anti Gaming popup test')"; sleep 1
echo "with helper: $(h Stack)"
grep -iE "antigaming|JS ERROR" $T/shell.log | head -5; grep -i x11 $T/shell.log | head -3; tail -3 $T/game.log $T/popup.log
kill $P $A $F; kill -9 $G
IN
timeout 40 dbus-run-session -- bash $T/run.sh 2>/dev/null
fusermount -u $T/run/doc 2>/dev/null; sleep .5; rm -rf --one-file-system "$T"
