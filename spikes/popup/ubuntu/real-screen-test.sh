#!/bin/bash
# Shows a pretend full-screen game for 20 seconds. The popup should appear over it after 8. Esc closes the game early.
cd "$(dirname "$0")"
./popup.py 8 8 2>/dev/null &
./game.py 20 2>/dev/null
wait
