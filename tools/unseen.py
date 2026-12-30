"""Run a program where nobody sees it, and say if a window appeared anyway.

    python tools/unseen.py seconds program args...

It gets a desktop of its own. A test program is run from a copy marked as one
without a terminal: antivirus holds a new program to look at it, and starts it
again in a terminal window in front of whatever is on the screen.
"""
import ctypes as c, os, shutil, struct, subprocess, sys, time
from ctypes import wintypes as w
user, kernel = c.WinDLL("user32", use_last_error=True), c.WinDLL("kernel32", use_last_error=True)
user.CreateDesktopW.restype = w.HANDLE
user.CreateDesktopW.argtypes = [w.LPCWSTR, c.c_void_p, c.c_void_p, w.DWORD, w.DWORD, c.c_void_p]
user.OpenInputDesktop.restype = w.HANDLE
Each = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
user.EnumDesktopWindows.argtypes = [w.HANDLE, Each, w.LPARAM]
kernel.GetStdHandle.restype = w.HANDLE; kernel.OpenProcess.restype = w.HANDLE
kernel.QueryFullProcessImageNameW.argtypes = [w.HANDLE, w.DWORD, w.LPWSTR, c.POINTER(w.DWORD)]
kernel.CloseHandle.argtypes = [w.HANDLE]
kernel.SetProcessAffinityMask.argtypes = [w.HANDLE, c.c_size_t]
kernel.WaitForSingleObject.argtypes = [w.HANDLE, w.DWORD]
kernel.GetExitCodeProcess.argtypes = [w.HANDLE, c.POINTER(w.DWORD)]
class Startup(c.Structure):
    _fields_ = [("cb", w.DWORD), ("r", w.LPWSTR), ("desktop", w.LPWSTR), ("title", w.LPWSTR)] + [
        (n, w.DWORD) for n in "x y xs ys xc yc fill flags".split()] + [
        ("show", w.WORD), ("cb2", w.WORD), ("r2", c.c_void_p), ("i", w.HANDLE), ("o", w.HANDLE), ("e", w.HANDLE)]
class Info(c.Structure):
    _fields_ = [("process", w.HANDLE), ("thread", w.HANDLE), ("pid", w.DWORD), ("tid", w.DWORD)]
def windows(desk):
    out = {}
    def one(h, _):
        if user.IsWindowVisible(h):
            r = w.RECT(); user.GetWindowRect(h, c.byref(r))
            if r.right - r.left > 1 and r.bottom - r.top > 1:
                t = c.create_unicode_buffer(120); user.GetWindowTextW(h, t, 120)
                k = c.create_unicode_buffer(80); user.GetClassNameW(h, k, 80)
                pid = w.DWORD(); user.GetWindowThreadProcessId(h, c.byref(pid))
                p = kernel.OpenProcess(0x1000, False, pid.value); n = c.create_unicode_buffer(300); z = w.DWORD(300)
                if p: kernel.QueryFullProcessImageNameW(p, 0, n, c.byref(z)); kernel.CloseHandle(p)
                out[h] = f"{os.path.basename(n.value)} [{k.value}] '{t.value}' {r.right-r.left}x{r.bottom-r.top}"
        return True
    user.EnumDesktopWindows(desk, Each(one), 0)
    return out
def without_terminal(exe):
    """A copy beside the program, in the way of nobody else's."""
    own = os.path.splitext(exe)[0] + "-unseen.exe"
    if not os.path.exists(own) or os.path.getmtime(own) < os.path.getmtime(exe):
        shutil.copyfile(exe, own)
        with open(own, "r+b") as f:
            f.seek(0x3C)
            # The subsystem: 3 has a terminal, 2 has none.
            f.seek(struct.unpack("<I", f.read(4))[0] + 0x5C)
            f.write(struct.pack("<H", 2))
    return own
args = sys.argv[2:]
if os.path.exists(args[0]):
    args[0] = without_terminal(os.path.abspath(args[0]))
name = f"unseen-{os.getpid()}"
desk = user.CreateDesktopW(name, None, None, 0, 0x10000000, None); assert desk
real = user.OpenInputDesktop(0, False, 0x41)
s, i = Startup(), Info(); s.cb, s.desktop, s.flags = c.sizeof(s), name, 0x100
s.i, s.o, s.e = (kernel.GetStdHandle(w.DWORD(n & 0xFFFFFFFF)) for n in (-10, -11, -12))
for h in (s.o, s.e): kernel.SetHandleInformation(w.HANDLE(h), 1, 1)
before = windows(real) if real else {}
line = c.create_unicode_buffer(subprocess.list2cmdline(args))
assert kernel.CreateProcessW(None, line, None, None, True, 0x08004000, None, None, c.byref(s), c.byref(i)), c.get_last_error()
kernel.SetProcessAffinityMask(i.process, 0x3FF)
end, seen = time.time() + float(sys.argv[1]), set()
while kernel.WaitForSingleObject(i.process, 30):
    for where, all in (("HIDDEN", windows(desk)), ("ON SCREEN", windows(real) if real else {})):
        for h, what in all.items():
            if h not in before and (where, h) not in seen:
                seen.add((where, h)); print(where, time.strftime("%H:%M:%S"), what, file=sys.stderr, flush=True)
    if time.time() > end:
        print("DID NOT END, ended it"); subprocess.run(["taskkill", "/F", "/T", "/PID", str(i.pid)], capture_output=True, creationflags=0x08000000); sys.exit(9)
code = w.DWORD(); kernel.GetExitCodeProcess(i.process, c.byref(code)); sys.exit(code.value)
