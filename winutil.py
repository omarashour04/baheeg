"""winutil.py - Windows helpers (work area, window list, DPI, autostart, wallpaper).
Everything degrades gracefully on other systems so the app can still be tested there."""
import os
import sys

IS_WIN = sys.platform == "win32"

if IS_WIN:
    import ctypes
    from ctypes import wintypes
    user32 = ctypes.windll.user32
    dwmapi = ctypes.windll.dwmapi


def set_dpi_aware():
    if not IS_WIN:
        return
    try:
        ctypes.windll.shcore.SetProcessDpiAwareness(2)
    except Exception:
        try:
            user32.SetProcessDPIAware()
        except Exception:
            pass


def work_area(root):
    """(left, top, right, bottom) of the primary monitor, excluding the taskbar."""
    if IS_WIN:
        r = wintypes.RECT()
        if user32.SystemParametersInfoW(0x0030, 0, ctypes.byref(r), 0):   # SPI_GETWORKAREA
            return r.left, r.top, r.right, r.bottom
    return 0, 0, root.winfo_screenwidth(), root.winfo_screenheight()


def screen_size(root):
    if IS_WIN:
        return user32.GetSystemMetrics(0), user32.GetSystemMetrics(1)
    return root.winfo_screenwidth(), root.winfo_screenheight()


def is_topmost(root):
    """True if the Tk window still has the always-on-top style (so we need not re-raise it over other pop-ups)."""
    if not IS_WIN:
        return False
    try:
        hwnd = user32.GetParent(root.winfo_id()) or root.winfo_id()
        return bool(user32.GetWindowLongW(hwnd, -20) & 0x8)           # WS_EX_TOPMOST
    except Exception:
        return False


def _frame_rect(hwnd):
    r = wintypes.RECT()
    # DWMWA_EXTENDED_FRAME_BOUNDS = 9: the visible rectangle without the invisible resize border
    if dwmapi.DwmGetWindowAttribute(hwnd, 9, ctypes.byref(r), ctypes.sizeof(r)) != 0:
        user32.GetWindowRect(hwnd, ctypes.byref(r))
    return r.left, r.top, r.right, r.bottom


def _segments(l, r, covers):
    """Parts of [l, r] that no rectangle in `covers` hides: [(a, b), ...]."""
    segs = [(l, r)]
    for cl, cr in covers:
        nxt = []
        for a, b in segs:
            if cr <= a or cl >= b:
                nxt.append((a, b))
                continue
            if cl > a:
                nxt.append((a, cl))
            if cr < b:
                nxt.append((cr, b))
        segs = nxt
        if not segs:
            break
    return [(a, b) for a, b in segs if b - a >= 12]


def visible_windows(min_w=200, min_h=80):
    """Top-level, visible, non-minimised app windows in z-order (top first):
    [{'hwnd','l','t','r','b','title','segs'}]  'segs' = x-ranges of the window's top edge that are really
    visible (not hidden behind a window above it) - the only places he may stand on."""
    if not IS_WIN:
        return []
    out = []
    seen = []                       # rects of windows above the current one (z-order, top first)
    my_pid = os.getpid()
    skip_titles = {"", "Program Manager", "OmarBuddy", "Windows Input Experience", "Microsoft Text Input Application", "PopupHost"}

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def cb(hwnd, _):
        try:
            if not user32.IsWindowVisible(hwnd) or user32.IsIconic(hwnd):
                return True
            n = user32.GetWindowTextLengthW(hwnd)
            if n == 0:
                return True
            buf = ctypes.create_unicode_buffer(n + 1)
            user32.GetWindowTextW(hwnd, buf, n + 1)
            title = buf.value
            if title in skip_titles:
                return True
            cloaked = wintypes.DWORD()
            dwmapi.DwmGetWindowAttribute(hwnd, 14, ctypes.byref(cloaked), ctypes.sizeof(cloaked))
            if cloaked.value:
                return True
            ex = user32.GetWindowLongW(hwnd, -20)
            if ex & 0x20:                                    # WS_EX_TRANSPARENT: click-through overlay
                return True
            if ex & 0x80000:                                 # layered: skip colour-keyed / see-through ones
                alpha = ctypes.c_ubyte()
                key = wintypes.DWORD()
                flags = wintypes.DWORD()
                if user32.GetLayeredWindowAttributes(hwnd, ctypes.byref(key), ctypes.byref(alpha), ctypes.byref(flags)):
                    if (flags.value & 1) or (flags.value & 2 and alpha.value < 235):
                        return True
            pid = wintypes.DWORD()
            user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
            if pid.value == my_pid:                          # our own menu / bubbles / umbrella
                return True
            l, t, r, b = _frame_rect(hwnd)
            if r - l < 60 or b - t < 40:
                return True
            covered_by = [(cl, cr) for (cl, ct, cr, cb_) in seen if ct <= t + 2 and cb_ > t + 2]
            seen.append((l, t, r, b))
            tool = (ex & 0x80) and not (ex & 0x40000)        # tool window without app-window flag
            if tool or r - l < min_w or b - t < min_h:
                return True
            segs = _segments(l, r, covered_by)
            if not segs:
                return True
            out.append({"hwnd": int(hwnd), "l": l, "t": t, "r": r, "b": b, "title": title, "segs": segs})
        except Exception:
            pass
        return True

    user32.EnumWindows(cb, 0)
    return out


def foreground_info():
    """(exe_name_lower_without_ext, full_path, fullscreen) of the program in front, or None.
    Reads only the process image name and the window rectangle - never the title."""
    if not IS_WIN:
        return None
    try:
        hwnd = user32.GetForegroundWindow()
        if not hwnd:
            return None
        pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        if pid.value == os.getpid():
            return None
        k32 = ctypes.windll.kernel32
        k32.OpenProcess.restype = ctypes.c_void_p
        h = k32.OpenProcess(0x1000, False, pid.value)          # PROCESS_QUERY_LIMITED_INFORMATION
        if not h:
            return None
        try:
            buf = ctypes.create_unicode_buffer(1024)
            n = wintypes.DWORD(1024)
            ok = k32.QueryFullProcessImageNameW(ctypes.c_void_p(h), 0, buf, ctypes.byref(n))
        finally:
            k32.CloseHandle(ctypes.c_void_p(h))
        if not ok:
            return None
        path = buf.value
        exe = os.path.splitext(os.path.basename(path))[0].lower()
        r = wintypes.RECT()
        user32.GetWindowRect(hwnd, ctypes.byref(r))
        sw, sh = user32.GetSystemMetrics(0), user32.GetSystemMetrics(1)
        style = user32.GetWindowLongW(hwnd, -16)
        full = (r.left <= 0 and r.top <= 0 and r.right >= sw and r.bottom >= sh and not (style & 0xC00000))
        if exe in ("explorer",) and full:                       # the desktop itself
            full = False
        return exe, path, full
    except Exception:
        return None


# ---- autostart + watchdog (current user, no admin needed) ------------------
# 1. HKCU\\...\\Run starts supervisor.py hidden at every login.
# 2. A scheduled task runs "supervisor.py --ensure" every 5 minutes: it relaunches the buddy if he
#    disappeared (crash, killed in Task Manager) unless you picked Quit (paused flag until next login).
RUN_KEY = r"Software\Microsoft\Windows\CurrentVersion\Run"
RUN_NAME = "OmarBuddy"
TASK_NAME = "OmarBuddyWatchdog"
HERE = os.path.dirname(os.path.abspath(sys.argv[0] if sys.argv and sys.argv[0] else __file__))
OFF_FLAG = os.path.join(os.environ.get("APPDATA") or os.path.expanduser("~"), "OmarBuddy", "autostart_off")


def _py_hidden():
    exe = sys.executable
    pyw = os.path.join(os.path.dirname(exe), "pythonw.exe")
    return pyw if os.path.exists(pyw) else exe


def _commands():
    """(login command, watchdog command) as strings."""
    if getattr(sys, "frozen", False):
        return '"%s"' % sys.executable, None
    sup = os.path.join(os.path.dirname(os.path.abspath(__file__)), "supervisor.py")
    base = '"%s" "%s"' % (_py_hidden(), sup)
    return base, base + " --ensure"


def _hidden_run(args):
    import subprocess
    return subprocess.run(args, capture_output=True, text=True, creationflags=0x08000000)


def get_autostart():
    if not IS_WIN:
        return False
    import winreg
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, RUN_KEY) as k:
            return bool(winreg.QueryValueEx(k, RUN_NAME)[0])
    except OSError:
        return False


def watchdog_installed():
    return IS_WIN and _hidden_run(["schtasks", "/Query", "/TN", TASK_NAME]).returncode == 0


def ensure_autostart():
    """Idempotent: (re)install login start + 5-minute watchdog unless you switched it off in the menu."""
    if not IS_WIN or os.path.exists(OFF_FLAG):
        return
    set_autostart(True, quiet=True)


def set_autostart(enable, quiet=False):
    if not IS_WIN:
        return
    import winreg
    login, watch = _commands()
    os.makedirs(os.path.dirname(OFF_FLAG), exist_ok=True)
    old_vbs = os.path.join(os.environ.get("APPDATA", ""), "Microsoft", "Windows", "Start Menu", "Programs", "Startup",
                           "OmarBuddy.vbs")
    if os.path.exists(old_vbs):
        try:
            os.remove(old_vbs)
        except OSError:
            pass
    with winreg.CreateKeyEx(winreg.HKEY_CURRENT_USER, RUN_KEY, 0, winreg.KEY_ALL_ACCESS) as k:
        if enable:
            try:
                cur = winreg.QueryValueEx(k, RUN_NAME)[0]
            except OSError:
                cur = None
            if cur != login:
                winreg.SetValueEx(k, RUN_NAME, 0, winreg.REG_SZ, login)
        else:
            try:
                winreg.DeleteValue(k, RUN_NAME)
            except OSError:
                pass
    if enable:
        try:
            os.remove(OFF_FLAG)
        except OSError:
            pass
        if watch and (not quiet or not watchdog_installed()):
            r = _hidden_run(["schtasks", "/Create", "/F", "/SC", "MINUTE", "/MO", "5", "/TN", TASK_NAME, "/TR", watch])
            if r.returncode != 0 and not quiet:
                raise RuntimeError(r.stderr.strip() or "schtasks failed")
    else:
        with open(OFF_FLAG, "w") as f:
            f.write("1")
        _hidden_run(["schtasks", "/Delete", "/F", "/TN", TASK_NAME])


def set_wallpaper(path):
    if not IS_WIN:
        return False
    return bool(user32.SystemParametersInfoW(20, 0, os.path.abspath(path), 3))   # SPI_SETDESKWALLPAPER


def open_file(path):
    if IS_WIN:
        os.startfile(path)            # noqa
    else:
        import subprocess
        subprocess.Popen(["xdg-open", path])


def get_wallpaper():
    if not IS_WIN:
        return ""
    buf = ctypes.create_unicode_buffer(520)
    user32.SystemParametersInfoW(0x0073, 520, buf, 0)       # SPI_GETDESKWALLPAPER
    return buf.value
