"""Tray menu popup for the Alexandria live wallpaper (tkinter, standard library only).

Started by live_wallpaper.py when you click the tray icon:   pythonw menu_popup.py PORT
It reads the menu from http://127.0.0.1:PORT/menu, draws a rounded dark panel with hover
highlights, icons, toggles and flyout sub menus, sends the clicked item to /menu/act and exits.
Nothing else is touched. Esc, a click elsewhere or losing focus closes it.
"""
import json, sys, time, urllib.request, tkinter as tk
from tkinter import font as tkfont

BG, EDGE, CARD = "#1e1f24", "#32343d", "#262831"
HOVER, TEXT, DIM, FAINT = "#2e313b", "#eceef3", "#9aa0b0", "#6c7183"
BLUE, YELLOW, GREEN, RED = "#2f80ed", "#f2c14e", "#4cc38a", "#f06a6a"
KEY = "#010203"          # transparent colour key (gives the rounded corners)
W, PAD, ROW, HEAD, SEP, R = 312, 8, 34, 26, 11, 14


class Panel:
    """One window. Sub menus open as pages inside this same panel (with a Back row), so there is no
    second window that can lose the pointer."""
    def __init__(self, app, items, header=None, level=0):
        self.app, self.level = app, level
        self.stack = []                      # [(items, header, title)] of the pages we came from
        self.items, self.header, self.title = items, header, None
        self.w = int(W * app.S)
        self.hover = -1
        self.layout()
        self.top = tk.Toplevel(app.root)
        self.top.overrideredirect(True)
        self.top.configure(bg=KEY)
        try:
            self.top.attributes("-topmost", True)
            self.top.attributes("-transparentcolor", KEY)
        except tk.TclError:
            self.top.configure(bg=BG)
            app.keyed = False
        self.cv = tk.Canvas(self.top, width=self.w, height=self.h, bg=KEY if app.keyed else BG,
                            highlightthickness=0, bd=0)
        self.cv.pack()
        self.cv.bind("<Motion>", self.on_motion)
        self.cv.bind("<Leave>", lambda e: self.set_hover(-1))
        self.cv.bind("<ButtonRelease-1>", self.on_click)
        self.cv.bind("<ButtonRelease-3>", self.on_click)
        self.draw()

    def layout(self):
        s = self.app.S
        self.rows, y = [], int(PAD * s)
        self.hdr_box = None
        if self.header:
            self.hdr_box = (int(PAD * s), y, self.w - int(PAD * s), y + int(58 * s))
            y += int(58 * s) + int(6 * s)
        items = list(self.items)
        if self.title is not None:
            items = [{"t": "back", "label": "Back"}, {"t": "head", "label": self.title}] + items
        for it in items:
            t = it.get("t", "item")
            h = int({"head": HEAD, "sep": SEP}.get(t, ROW) * s)
            self.rows.append({"it": it, "y0": y, "y1": y + h})
            y += h
        self.h = y + int(PAD * s)

    def goto(self, items, title, push=True):
        if push:
            self.stack.append((self.items, self.header, self.title))
        self.items, self.header, self.title = items, None, title
        self.refresh()

    def back(self):
        if self.stack:
            self.items, self.header, self.title = self.stack.pop()
            self.refresh()

    def refresh(self):
        bottom = self.top.winfo_y() + self.h
        self.hover = -1
        self.layout()
        self.cv.config(height=self.h)
        sh = self.app.root.winfo_screenheight()
        y = max(4, min(bottom - self.h, sh - self.h - 8))
        self.top.geometry(f"{self.w}x{self.h}+{self.top.winfo_x()}+{y}")
        self.draw()

    # ------------------------------------------------------------------ drawing
    def rrect(self, x0, y0, x1, y1, r, **kw):
        p = [x0 + r, y0, x1 - r, y0, x1, y0, x1, y0 + r, x1, y1 - r, x1, y1, x1 - r, y1,
             x0 + r, y1, x0, y1, x0, y1 - r, x0, y0 + r, x0, y0]
        return self.cv.create_polygon(p, smooth=True, **kw)

    def draw(self):
        a, s, cv = self.app, self.app.S, self.cv
        cv.delete("all")
        self.rrect(1, 1, self.w - 1, self.h - 1, int(R * s), fill=BG, outline=EDGE, width=1)
        if self.header:
            x0, y0, x1, y1 = self.hdr_box
            self.rrect(x0, y0, x1, y1, int(10 * s), fill=CARD, outline="")
            cv.create_rectangle(x0 + int(3 * s), y0 + int(12 * s), x0 + int(6 * s), y1 - int(12 * s), fill=BLUE, outline="")
            cv.create_text(x0 + int(18 * s), y0 + int(19 * s), anchor="w", text=self.header.get("title", ""),
                           fill=TEXT, font=a.f_title)
            cv.create_text(x0 + int(18 * s), y0 + int(40 * s), anchor="w", text=self.header.get("status", ""),
                           fill=DIM, font=a.f_small)
            lab = self.header.get("state_label", "")
            if lab:
                col = {"live": GREEN, "paused": YELLOW, "auto": YELLOW}.get(self.header.get("state"), GREEN)
                tw = a.f_small.measure(lab) + int(22 * s)
                bx1 = x1 - int(10 * s)
                self.rrect(bx1 - tw, y0 + int(9 * s), bx1, y0 + int(29 * s), int(10 * s), fill=BG, outline=col)
                cv.create_oval(bx1 - tw + int(8 * s), y0 + int(16 * s), bx1 - tw + int(14 * s), y0 + int(22 * s), fill=col, outline="")
                cv.create_text(bx1 - tw + int(18 * s), y0 + int(19 * s), anchor="w", text=lab, fill=col, font=a.f_small)
        for i, r in enumerate(self.rows):
            self.draw_row(i, r)

    def draw_row(self, i, r):
        a, s, cv = self.app, self.app.S, self.cv
        it, t = r["it"], r["it"].get("t", "item")
        y0, y1 = r["y0"], r["y1"]
        x0, x1 = int(PAD * s), self.w - int(PAD * s)
        mid = (y0 + y1) // 2
        tag = f"row{i}"
        cv.delete(tag)
        if t == "sep":
            cv.create_line(x0 + int(8 * s), mid, x1 - int(8 * s), mid, fill=EDGE, tags=tag)
            return
        if t == "head":
            cv.create_text(x0 + int(12 * s), y1 - int(7 * s), anchor="sw", text=it["label"].upper(), fill=FAINT,
                           font=a.f_head, tags=tag)
            return
        dis = bool(it.get("disabled"))
        hot = (i == self.hover) and not dis
        if hot:
            self.rrect(x0, y0 + 1, x1, y1 - 1, int(8 * s), fill=HOVER, outline="", tags=tag)
            cv.create_rectangle(x0 + 1, y0 + int(9 * s), x0 + int(4 * s), y1 - int(9 * s), fill=YELLOW, outline="", tags=tag)
        if t == "back":
            cv.create_line(x0 + int(28 * s), mid - int(5 * s), x0 + int(22 * s), mid, x0 + int(28 * s), mid + int(5 * s),
                           fill=YELLOW if hot else BLUE, width=2, tags=tag)
            cv.create_text(x0 + int(46 * s), mid, anchor="w", text="Back", fill=TEXT, font=a.f_item, tags=tag)
            return
        col = FAINT if dis else (RED if t == "danger" else TEXT)
        icol = FAINT if dis else (RED if t == "danger" else (YELLOW if hot else BLUE))
        a.icon(cv, it.get("icon", "dot"), x0 + int(24 * s), mid, icol, tag)
        cv.create_text(x0 + int(46 * s), mid, anchor="w", text=it["label"], fill=col, font=a.f_item, tags=tag)
        rx = x1 - int(12 * s)
        if t == "toggle":
            on = bool(it.get("on"))
            tw, th = int(34 * s), int(18 * s)
            self.rrect(rx - tw, mid - th // 2, rx, mid + th // 2, th // 2, fill=BLUE if on else "#3a3d48", outline="", tags=tag)
            kx = rx - th // 2 - 2 if on else rx - tw + th // 2 + 2
            cv.create_oval(kx - int(6 * s), mid - int(6 * s), kx + int(6 * s), mid + int(6 * s), fill="#ffffff", outline="", tags=tag)
        elif t == "sub":
            cv.create_line(rx - int(6 * s), mid - int(5 * s), rx, mid, rx - int(6 * s), mid + int(5 * s),
                           fill=DIM if not hot else YELLOW, width=2, tags=tag)
        elif it.get("hint"):
            cv.create_text(rx, mid, anchor="e", text=it["hint"], fill=DIM, font=a.f_small, tags=tag)
        elif it.get("checked"):
            cv.create_line(rx - int(12 * s), mid, rx - int(7 * s), mid + int(5 * s), rx, mid - int(6 * s),
                           fill=BLUE, width=2, tags=tag)

    # ------------------------------------------------------------------ interaction
    def row_at(self, y):
        for i, r in enumerate(self.rows):
            if r["y0"] <= y < r["y1"] and r["it"].get("t", "item") not in ("sep", "head"):
                return i
        return -1

    def on_motion(self, e):
        self.set_hover(self.row_at(e.y))

    def set_hover(self, i):
        if i == self.hover:
            return
        old, self.hover = self.hover, i
        for k in (old, i):
            if 0 <= k < len(self.rows):
                self.draw_row(k, self.rows[k])

    def on_click(self, e):
        i = self.row_at(e.y)
        if i < 0:
            return
        it = self.rows[i]["it"]
        t = it.get("t", "item")
        if it.get("disabled"):
            return
        if t == "back":
            self.back()
        elif t == "sub":
            self.goto(it["items"], it["label"])
        elif t == "entry":
            self.open_entry(i, it)
        else:
            self.app.activate(it.get("id"))

    def open_entry(self, i, it):
        """Turns an entry row into a small text field; Enter sends the text to the runner."""
        if getattr(self, "entry", None) is not None:
            return
        r, s = self.rows[i], self.app.S
        var = tk.StringVar()
        e = tk.Entry(self.cv, textvariable=var, bg="#2a2c35", fg=TEXT, insertbackground=YELLOW, relief="flat",
                     font=self.app.f_item, highlightthickness=2, highlightbackground=EDGE, highlightcolor=BLUE)
        self.entry = e
        self.cv.delete(f"row{i}")
        self.app.icon(self.cv, it.get("icon", "dot"), int(24 * s), (r["y0"] + r["y1"]) // 2, BLUE, "entrywin")
        self.cv.create_window(int(46 * s), (r["y0"] + r["y1"]) // 2, anchor="w", window=e, width=self.w - int(46 * s) - int(54 * s),
                              height=int(26 * s), tags="entrywin")
        self.cv.create_text(self.w - int(PAD * s) - int(14 * s), (r["y0"] + r["y1"]) // 2, anchor="e", text="min", fill=DIM,
                            font=self.app.f_small, tags="entrywin")
        e.focus_force()
        e.bind("<Return>", lambda ev: self.app.activate(it.get("id"), var.get()))
        e.bind("<Escape>", lambda ev: self.app.quit())


class App:
    def __init__(self, port):
        self.port = port
        self.root = tk.Tk()
        self.root.withdraw()
        self.S = max(1.0, self.root.winfo_fpixels("1i") / 96.0)
        fams = set(tkfont.families())
        fam = next((f for f in ("Segoe UI Variable Text", "Segoe UI", "Helvetica", "DejaVu Sans") if f in fams), "TkDefaultFont")
        self.f_title = tkfont.Font(family=fam, size=12, weight="bold")
        self.f_item = tkfont.Font(family=fam, size=10)
        self.f_small = tkfont.Font(family=fam, size=9)
        self.f_head = tkfont.Font(family=fam, size=8, weight="bold")
        self.panels, self.after_open, self.keyed = [], None, True
        self.t0 = time.time()
        spec = self.get("/menu")
        px, py = self.root.winfo_pointerxy()
        p = Panel(self, spec["items"], spec.get("header"), 0)
        self.panels.append(p)
        sw, sh = self.root.winfo_screenwidth(), self.root.winfo_screenheight()
        x = max(4, min(px - p.w // 2, sw - p.w - 8))
        y = py - p.h - 12
        if y < 4:
            y = min(py + 12, sh - p.h - 8)
        p.top.geometry(f"{p.w}x{p.h}+{x}+{y}")
        p.top.deiconify(); p.top.lift()
        try:
            p.top.focus_force()
        except tk.TclError:
            pass
        self.root.bind_all("<Escape>", lambda e: self.quit())
        self.watch()

    def get(self, path):
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}{path}", timeout=3) as r:
            return json.loads(r.read().decode())

    def post(self, path, body):
        req = urllib.request.Request(f"http://127.0.0.1:{self.port}{path}", data=json.dumps(body).encode(),
                                     headers={"Content-Type": "application/json"})
        urllib.request.urlopen(req, timeout=3).read()

    def activate(self, mid, value=None):
        try:
            if mid is not None:
                self.post("/menu/act", {"id": mid} if value is None else {"id": mid, "value": value})
        except Exception:
            pass
        self.quit()

    def quit(self):
        try:
            self.root.destroy()
        except tk.TclError:
            pass
        sys.exit(0)

    def inside(self, x, y):
        for p in self.panels:
            try:
                if p.top.winfo_x() <= x < p.top.winfo_x() + p.w and p.top.winfo_y() <= y < p.top.winfo_y() + p.h:
                    return True
            except tk.TclError:
                pass
        return False

    def watch(self):
        """Close on a click outside every panel, or when the pointer has wandered away for a while."""
        try:
            import ctypes
            down = (ctypes.windll.user32.GetAsyncKeyState(0x01) & 0x8000) or (ctypes.windll.user32.GetAsyncKeyState(0x02) & 0x8000)
        except Exception:
            down = False
        x, y = self.root.winfo_pointerxy()
        if down and time.time() - self.t0 > 0.35 and not self.inside(x, y):
            self.quit()
        if time.time() - self.t0 > 90:
            self.quit()
        self.root.after(40, self.watch)

    # ------------------------------------------------------------------ icons (drawn, no icon font needed)
    def icon(self, cv, name, cx, cy, col, tag):
        s = self.S
        u = lambda v: int(v * s)
        kw = dict(fill=col, outline="", tags=tag)
        ln = dict(fill=col, width=max(2, u(1.6)), tags=tag, capstyle="round", joinstyle="round")
        if name == "pause":
            cv.create_rectangle(cx - u(5), cy - u(6), cx - u(2), cy + u(6), **kw)
            cv.create_rectangle(cx + u(2), cy - u(6), cx + u(5), cy + u(6), **kw)
        elif name == "play":
            cv.create_polygon(cx - u(4), cy - u(7), cx - u(4), cy + u(7), cx + u(7), cy, **kw)
        elif name == "window":
            cv.create_rectangle(cx - u(7), cy - u(6), cx + u(7), cy + u(6), outline=col, width=max(2, u(1.6)), tags=tag)
            cv.create_line(cx - u(7), cy - u(2), cx + u(7), cy - u(2), **ln)
        elif name == "text":
            cv.create_text(cx, cy, text="Aa", fill=col, font=self.f_head, tags=tag)
        elif name == "power":
            cv.create_arc(cx - u(6), cy - u(6), cx + u(6), cy + u(6), start=120, extent=300, style="arc", outline=col,
                          width=max(2, u(1.6)), tags=tag)
            cv.create_line(cx, cy - u(7), cx, cy - u(1), **ln)
        elif name == "paw":
            for dx, dy in ((-5, -3), (-1.7, -6), (1.7, -6), (5, -3)):
                cv.create_oval(cx + u(dx) - u(1.8), cy + u(dy) - u(1.8), cx + u(dx) + u(1.8), cy + u(dy) + u(1.8), **kw)
            cv.create_oval(cx - u(4), cy - u(1), cx + u(4), cy + u(6), **kw)
        elif name == "eye":
            cv.create_oval(cx - u(7), cy - u(4), cx + u(7), cy + u(4), outline=col, width=max(2, u(1.5)), tags=tag)
            cv.create_oval(cx - u(2), cy - u(2), cx + u(2), cy + u(2), **kw)
        elif name == "hanger":
            cv.create_line(cx, cy - u(6), cx, cy - u(2), cx - u(7), cy + u(5), cx + u(7), cy + u(5), cx, cy - u(2), **ln)
        elif name == "mute":
            cv.create_polygon(cx - u(7), cy - u(3), cx - u(3), cy - u(3), cx + u(1), cy - u(7), cx + u(1), cy + u(7),
                              cx - u(3), cy + u(3), cx - u(7), cy + u(3), **kw)
            cv.create_arc(cx - u(2), cy - u(5), cx + u(8), cy + u(5), start=-50, extent=100, style="arc", outline=col,
                          width=max(2, u(1.5)), tags=tag)
        elif name == "timer":
            cv.create_oval(cx - u(7), cy - u(6), cx + u(7), cy + u(8), outline=col, width=max(2, u(1.5)), tags=tag)
            cv.create_line(cx, cy + u(1), cx, cy - u(3), cx + u(3), cy + u(1), **ln)
            cv.create_line(cx - u(2), cy - u(8), cx + u(2), cy - u(8), **ln)
        elif name == "spark":
            cv.create_polygon(cx, cy - u(8), cx + u(2), cy - u(2), cx + u(8), cy, cx + u(2), cy + u(2), cx, cy + u(8),
                              cx - u(2), cy + u(2), cx - u(8), cy, cx - u(2), cy - u(2), **kw)
        elif name == "chat":
            self.rrect_icon(cv, cx - u(7), cy - u(6), cx + u(7), cy + u(4), u(3), col, tag)
            cv.create_polygon(cx - u(3), cy + u(3), cx - u(5), cy + u(8), cx + u(1), cy + u(3), **kw)
        elif name == "gear":
            cv.create_oval(cx - u(6), cy - u(6), cx + u(6), cy + u(6), outline=col, width=max(2, u(2.2)), tags=tag)
            cv.create_oval(cx - u(2), cy - u(2), cx + u(2), cy + u(2), **kw)
        elif name == "sun":
            cv.create_oval(cx - u(4), cy - u(4), cx + u(4), cy + u(4), **kw)
            for k in range(8):
                import math
                ang = k * math.pi / 4
                cv.create_line(cx + math.cos(ang) * u(6), cy + math.sin(ang) * u(6), cx + math.cos(ang) * u(8.5),
                               cy + math.sin(ang) * u(8.5), **ln)
        elif name == "boot":
            cv.create_polygon(cx - u(5), cy - u(7), cx + u(1), cy - u(7), cx + u(1), cy + u(1), cx + u(7), cy + u(4),
                              cx + u(7), cy + u(7), cx - u(5), cy + u(7), **kw)
        else:
            cv.create_oval(cx - u(3), cy - u(3), cx + u(3), cy + u(3), **kw)

    def rrect_icon(self, cv, x0, y0, x1, y1, r, col, tag):
        p = [x0 + r, y0, x1 - r, y0, x1, y0, x1, y0 + r, x1, y1 - r, x1, y1, x1 - r, y1, x0 + r, y1, x0, y1,
             x0, y1 - r, x0, y0 + r, x0, y0]
        cv.create_polygon(p, smooth=True, fill=col, outline="", tags=tag)


def main():
    try:
        import ctypes
        try:
            ctypes.windll.shcore.SetProcessDpiAwareness(2)
        except Exception:
            ctypes.windll.user32.SetProcessDPIAware()
    except Exception:
        pass
    port = int(sys.argv[1])
    app = App(port)
    app.root.mainloop()


if __name__ == "__main__":
    main()
