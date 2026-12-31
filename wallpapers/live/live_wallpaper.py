"""Alexandria live wallpaper runner (Windows, pure Python standard library, no pip).

Shows index.html behind the desktop icons like a normal live wallpaper:
 - one off-screen Edge (or Chrome) app window, re-parented into the desktop WorkerW
   (no visible window, not in taskbar / Alt-Tab, icons stay clickable)
 - tray icon: pause/resume, weather, options, quit
 - auto-pauses for fullscreen apps/games, screen lock and battery saver; slows down on battery
 - one scene is drawn on every monitor; re-attaches after Explorer restart / display change
 - auto-restarts a crashed browser; Run key + 5-minute watchdog task keep it always running

  pythonw live_wallpaper.py            start (replaces a running copy)
  pythonw live_wallpaper.py --ensure   start only if not running and not stopped (watchdog)
  python  live_wallpaper.py --stop | --install | --uninstall | --status
Log: %TEMP%\\alexandria_wp.log
"""
import ctypes, ctypes.wintypes as wt, os, sys, subprocess, time, tempfile, json, threading, shutil, signal, importlib.util
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
from pathlib import Path

HERE = Path(__file__).resolve().parent
PAGE = HERE / "index.html"
POPUP = HERE / "menu_popup.py"
TMP = Path(tempfile.gettempdir())
PIDFILE, LOG = TMP / "alexandria_wp.pid", TMP / "alexandria_wp.log"
PAUSED_FLAG = TMP / "alexandria_wp.paused"
PROFILE = TMP / "alexandria_wp_profile"
SETTINGS = Path(os.environ.get("APPDATA", str(TMP))) / "AlexandriaWallpaper" / "settings.json"
TITLE = "Alexandria Pixel Wallpaper"
RUNKEY = r"Software\Microsoft\Windows\CurrentVersion\Run"
RUNNAME, TASK = "AlexandriaLiveWallpaper", "AlexandriaLiveWallpaperWatchdog"
NOWIN = 0x08000000


def log(*a):
    try:
        with open(LOG, "a", encoding="utf-8") as f:
            f.write(time.strftime("%H:%M:%S ") + " ".join(str(x) for x in a) + "\n")
    except Exception:
        pass


user32, kernel32, shell32, gdi32 = ctypes.windll.user32, ctypes.windll.kernel32, ctypes.windll.shell32, ctypes.windll.gdi32
try:
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
except Exception:
    try:
        user32.SetProcessDPIAware()
    except Exception:
        pass

HW, LP, WP = wt.HWND, wt.LPARAM, wt.WPARAM
V = ctypes.c_void_p
user32.FindWindowW.argtypes = [wt.LPCWSTR, wt.LPCWSTR]; user32.FindWindowW.restype = HW
user32.FindWindowExW.argtypes = [HW, HW, wt.LPCWSTR, wt.LPCWSTR]; user32.FindWindowExW.restype = HW
user32.SendMessageTimeoutW.argtypes = [HW, wt.UINT, WP, LP, wt.UINT, wt.UINT, ctypes.POINTER(wt.DWORD)]
user32.SetParent.argtypes = [HW, HW]; user32.SetParent.restype = HW
user32.GetParent.argtypes = [HW]; user32.GetParent.restype = HW
user32.GetWindowLongW.argtypes = [HW, ctypes.c_int]; user32.GetWindowLongW.restype = ctypes.c_long
user32.SetWindowLongW.argtypes = [HW, ctypes.c_int, ctypes.c_long]
user32.SetWindowPos.argtypes = [HW, HW, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int, wt.UINT]
user32.GetWindowTextW.argtypes = [HW, wt.LPWSTR, ctypes.c_int]
user32.GetClassNameW.argtypes = [HW, wt.LPWSTR, ctypes.c_int]
user32.IsWindow.argtypes = [HW]
user32.IsIconic.argtypes = [HW]
user32.IsZoomed.argtypes = [HW]
user32.GetForegroundWindow.restype = HW
user32.GetWindowRect.argtypes = [HW, ctypes.POINTER(wt.RECT)]
user32.MonitorFromWindow.argtypes = [HW, wt.DWORD]; user32.MonitorFromWindow.restype = V
user32.OpenInputDesktop.argtypes = [wt.DWORD, wt.BOOL, wt.DWORD]; user32.OpenInputDesktop.restype = V
user32.CloseDesktop.argtypes = [V]
WNDENUMPROC = ctypes.WINFUNCTYPE(wt.BOOL, HW, LP)
user32.EnumWindows.argtypes = [WNDENUMPROC, LP]
MONENUMPROC = ctypes.WINFUNCTYPE(wt.BOOL, V, V, ctypes.POINTER(wt.RECT), LP)
user32.EnumDisplayMonitors.argtypes = [V, V, MONENUMPROC, LP]


class MONITORINFO(ctypes.Structure):
    _fields_ = [("cbSize", wt.DWORD), ("rcMonitor", wt.RECT), ("rcWork", wt.RECT), ("dwFlags", wt.DWORD)]


class POWER(ctypes.Structure):
    _fields_ = [("ac", ctypes.c_ubyte), ("flag", ctypes.c_ubyte), ("pct", ctypes.c_ubyte), ("sys", ctypes.c_ubyte),
                ("t1", wt.DWORD), ("t2", wt.DWORD)]


user32.GetMonitorInfoW.argtypes = [V, ctypes.POINTER(MONITORINFO)]
GWL_STYLE, GWL_EXSTYLE = -16, -20
WS_CAPTION, WS_THICKFRAME, WS_SYSMENU, WS_POPUP = 0x00C00000, 0x00040000, 0x00080000, 0x80000000
WS_MIN, WS_MAX, WS_CHILD, WS_VISIBLE = 0x20000, 0x10000, 0x40000000, 0x10000000
WS_EX_APPWINDOW, WS_EX_TOOLWINDOW, WS_EX_NOACTIVATE = 0x40000, 0x80, 0x08000000
SWP_NOZORDER, SWP_FRAMECHANGED, SWP_SHOWWINDOW, SWP_NOACTIVATE = 0x4, 0x20, 0x40, 0x10
SHELL_CLASSES = ("Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "SHELLDLL_DefView")

# ------------------------------------------------------------------ settings / shared state
DEFAULTS = {"weather": None, "pause_maximized": False, "hud": False, "view": "auto", "rotate_min": 10}
cfg = dict(DEFAULTS)
state = {"user_paused": False, "auto_reason": "", "fps": 60, "monitors": [], "port": 0, "quit": False}
lock = threading.Lock()


def load_cfg():
    try:
        cfg.update(json.loads(SETTINGS.read_text(encoding="utf-8")))
    except Exception:
        pass


def save_cfg():
    try:
        SETTINGS.parent.mkdir(parents=True, exist_ok=True)
        SETTINGS.write_text(json.dumps(cfg), encoding="utf-8")
    except Exception as e:
        log("save_cfg", e)


def vscreen():
    return (user32.GetSystemMetrics(76), user32.GetSystemMetrics(77),
            user32.GetSystemMetrics(78), user32.GetSystemMetrics(79))


def monitors():
    vx, vy, _, _ = vscreen()
    out = []

    def cb(h, dc, r, l):
        rc = r.contents
        out.append([rc.left - vx, rc.top - vy, rc.right - rc.left, rc.bottom - rc.top])
        return True
    user32.EnumDisplayMonitors(None, None, MONENUMPROC(cb), 0)
    return out


# ------------------------------------------------------------------ desktop attach (WorkerW)
def find_workerw():
    progman = user32.FindWindowW("Progman", None)
    if not progman:
        return None
    res = wt.DWORD()
    for wp, lp in ((0xD, 1), (0, 0)):
        user32.SendMessageTimeoutW(progman, 0x052C, wp, lp, 0, 1000, ctypes.byref(res))
    found = [None]

    def cb(hwnd, _):
        if user32.FindWindowExW(hwnd, None, "SHELLDLL_DefView", None):
            w = user32.FindWindowExW(None, hwnd, "WorkerW", None)  # Win10 / older Win11
            if w:
                found[0] = w
        return True
    user32.EnumWindows(WNDENUMPROC(cb), 0)
    return found[0] or user32.FindWindowExW(progman, None, "WorkerW", None) or progman  # 24H2: child of Progman


def find_page_window(timeout=25):
    end = time.time() + timeout
    while time.time() < end:
        found = []

        def cb(hwnd, _):
            buf = ctypes.create_unicode_buffer(256)
            user32.GetWindowTextW(hwnd, buf, 256)
            if buf.value.startswith(TITLE):
                cls = ctypes.create_unicode_buffer(128)
                user32.GetClassNameW(hwnd, cls, 128)
                if cls.value.startswith("Chrome_WidgetWin"):
                    found.append(hwnd)
            return True
        user32.EnumWindows(WNDENUMPROC(cb), 0)
        if found:
            return found[0]
        time.sleep(0.1)
    return None


def attach(hwnd, workerw):
    _, _, sw, sh = vscreen()
    user32.SetParent(hwnd, workerw)
    st = user32.GetWindowLongW(hwnd, GWL_STYLE)
    st &= ~(WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_POPUP | WS_MIN | WS_MAX)
    user32.SetWindowLongW(hwnd, GWL_STYLE, st | WS_CHILD | WS_VISIBLE)
    ex = user32.GetWindowLongW(hwnd, GWL_EXSTYLE)
    user32.SetWindowLongW(hwnd, GWL_EXSTYLE, (ex & ~WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE)
    user32.SetWindowPos(hwnd, None, 0, 0, sw, sh, SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW | SWP_NOACTIVATE)
    log("attached", hex(hwnd or 0), "->", hex(workerw or 0), f"{sw}x{sh}")


def find_browser():
    for var in ("ProgramFiles(x86)", "ProgramFiles", "LocalAppData"):
        base = os.environ.get(var)
        if base:
            for rel in ("Microsoft/Edge/Application/msedge.exe", "Google/Chrome/Application/chrome.exe"):
                if (Path(base) / rel).exists():
                    return str(Path(base) / rel)
    return shutil.which("msedge") or shutil.which("chrome")


def launch_browser(exe):
    _, _, sw, sh = vscreen()
    PROFILE.mkdir(exist_ok=True)
    url = f"http://127.0.0.1:{state['port']}/index.html"
    # opened far off-screen so nothing is ever visible before it is moved behind the icons
    args = [exe, f"--app={url}", f"--user-data-dir={PROFILE}", "--no-first-run", "--no-default-browser-check",
            "--window-position=-32000,-32000", f"--window-size={sw},{sh}",
            "--disable-features=CalculateNativeWinOcclusion,Translate,msEdgeSidebar,msEdgeShopping",
            "--disable-backgrounding-occluded-windows", "--disable-renderer-backgrounding",
            "--disable-background-timer-throttling", "--disable-session-crashed-bubble", "--hide-crash-restore-bubble",
            "--autoplay-policy=no-user-gesture-required", "--kiosk", "--edge-kiosk-type=fullscreen"]  # kiosk: no title bar/border
    log("launch", url)
    return subprocess.Popen(args, creationflags=NOWIN)


# ------------------------------------------------------------------ auto pause / power
def foreground_blocks():
    """True when another app is fullscreen (or maximized, if enabled) so we stop drawing."""
    h = user32.GetForegroundWindow()
    if not h or user32.IsIconic(h):
        return False
    cls = ctypes.create_unicode_buffer(128)
    user32.GetClassNameW(h, cls, 128)
    if cls.value in SHELL_CLASSES:
        return False
    rc = wt.RECT()
    user32.GetWindowRect(h, ctypes.byref(rc))
    mi = MONITORINFO(); mi.cbSize = ctypes.sizeof(mi)
    if not user32.GetMonitorInfoW(user32.MonitorFromWindow(h, 2), ctypes.byref(mi)):
        return False
    m = mi.rcMonitor
    if rc.left <= m.left and rc.top <= m.top and rc.right >= m.right and rc.bottom >= m.bottom:
        return True
    return bool(cfg["pause_maximized"] and user32.IsZoomed(h))


def session_locked():
    h = user32.OpenInputDesktop(0, False, 0x0100)
    if not h:
        return True
    user32.CloseDesktop(h)
    return False


def quick_eval():
    """Cheap check, also run from window events so resume after minimize/restore is instant."""
    try:
        reason = state.get("batt", "")
        if not reason and session_locked():
            reason = "locked"
        if not reason and foreground_blocks():
            reason = "app"
        state["auto_reason"] = reason
    except Exception as e:
        log("quick_eval", repr(e))


def evaluate():
    fps, batt = 60, ""
    try:
        ps = POWER()
        if kernel32.GetSystemPowerStatus(ctypes.byref(ps)):
            if ps.ac == 0:
                fps = 30  # on battery: draw less
            if ps.sys & 1:
                batt = "battery saver"
                fps = 15
    except Exception as e:
        log("evaluate", repr(e))
    state["batt"], state["fps"], state["monitors"] = batt, fps, monitors()
    quick_eval()


# ------------------------------------------------------------------ local page server
class Handler(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_POST(self):
        path = self.path.split("?")[0]
        try:
            n = int(self.headers.get("Content-Length", 0) or 0)
            data = json.loads(self.rfile.read(n).decode("utf-8") or "{}")
        except Exception:
            data = {}
        if path == "/menu/act" and data.get("id") in menu_state["acts"]:
            fn = menu_state["acts"][data["id"]]
            args = (data.get("value"),) if getattr(fn, "__code__", None) is not None and fn.__code__.co_argcount >= 1 else ()
            threading.Thread(target=fn, args=args, daemon=True).start()
        elif path == "/tramstate" and isinstance(data, dict):
            tram_note(data)
            tram_state["d"] = data; tram_state["t"] = time.time()
        elif path == "/perf" and isinstance(data, dict):
            log("perf", json.dumps(data))
        elif path == "/wx" and isinstance(data, dict):
            wx_state["w"] = data; wx_state["t"] = time.time()
        self.send_response(200)
        self.send_header("Content-Length", "0"); self.end_headers()

    def do_GET(self):
        path = self.path.split("?")[0]
        if path == "/tram":
            with lock:
                paused = bool(state["user_paused"] or state["auto_reason"])
            body = json.dumps(tram_snapshot(paused)).encode()
            ctype = "application/json"
        elif path == "/menu":
            menu_state["fetched"] = time.time()
            body = json.dumps(menu_state["spec"] or {"items": []}).encode()
            ctype = "application/json"
        elif path == "/state":
            with lock:
                body = json.dumps({"paused": bool(state["user_paused"] or state["auto_reason"]), "fps": state["fps"],
                                   "monitors": state["monitors"], "weather": cfg["weather"], "hud": cfg["hud"],
                                   "view": cfg.get("view", "auto"), "rotate_s": int(cfg.get("rotate_min", 10)) * 60}).encode()
            ctype = "application/json"
        elif path == "/buddyw":
            body = json.dumps(buddy_call("/weather") or {"ok": False}).encode()
            ctype = "application/json"
        elif path in ("/", "/index.html"):
            body, ctype = PAGE.read_bytes(), "text/html; charset=utf-8"
        elif path.startswith("/scenes/") and path.endswith(".js"):
            f = (HERE / "scenes" / path[8:]).resolve()
            if f.parent != (HERE / "scenes").resolve() or not f.is_file():
                self.send_error(404); return
            body, ctype = f.read_bytes(), "text/javascript; charset=utf-8"
        else:
            self.send_error(404); return
        self.send_response(200)
        self.send_header("Content-Type", ctype); self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store"); self.end_headers(); self.wfile.write(body)


TRAM_PORT = 47833


class FeedHandler(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        if self.path.split("?")[0] not in ("/tram", "/"):
            self.send_error(404); return
        with lock:
            paused = bool(state["user_paused"] or state["auto_reason"])
        body = json.dumps(tram_feed(paused)).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store"); self.end_headers(); self.wfile.write(body)


def start_server():
    srv = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    state["port"] = srv.server_address[1]
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    try:  # fixed port for the buddy's tram ride: GET http://127.0.0.1:47833/tram
        srv2 = ThreadingHTTPServer(("127.0.0.1", TRAM_PORT), FeedHandler)
        threading.Thread(target=srv2.serve_forever, daemon=True).start()
    except OSError as e:
        log("tram feed port busy", e)
    threading.Thread(target=buddy_poller, daemon=True).start()


# ------------------------------------------------------------------ supervisor thread
def supervisor(exe):
    proc = hwnd = None
    last = None
    tick = 0
    while not state["quit"]:
        tick += 1
        try:
            evaluate()
            cur = (vscreen(), tuple(map(tuple, state["monitors"])))
            if proc is None or proc.poll() is not None:
                proc = launch_browser(exe)
                hwnd = find_page_window()
                w = find_workerw()
                if hwnd and w:
                    attach(hwnd, w)
                else:
                    log("window/workerw not found", hwnd, w)
                last = cur
            elif hwnd and not user32.IsWindow(hwnd):
                kill_tree(proc.pid); proc = hwnd = None
            elif tick % 4 == 0 or cur != last:
                w = find_workerw()
                if hwnd and w and (user32.GetParent(hwnd) != w or cur != last):
                    attach(hwnd, w); last = cur  # explorer restarted / display change / sleep
        except Exception as e:
            log("supervisor", repr(e))
        time.sleep(0.4)
    if proc and proc.poll() is None:
        kill_tree(proc.pid)


# ------------------------------------------------------------------ tray icon
class NID(ctypes.Structure):
    _fields_ = [("cbSize", wt.DWORD), ("hWnd", HW), ("uID", wt.UINT), ("uFlags", wt.UINT), ("cb", wt.UINT),
                ("hIcon", V), ("szTip", wt.WCHAR * 128), ("dwState", wt.DWORD), ("dwStateMask", wt.DWORD),
                ("szInfo", wt.WCHAR * 256), ("ver", wt.UINT), ("szInfoTitle", wt.WCHAR * 64), ("dwInfoFlags", wt.DWORD),
                ("guid", ctypes.c_ubyte * 16), ("hBalloon", V)]


WNDPROC = ctypes.WINFUNCTYPE(ctypes.c_ssize_t, HW, wt.UINT, WP, LP)


class WNDCLASS(ctypes.Structure):
    _fields_ = [("style", wt.UINT), ("proc", WNDPROC), ("cbCls", ctypes.c_int), ("cbWnd", ctypes.c_int), ("inst", V),
                ("icon", V), ("cursor", V), ("brush", V), ("menu", wt.LPCWSTR), ("name", wt.LPCWSTR)]


class ICONINFO(ctypes.Structure):
    _fields_ = [("fIcon", wt.BOOL), ("xHot", wt.DWORD), ("yHot", wt.DWORD), ("mask", V), ("color", V)]


user32.DefWindowProcW.argtypes = [HW, wt.UINT, WP, LP]; user32.DefWindowProcW.restype = ctypes.c_ssize_t
user32.CreateWindowExW.argtypes = [wt.DWORD, wt.LPCWSTR, wt.LPCWSTR, wt.DWORD, ctypes.c_int, ctypes.c_int, ctypes.c_int,
                                   ctypes.c_int, HW, V, V, V]
user32.CreateWindowExW.restype = HW
user32.RegisterClassW.argtypes = [ctypes.POINTER(WNDCLASS)]
user32.AppendMenuW.argtypes = [V, wt.UINT, ctypes.c_size_t, wt.LPCWSTR]
user32.CreatePopupMenu.restype = V
user32.TrackPopupMenu.argtypes = [V, wt.UINT, ctypes.c_int, ctypes.c_int, ctypes.c_int, HW, V]
user32.DestroyMenu.argtypes = [V]
user32.SetForegroundWindow.argtypes = [HW]
user32.PostMessageW.argtypes = [HW, wt.UINT, WP, LP]
user32.CreateIconIndirect.argtypes = [ctypes.POINTER(ICONINFO)]; user32.CreateIconIndirect.restype = V
gdi32.CreateBitmap.argtypes = [ctypes.c_int, ctypes.c_int, wt.UINT, wt.UINT, V]; gdi32.CreateBitmap.restype = V
kernel32.GetModuleHandleW.argtypes = [wt.LPCWSTR]; kernel32.GetModuleHandleW.restype = V
shell32.Shell_NotifyIconW.argtypes = [wt.DWORD, ctypes.POINTER(NID)]

WM_TRAY = 0x8001
WEATHERS = [("Live (real weather)", None), ("Clear", "clear"), ("Partly cloudy", "partly"), ("Overcast", "overcast"),
            ("Rain", "rain"), ("Thunderstorm", "storm"), ("Fog", "fog")]
_tray = {"hwnd": None, "icon": None, "created_msg": 0}


def make_icon():
    S, px = 16, []
    for y in range(S):
        for x in range(S):
            if y >= 11:
                c = (0xC8, 0x84, 0x2F) if (x + y) % 5 else (0xF6, 0xC0, 0x74)   # sea (B,G,R)
            elif (x - 11) ** 2 + (y - 5) ** 2 <= 9:
                c = (0xB0, 0xF0, 0xFF)                                         # sun
            else:
                c = (0x9A, 0x4A + y * 6, 0xC0 + y * 3)                         # dusk sky
            px += [c[0], c[1], c[2], 255]
    color = gdi32.CreateBitmap(S, S, 1, 32, (ctypes.c_ubyte * len(px))(*px))
    mask = gdi32.CreateBitmap(S, S, 1, 1, (ctypes.c_ubyte * 32)(*([0] * 32)))
    ii = ICONINFO(True, 0, 0, mask, color)
    return user32.CreateIconIndirect(ctypes.byref(ii))


def tray_notify(add, hwnd=None):
    nid = NID(); nid.cbSize = ctypes.sizeof(NID); nid.hWnd = hwnd or _tray["hwnd"]; nid.uID = 1
    nid.uFlags = 0x7; nid.cb = WM_TRAY; nid.hIcon = _tray["icon"]; nid.szTip = "Alexandria live wallpaper"
    shell32.Shell_NotifyIconW(0 if add else 2, ctypes.byref(nid))


BUDDY = "http://127.0.0.1:47832"
BUDDY_OUTFITS = ["Blue Shirt", "Black Hoodie", "Hood Up", "Green Tee", "Arcade Champ", "Ferrari Jacket"]
BUDDY_DO = ["wave", "jump", "dance", "guitar", "pushup", "kick", "phone", "coffee", "tea", "yawn", "sleep", "love", "cheer"]


BUDDY_DO_LABELS = {"tea": "Sit and drink tea"}


def buddy_call(path, body=None, timeout=0.6):
    """Talk to the desktop buddy's local control interface. Returns parsed JSON or None."""
    import urllib.request
    try:
        data = None if body is None else json.dumps(body).encode()
        req = urllib.request.Request(BUDDY + path, data=data, headers={"Content-Type": "application/json"})
        with urllib.request.urlopen(req, timeout=timeout) as r:
            return json.loads(r.read().decode() or "{}")
    except Exception:
        return None


def buddy_start():
    d = HERE.parent.parent  # the buddy is at the root of this repo
    sup = d / "supervisor.py"
    if not sup.exists():
        log("buddy supervisor not found", sup); return
    exe = Path(sys.executable)
    pyw = exe.with_name("pythonw.exe")
    subprocess.Popen([str(pyw if pyw.exists() else exe), str(sup)], cwd=str(d), creationflags=NOWIN,
                     stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def build_buddy_menu(menu):
    """Appends a Buddy submenu; returns {menu id: action} for the ids it created."""
    acts, nid = {}, [1000]
    st_ = buddy_call("/status")
    sub = user32.CreatePopupMenu()

    def add(parent, label, action, checked=False, disabled=False):
        i = nid[0]; nid[0] += 1; acts[i] = action
        user32.AppendMenuW(parent, (0x8 if checked else 0) | (0x1 if disabled else 0), i, label)

    if st_ is None:
        add(sub, "Buddy is not running  -  Start buddy", ("start", None))
    else:
        vis = bool(st_.get("visible", True))
        add(sub, "Hide buddy" if vis else "Show buddy", ("hide" if vis else "show", None))
        cur = str(st_.get("outfit", ""))
        so = user32.CreatePopupMenu()
        add(so, "Next outfit", ("outfit", "next")); add(so, "Previous outfit", ("outfit", "prev"))
        user32.AppendMenuW(so, 0x800, 0, None)
        for o in BUDDY_OUTFITS:
            add(so, o, ("outfit", o), checked=(o == cur))
        user32.AppendMenuW(sub, 0x10, so, "Outfit")
        add(sub, "Mute", ("mute", "toggle"), checked=bool(st_.get("muted")))
        sp = user32.CreatePopupMenu()
        add(sp, "Pomodoro 25 / 5", ("pomodoro", "25/5")); add(sp, "Pomodoro 50 / 10", ("pomodoro", "50/10"))
        add(sp, "Stop Pomodoro", ("pomodoro", "stop"))
        user32.AppendMenuW(sp, 0x800, 0, None)
        for m in (5, 10, 15, 30):
            add(sp, f"Timer {m} min", ("timer", m))
        add(sp, "Cancel timer", ("timer", 0))
        user32.AppendMenuW(sub, 0x10, sp, "Pomodoro and timer")
        sd = user32.CreatePopupMenu()
        for a in BUDDY_DO:
            add(sd, BUDDY_DO_LABELS.get(a, a.capitalize()), ("do", a))
        user32.AppendMenuW(sub, 0x10, sd, "Make him...")
        add(sub, "Say hi", ("say", "Hi Omar!"))
        so2 = user32.CreatePopupMenu()
        for key, label in (("follow", "Follow the cursor"), ("windows", "Walk on windows"), ("talk", "Talk"), ("reminders", "Reminders")):
            on = bool(st_.get(key))
            add(so2, label, (key, "false" if on else "true"), checked=on)
        gnd = str(st_.get("ground", ""))
        user32.AppendMenuW(so2, 0x800, 0, None)
        add(so2, "Ground: taskbar", ("ground", "taskbar"), checked=(gnd == "taskbar"))
        add(so2, "Ground: wallpaper strip", ("ground", "wallpaper"), checked=(gnd == "wallpaper"))
        user32.AppendMenuW(sub, 0x10, so2, "Behaviour")
        user32.AppendMenuW(sub, 0x800, 0, None)
        add(sub, "Quit buddy", ("quit", None))
    user32.AppendMenuW(menu, 0x10, sub, "Buddy")
    return acts


def run_buddy_action(act):
    cmd, val = act
    if cmd == "start":
        buddy_start(); return
    body = {"cmd": cmd}
    if val is not None:
        body["value"] = val.lower() == "true" if val in ("true", "false") else val
    buddy_call("/cmd", body, timeout=2.0)


tram_state = {}


tram_ids = {"id": 0, "vis": False, "phase": ""}


def tram_note(d):
    """Counts stops: stop_id changes whenever a new tram starts its approach."""
    vis, ph = bool(d.get("visible")), d.get("phase", "")
    if vis and (not tram_ids["vis"] or (tram_ids["phase"] == "departing" and ph == "approaching")):
        tram_ids["id"] += 1
    tram_ids["vis"], tram_ids["phase"] = vis, ph


def tram_feed(paused):
    """Compact feed for the buddy: all x values in screen pixels of the primary monitor."""
    d, t = tram_state.get("d"), tram_state.get("t", 0)
    if not d or time.time() - t > 2.0 or paused or not d.get("visible"):
        return {"present": False, "phase": "idle", "x": None, "door_x": None, "stop_x": None, "vx": 0,
                "stop_id": tram_ids["id"]}
    m = (d.get("monitors") or [{}])[0]
    ph = d.get("phase", "")
    l, r = m.get("tram_left_px"), m.get("tram_right_px")
    return {"present": True, "phase": "stopped" if ph == "stopping" else ph,
            "x": round((l + r) / 2, 1) if l is not None and r is not None else m.get("x_px"),
            "door_x": m.get("door_x_px"), "stop_x": m.get("stop_x_px"), "vx": m.get("speed_px_s", 0),
            "stop_id": tram_ids["id"], "door_open": d.get("door_open"), "direction": d.get("direction"),
            "line": d.get("line"), "tram_left": l, "tram_right": r, "floor_y": m.get("floor_y_px"),
            "rect": m.get("rect")}


def tram_snapshot(paused):
    """Live tram position for other apps (e.g. the buddy), in real screen pixels per monitor."""
    d, t = tram_state.get("d"), tram_state.get("t", 0)
    age = time.time() - t
    if not d or age > 2.0 or paused:
        out = {"visible": False, "phase": "idle", "age_s": round(age, 1) if d else None, "monitors": []}
        if d:
            for k in ("next_tram_in_s", "next_line", "cycle_s"):
                out[k] = d.get(k)
        return out
    out = dict(d); out["age_s"] = round(age, 2)
    m0 = (d.get("monitors") or [{}])[0]
    for k, v in m0.items():
        if k != "rect":
            out.setdefault(k, v)
    out["rect"] = m0.get("rect")
    return out


WM_STOCK = 0x8003
menu_state = {"spec": None, "acts": {}, "proc": None, "fetched": 0.0}
wx_state = {}
WMO = {0: "Clear", 1: "Mostly clear", 2: "Partly cloudy", 3: "Overcast", 45: "Fog", 48: "Fog", 51: "Drizzle", 53: "Drizzle",
       55: "Drizzle", 56: "Freezing drizzle", 57: "Freezing drizzle", 61: "Light rain", 63: "Rain", 65: "Heavy rain",
       66: "Freezing rain", 67: "Freezing rain", 71: "Light snow", 73: "Snow", 75: "Heavy snow", 77: "Snow grains",
       80: "Showers", 81: "Showers", 82: "Heavy showers", 85: "Snow showers", 86: "Snow showers", 95: "Thunderstorm",
       96: "Thunderstorm", 99: "Thunderstorm"}


buddy_cache = {}


def buddy_poller():
    """Keeps the buddy's status and weather fresh in the background so opening the menu is instant."""
    while True:
        for p in ("/status", "/weather"):
            buddy_cache[p] = (time.time(), buddy_call(p, timeout=0.5))
        time.sleep(2.5)


def buddy_cached(path):
    v = buddy_cache.get(path)
    if v and time.time() - v[0] < 8:
        return v[1]
    return buddy_call(path)


def weather_status():
    w = wx_state.get("w")
    try:
        if w and time.time() - wx_state.get("t", 0) < 3 * 3600:
            parts = [f"{float(w['temp']):.0f}°C", WMO.get(int(w["code"]), "")]
            if w.get("wind") is not None:
                parts.append(f"Wind {float(w['wind']):.0f} km/h")
            return " · ".join(p for p in parts if p)
        b = buddy_cached("/weather")
        if b and b.get("ok"):
            parts = [f"{float(b['temp_c']):.0f}°C", str(b.get("desc", "")), f"Wind {float(b['wind_kmh']):.0f} km/h"]
            return " · ".join(p for p in parts if p and p != "Wind 0 km/h")
    except Exception:
        pass
    return "Live weather"


def fmt_left(sec):
    sec = max(0, int(sec))
    return f"{sec // 3600}:{sec % 3600 // 60:02d}:{sec % 60:02d}" if sec >= 3600 else f"{sec // 60}:{sec % 60:02d}"


def timer_page(st_, bud, act):
    """Timer page of the Buddy menu: live status, cancel/pause rows while running, quick chips, custom minutes."""
    pi = []
    left = float(st_.get("timer_left_s") or 0)
    pom = st_.get("pomodoro")
    pom_on = bool(pom) and str(pom).lower() not in ("off", "stop", "stopped", "none", "false", "0", "{}")
    if left > 0:
        lab = str(st_.get("timer_label") or "").strip()
        paused = bool(st_.get("timer_paused"))
        pi.append({"t": "head", "label": "Running timer"})
        pi.append({"t": "item", "id": None, "disabled": True, "icon": "timer",
                   "label": f"{fmt_left(left)} left" + (f" - {lab}" if lab else ""), "hint": "paused" if paused else ""})
        pi.append({"t": "item", "id": bud("timer", "resume" if paused else "pause"), "icon": "play" if paused else "pause",
                   "label": "Resume timer" if paused else "Pause timer"})
        pi.append({"t": "item", "id": bud("timer", 0), "icon": "power", "label": "Cancel timer"})
    if pom_on:
        pi.append({"t": "head", "label": "Pomodoro"})
        pi.append({"t": "item", "id": None, "disabled": True, "icon": "timer", "label": "Pomodoro running",
                   "hint": str(pom)[:14] if isinstance(pom, str) else ""})
        pi.append({"t": "item", "id": bud("pomodoro", "pause"), "icon": "pause", "label": "Pause Pomodoro"})
        pi.append({"t": "item", "id": bud("pomodoro", "resume"), "icon": "play", "label": "Resume Pomodoro"})
        pi.append({"t": "item", "id": bud("pomodoro", "stop"), "icon": "power", "label": "Stop Pomodoro"})
    pi.append({"t": "head", "label": "Start a timer"})
    pi += [{"t": "item", "id": bud("timer", m), "label": f"{m} min", "icon": "timer"} for m in (5, 10, 15, 25, 45, 60)]

    def custom(v=None):
        try:
            m = float(str(v).replace(",", ".").strip())
        except Exception:
            return
        if 0 < m <= 600:
            run_buddy_action(("timer", int(m) if m == int(m) else round(m, 1)))
    pi.append({"t": "entry", "id": act(custom), "label": "Custom minutes", "icon": "timer", "hint": "type a number"})
    pi.append({"t": "head", "label": "Pomodoro"})
    pi.append({"t": "item", "id": bud("pomodoro", "25/5"), "label": "Pomodoro 25 / 5", "icon": "timer"})
    pi.append({"t": "item", "id": bud("pomodoro", "50/10"), "label": "Pomodoro 50 / 10", "icon": "timer"})
    return pi


VIEW_LABELS = [("harbour", "Corniche harbour"), ("biblio", "Bibliotheca Alexandrina"), ("aerial", "Alexandria from above"),
               ("qaitbay", "Qaitbay Citadel"), ("stanley", "Stanley Bridge"), ("montaza", "Montaza Palace"),
               ("raml", "Raml Station")]


def build_spec():
    with lock:
        paused, auto = state["user_paused"], state["auto_reason"]
    acts, n = {}, [1]

    def act(fn):
        i = n[0]; n[0] += 1; acts[i] = fn
        return i

    def flip(key):
        def f():
            cfg[key] = not cfg[key]; save_cfg()
        return f

    def bud(cmd, val=None):
        return act(lambda: run_buddy_action((cmd, val)))

    def pause_toggle():
        state["user_paused"] = not state["user_paused"]

    def setcfg(**kw):
        def f():
            cfg.update(kw); save_cfg()
        return f

    cv, rm = cfg.get("view", "auto"), int(cfg.get("rotate_min", 10))
    vi = [{"t": "item", "id": act(setcfg(view="auto")), "label": "Auto-rotate", "icon": "play", "checked": cv == "auto"}, {"t": "sep"}]
    vi += [{"t": "item", "id": act(setcfg(view=k)), "label": lab, "icon": "dot", "checked": cv == k} for k, lab in VIEW_LABELS]
    vi += [{"t": "sep"}, {"t": "head", "label": "Rotate every"}]
    vi += [{"t": "item", "id": act(setcfg(rotate_min=m)), "label": f"{m} min", "icon": "timer", "checked": rm == m}
           for m in (5, 10, 30, 60)]

    items = [
        {"t": "sub", "label": "View", "icon": "window", "items": vi},
        {"t": "item", "id": act(pause_toggle), "label": "Resume wallpaper" if paused else "Pause wallpaper",
         "icon": "play" if paused else "pause"},
        {"t": "toggle", "id": act(flip("pause_maximized")), "label": "Pause on maximized windows", "icon": "window",
         "on": bool(cfg["pause_maximized"])},
        {"t": "toggle", "id": act(flip("hud")), "label": "Show weather text", "icon": "text", "on": bool(cfg["hud"])},
        {"t": "toggle", "id": act(lambda: autostart(not autostart_status())), "label": "Start with Windows",
         "icon": "power", "on": bool(autostart_status())},
        {"t": "head", "label": "Buddy"}]
    st_ = buddy_cached("/status")
    if st_ is None:
        items.append({"t": "item", "id": act(buddy_start), "label": "Start buddy", "icon": "paw", "hint": "not running"})
    else:
        vis = bool(st_.get("visible", True))
        items.append({"t": "item", "id": bud("hide" if vis else "show"), "label": "Hide buddy" if vis else "Show buddy",
                      "icon": "eye"})
        cur = str(st_.get("outfit", ""))
        oi = [{"t": "item", "id": bud("outfit", "next"), "label": "Next outfit", "icon": "hanger"},
              {"t": "item", "id": bud("outfit", "prev"), "label": "Previous outfit", "icon": "hanger"}, {"t": "sep"}]
        oi += [{"t": "item", "id": bud("outfit", o), "label": o, "icon": "dot", "checked": o == cur} for o in BUDDY_OUTFITS]
        items.append({"t": "sub", "label": "Outfit", "icon": "hanger", "items": oi})
        items.append({"t": "toggle", "id": bud("mute", "toggle"), "label": "Mute", "icon": "mute", "on": bool(st_.get("muted"))})
        pi = timer_page(st_, bud, act)
        items.append({"t": "sub", "label": "Pomodoro and timer", "icon": "timer", "items": pi})
        items.append({"t": "sub", "label": "Make him...", "icon": "spark",
                      "items": [{"t": "item", "id": bud("do", a), "label": BUDDY_DO_LABELS.get(a, a.capitalize()), "icon": "spark"} for a in BUDDY_DO]})
        items.append({"t": "item", "id": bud("say", "Hi Omar!"), "label": "Say hi", "icon": "chat"})
        bi = []
        for key, label in (("follow", "Follow the cursor"), ("windows", "Walk on windows"), ("talk", "Talk"),
                           ("reminders", "Reminders")):
            on = bool(st_.get(key))
            bi.append({"t": "toggle", "id": bud(key, "false" if on else "true"), "label": label, "icon": "gear", "on": on})
        gnd = str(st_.get("ground", ""))
        bi += [{"t": "sep"},
               {"t": "item", "id": bud("ground", "taskbar"), "label": "Ground: taskbar", "icon": "boot", "checked": gnd == "taskbar"},
               {"t": "item", "id": bud("ground", "wallpaper"), "label": "Ground: wallpaper strip", "icon": "boot",
                "checked": gnd == "wallpaper"}]
        items.append({"t": "sub", "label": "Behaviour", "icon": "gear", "items": bi})
        items.append({"t": "item", "id": bud("quit"), "label": "Quit buddy", "icon": "power"})
    items += [{"t": "sep"}, {"t": "danger", "id": act(quit_now), "label": "Quit wallpaper", "icon": "power"}]
    status = weather_status()
    header = {"title": "Alexandria", "status": status,
              "state": "paused" if paused else ("auto" if auto else "live"),
              "state_label": "Paused" if paused else ("Auto-paused" if auto else "Live")}
    return {"header": header, "items": items}, acts


def popup_ok():
    return POPUP.exists() and importlib.util.find_spec("tkinter") is not None


def popup_watch(proc):
    time.sleep(3.0)
    if not menu_state["fetched"] or proc.poll() not in (None, 0) and time.time() - menu_state["fetched"] > 5:
        try:
            user32.PostMessageW(_tray["hwnd"], WM_STOCK, 0, 0)  # popup did not come up: show the classic menu
        except Exception:
            pass


def show_menu():
    if not popup_ok():
        return show_menu_stock()
    pr = menu_state["proc"]
    if pr is not None and pr.poll() is None:  # a second click closes the open popup
        try:
            pr.kill()
        except Exception:
            pass
        menu_state["proc"] = None
        return
    menu_state["spec"], menu_state["acts"] = build_spec()
    menu_state["fetched"] = 0.0
    exe = Path(sys.executable)
    pyw = exe.with_name("pythonw.exe")
    try:
        menu_state["proc"] = subprocess.Popen([str(pyw if pyw.exists() else exe), str(POPUP), str(state["port"])],
                                              cwd=str(HERE), creationflags=NOWIN, stdin=subprocess.DEVNULL,
                                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    except Exception:
        return show_menu_stock()
    threading.Thread(target=popup_watch, args=(menu_state["proc"],), daemon=True).start()


def show_menu_stock():
    h = _tray["hwnd"]
    with lock:
        paused, auto = state["user_paused"], state["auto_reason"]
    menu = user32.CreatePopupMenu()
    cfg["weather"] = None  # weather is always the live pulled reading, no manual override
    user32.AppendMenuW(menu, 0x2, 0, "Alexandria live wallpaper" + (f"  (auto-paused: {auto})" if auto else ""))
    user32.AppendMenuW(menu, 0x800, 0, None)
    user32.AppendMenuW(menu, 0, 1, "Resume" if paused else "Pause")
    user32.AppendMenuW(menu, 0x8 if cfg["pause_maximized"] else 0, 2, "Pause when a window is maximized")
    user32.AppendMenuW(menu, 0x8 if cfg["hud"] else 0, 3, "Show weather text")
    user32.AppendMenuW(menu, 0x8 if autostart_status() else 0, 4, "Start with Windows")
    user32.AppendMenuW(menu, 0x800, 0, None)
    bacts = build_buddy_menu(menu)
    user32.AppendMenuW(menu, 0x800, 0, None)
    user32.AppendMenuW(menu, 0, 9, "Quit (restore normal wallpaper)")
    pt = wt.POINT(); user32.GetCursorPos(ctypes.byref(pt))
    user32.SetForegroundWindow(h)
    cmd = user32.TrackPopupMenu(menu, 0x100 | 0x20, pt.x, pt.y, 0, h, None)  # RETURNCMD | BOTTOMALIGN
    user32.PostMessageW(h, 0, 0, 0)
    user32.DestroyMenu(menu)
    if cmd == 1:
        state["user_paused"] = not state["user_paused"]
    elif 100 <= cmd < 100 + len(WEATHERS):
        cfg["weather"] = WEATHERS[cmd - 100][1]; save_cfg()
    elif cmd == 2:
        cfg["pause_maximized"] = not cfg["pause_maximized"]; save_cfg()
    elif cmd == 3:
        cfg["hud"] = not cfg["hud"]; save_cfg()
    elif cmd == 4:
        autostart(not autostart_status())
    elif cmd in bacts:
        threading.Thread(target=run_buddy_action, args=(bacts[cmd],), daemon=True).start()
    elif cmd == 9:
        quit_now()


def quit_now():
    state["quit"] = True
    PAUSED_FLAG.write_text("1")  # deliberate quit: the watchdog stays quiet until it is started again
    try:
        tray_notify(False)
    except Exception:
        pass
    time.sleep(0.3)
    kill_edge_profile()
    PIDFILE.unlink(missing_ok=True)
    restore_desktop()
    os._exit(0)


@WNDPROC
def wndproc(hwnd, msg, wp, lp):
    try:
        if msg == WM_STOCK:
            show_menu_stock(); return 0
        if msg == WM_TRAY and lp in (0x205, 0x202):  # right / left button up
            show_menu(); return 0
        if _tray["created_msg"] and msg == _tray["created_msg"]:  # explorer restarted: put the icon back
            tray_notify(True); return 0
        if msg == 0x0002:  # WM_DESTROY
            user32.PostQuitMessage(0); return 0
    except Exception as e:
        log("wndproc", repr(e))
    return user32.DefWindowProcW(hwnd, msg, wp, lp)


WINEVENTPROC = ctypes.WINFUNCTYPE(None, V, wt.DWORD, HW, wt.LONG, wt.LONG, wt.DWORD, wt.DWORD)
user32.SetWinEventHook.argtypes = [wt.DWORD, wt.DWORD, V, WINEVENTPROC, wt.DWORD, wt.DWORD, wt.DWORD]
user32.SetWinEventHook.restype = V


@WINEVENTPROC
def winevent(hook, event, hwnd, id_obj, id_child, tid, ms):
    try:  # foreground change / minimize / restore / fullscreen exit -> re-check immediately
        if event == 0x800B and (id_obj != 0 or hwnd != user32.GetForegroundWindow()):
            return
        quick_eval()
    except Exception:
        pass


def install_hooks():
    for lo, hi in ((0x3, 0x3), (0x16, 0x17), (0x800B, 0x800B)):  # FOREGROUND, MINIMIZESTART/END, LOCATIONCHANGE
        user32.SetWinEventHook(lo, hi, None, winevent, 0, 0, 2)  # OUTOFCONTEXT | SKIPOWNPROCESS


def tray_loop():
    install_hooks()
    try:
        wc = WNDCLASS(); wc.proc = wndproc; wc.name = "AlexandriaWpTray"; wc.inst = kernel32.GetModuleHandleW(None)
        user32.RegisterClassW(ctypes.byref(wc))
        _tray["hwnd"] = user32.CreateWindowExW(0, "AlexandriaWpTray", "AlexandriaWpTray", 0, 0, 0, 0, 0, None, None, wc.inst, None)
        _tray["icon"] = make_icon()
        _tray["created_msg"] = user32.RegisterWindowMessageW("TaskbarCreated")
        tray_notify(True)
    except Exception as e:
        log("tray failed", repr(e))
    msg = wt.MSG()
    while user32.GetMessageW(ctypes.byref(msg), None, 0, 0) > 0:
        user32.TranslateMessage(ctypes.byref(msg)); user32.DispatchMessageW(ctypes.byref(msg))


# ------------------------------------------------------------------ process helpers / install
def read_pid():
    try:
        return int(PIDFILE.read_text().strip())
    except Exception:
        return None


def pid_alive(pid):
    if not pid:
        return False
    h = kernel32.OpenProcess(0x1000, False, pid)
    if not h:
        return False
    code = wt.DWORD(); kernel32.GetExitCodeProcess(h, ctypes.byref(code)); kernel32.CloseHandle(h)
    return code.value == 259


def kill_tree(pid):
    subprocess.run(["taskkill", "/F", "/T", "/PID", str(pid)], capture_output=True, creationflags=NOWIN)


def kill_edge_profile():
    ps = ("Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*alexandria_wp_profile*' } "
          "| ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }")
    subprocess.run(["powershell", "-NoProfile", "-WindowStyle", "Hidden", "-Command", ps], capture_output=True, creationflags=NOWIN)


def restore_desktop():
    user32.SystemParametersInfoW(0x0014, 0, None, 3)  # reload the current wallpaper


def stop():
    PAUSED_FLAG.write_text("1")
    h = user32.FindWindowW("AlexandriaWpTray", None)
    pid = read_pid()
    if pid and pid_alive(pid) and pid != os.getpid():
        kill_tree(pid); time.sleep(0.5)
    if h:
        try:
            tray_notify(False, h)  # remove the tray icon the killed process left behind
        except Exception:
            pass
    PIDFILE.unlink(missing_ok=True)
    kill_edge_profile(); restore_desktop()


def autostart(on):
    import winreg
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, RUNKEY, 0, winreg.KEY_SET_VALUE) as k:
        if on:
            exe = Path(sys.executable); pyw = exe.with_name("pythonw.exe")
            cmd = f'"{pyw if pyw.exists() else exe}" "{Path(__file__).resolve()}"'
            winreg.SetValueEx(k, RUNNAME, 0, winreg.REG_SZ, cmd)
            r = subprocess.run(["schtasks", "/Create", "/F", "/SC", "MINUTE", "/MO", "5", "/TN", TASK, "/TR", cmd + " --ensure"],
                               capture_output=True, text=True, creationflags=NOWIN)
            print("Autostart ON:", cmd, "| watchdog:", "ok" if r.returncode == 0 else r.stderr.strip())
        else:
            try:
                winreg.DeleteValue(k, RUNNAME)
            except FileNotFoundError:
                pass
            subprocess.run(["schtasks", "/Delete", "/F", "/TN", TASK], capture_output=True, creationflags=NOWIN)
            print("Autostart OFF")


def autostart_status():
    import winreg
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, RUNKEY) as k:
            return winreg.QueryValueEx(k, RUNNAME)[0]
    except FileNotFoundError:
        return None


def run(ensure=False):
    old = read_pid()
    if ensure and (PAUSED_FLAG.exists() or (old and pid_alive(old))):
        return 0
    PAUSED_FLAG.unlink(missing_ok=True)
    if old and pid_alive(old) and old != os.getpid():
        kill_tree(old); time.sleep(0.5)
    kill_edge_profile()
    exe = find_browser()
    if not exe or not PAGE.exists():
        log("missing browser or page", exe, PAGE); return 1
    PIDFILE.write_text(str(os.getpid()))
    load_cfg(); start_server()
    for s in (signal.SIGINT, signal.SIGTERM):
        try:
            signal.signal(s, lambda *_: quit_now())
        except Exception:
            pass
    threading.Thread(target=supervisor, args=(exe,), daemon=True).start()
    tray_loop()  # blocks on the tray message pump
    while not state["quit"]:  # tray unavailable: keep running headless
        time.sleep(5)
    return 0


if __name__ == "__main__":
    a = sys.argv[1] if len(sys.argv) > 1 else ""
    if a == "--stop":
        stop(); print("Stopped; desktop restored.")
    elif a == "--install":
        autostart(True)
    elif a == "--uninstall":
        autostart(False)
    elif a == "--status":
        pid = read_pid(); print("running:", bool(pid and pid_alive(pid)), "| autostart:", autostart_status())
    elif a == "--ensure":
        sys.exit(run(ensure=True))
    else:
        sys.exit(run())
