Anti Gaming: Windows tests (about 15 minutes)
No administrator rights needed. Nothing is installed and no game is closed.
Unzip this folder first. Results are saved in results.txt here.

1. POPUP
   Double-click 1-popup.cmd, then start an offline game in full screen within 45 seconds.
   Note which popups you see (1, 2, 3), and whether the game minimises.
   Avoid online games with anti-cheat for this first test.
   If the game has a "full screen" and a "borderless" setting, try both.

2. SHARED FILE
   Double-click 2-shared.cmd once.

3. BROWSERS
   Double-click 3-browsers.cmd and leave its window open. Then, in each browser you have:
   Chrome, Edge, Brave: open chrome://extensions, turn on Developer mode, click "Load unpacked",
     and choose the "ext" folder.
   Firefox, Zen: open about:debugging#/runtime/this-firefox, click "Load Temporary Add-on",
     and choose ext\manifest.json.
   A tab opens and says PASS or FAIL.

4. SHUT DOWN
   Use the normal Shut down button, not Restart. Then start Ubuntu.
   This is what tests Fast Startup.

Send Claude the text in results.txt and your popup notes.

TO REMOVE EVERYTHING: double-click 9-remove.cmd, remove the test extension
from Chrome, Edge and Brave, then delete this folder.
