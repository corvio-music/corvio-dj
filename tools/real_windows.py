"""Pictures of the real small windows on the screen, for .github/workflows/check.yml.
They come to the front: not for a computer someone is using.

    python tools/real_windows.py path/to/corvio.exe song
"""
import ctypes as c, os, shutil, sqlite3, subprocess, sys, tempfile, time
from ctypes import wintypes as w
from PIL import ImageGrab

user = c.WinDLL("user32")
user.FindWindowW.restype = w.HWND
user.SetProcessDPIAware()
user.SystemParametersInfoW(20, 0, "", 0)
user.SetSysColors(1, (w.INT * 1)(1), (w.DWORD * 1)(0xC8D8E0))
out = "target/look"
os.makedirs(out, exist_ok=True)
for kind in ("Dash", "Disc"):
    home = tempfile.mkdtemp()
    exe = shutil.copy(sys.argv[1], home)
    os.makedirs(home + "/CorvioData")
    db = sqlite3.connect(home + "/CorvioData/corvio.db")
    db.execute("CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL)")
    db.executemany("INSERT INTO settings VALUES (?, ?)", [("widget", kind), ("auto_lyrics_online", "0")])
    db.commit()
    db.close()
    p = subprocess.Popen([exe, os.path.abspath(sys.argv[2])], env={**os.environ, "CORVIO_TEST_MIC": "none"})
    time.sleep(12)
    h = user.FindWindowW(None, "Corvio")
    ImageGrab.grab().save(f"{out}/real_{kind}_before.png")
    scan = user.MapVirtualKeyW(77, 0) << 16 | 1
    user.PostMessageW(h, 0x100, 77, scan)
    user.PostMessageW(h, 0x101, 77, scan | 0xC0000000)
    time.sleep(3)
    r = w.RECT()
    user.GetWindowRect(h, c.byref(r))
    print(kind, h, r.left, r.top, r.right, r.bottom, "ended" if p.poll() is not None else "runs", flush=True)
    user.SetWindowPos(h, 0, 200, 150, 0, 0, 0x1 | 0x4 | 0x10)
    time.sleep(1)
    ImageGrab.grab((140, 90, 900, 480)).save(f"{out}/real_{kind}.png")
    p.kill()
