"""Styled timer picker in the menu's look: quick chips, a minutes field with -/+ steppers, an optional label, Start."""
import tkinter as tk
import tkinter.font as tkfont

from menu_ui import (BG, BORDER, ROW_HOVER, ROW_HOVER_TEXT, ACCENT, TEXT, MUTED, DANGER, CARD, KEY, _round_pts)

CHIPS = [5, 10, 15, 25, 45, 60]
MAXMIN = 600


class TimerPicker:
    W = 292

    def __init__(self, root, scale=1.0, work_area=None):
        self.root = root
        self.s = max(1.0, scale)
        self.wa = work_area or (0, 0, root.winfo_screenwidth(), root.winfo_screenheight())
        self.win = None
        self.open_flag = False
        self.fonts = {}

    def is_open(self):
        return self.open_flag

    def f(self, kind):
        if kind not in self.fonts:
            spec = {"title": ("Segoe UI", 13, "bold"), "text": ("Segoe UI", 10), "bold": ("Segoe UI", 10, "bold"),
                    "big": ("Segoe UI", 15, "bold"), "small": ("Segoe UI", 8)}[kind]
            self.fonts[kind] = tkfont.Font(family=spec[0], size=spec[1], weight="bold" if len(spec) > 2 else "normal")
        return self.fonts[kind]

    def show(self, x, y, on_start, default=25):
        self.close(animate=False)
        self.on_start = on_start
        self.minutes = default
        self.win = tk.Toplevel(self.root)
        self.win.overrideredirect(True)
        self.win.configure(bg=KEY)
        try:
            self.win.attributes("-topmost", True)
            self.win.attributes("-transparentcolor", KEY)
        except tk.TclError:
            pass
        s = self.s
        W, H = int(self.W * s), int(246 * s)
        self.w, self.h = W, H
        wa = self.wa
        x = int(max(wa[0] + 6, min(wa[2] - W - 6, x)))
        y = int(max(wa[1] + 6, min(wa[3] - H - 6, y - H // 2)))
        self.win.geometry("%dx%d+%d+%d" % (W, H, x, y))
        c = self.canvas = tk.Canvas(self.win, width=W, height=H, bg=KEY, highlightthickness=0, bd=0)
        c.pack()
        c.create_polygon(_round_pts(1, 1, W - 2, H - 2, int(14 * s)), smooth=True, fill=BG, outline=BORDER, width=1)
        c.create_text(int(16 * s), int(20 * s), text="⏱  Timer", anchor="w", font=self.f("title"), fill=TEXT)
        c.create_text(W - int(14 * s), int(20 * s), text="esc to close", anchor="e", font=self.f("small"), fill=MUTED)
        self.regions = []
        # quick chips, 3 x 2
        cw, chh, gap = int(82 * s), int(32 * s), int(7 * s)
        x0, y0 = int(16 * s), int(44 * s)
        self.chip_ids = {}
        for i, m in enumerate(CHIPS):
            cx, cy = x0 + (i % 3) * (cw + gap), y0 + (i // 3) * (chh + gap)
            r = c.create_polygon(_round_pts(cx, cy, cx + cw, cy + chh, int(8 * s)), smooth=True, fill=CARD, outline="")
            t = c.create_text(cx + cw // 2, cy + chh // 2, text="%d min" % m, font=self.f("bold"), fill=TEXT)
            self.chip_ids[m] = (r, t)
            self.regions.append((cx, cy, cx + cw, cy + chh, "chip", m))
        # minutes row:  [-]  [ 25 ] min  [+]
        ry = int(126 * s)
        bs = int(34 * s)
        self.btn(int(16 * s), ry, bs, "−", "minus")
        self.btn(W - int(16 * s) - bs, ry, bs, "+", "plus")
        self.var = tk.StringVar(value=str(self.minutes))
        self.entry = tk.Entry(self.win, textvariable=self.var, justify="center", font=self.f("big"), bg=CARD, fg=TEXT,
                              insertbackground=TEXT, relief="flat", highlightthickness=1, highlightbackground=BORDER,
                              highlightcolor=ACCENT, width=5)
        c.create_window(W // 2 - int(14 * s), ry + bs // 2, window=self.entry, height=bs)
        c.create_text(W // 2 + int(44 * s), ry + bs // 2, text="min", font=self.f("text"), fill=MUTED, anchor="w")
        # label
        self.hint = "What is it for? (optional)"
        self.label = tk.Entry(self.win, font=self.f("text"), bg=CARD, fg=MUTED, insertbackground=TEXT, relief="flat",
                              highlightthickness=1, highlightbackground=BORDER, highlightcolor=ACCENT)
        self.label.insert(0, self.hint)
        self.label.bind("<FocusIn>", self.label_in)
        c.create_window(W // 2, int(184 * s), window=self.label, width=W - int(32 * s), height=int(30 * s))
        # start
        sx0, sy0, sx1, sy1 = int(16 * s), int(202 * s), W - int(16 * s), int(202 * s) + int(34 * s)
        self.start_r = c.create_polygon(_round_pts(sx0, sy0, sx1, sy1, int(10 * s)), smooth=True, fill=ACCENT, outline="")
        c.create_text((sx0 + sx1) // 2, (sy0 + sy1) // 2, text="Start", font=self.f("bold"), fill="#ffffff")
        self.regions.append((sx0, sy0, sx1, sy1, "start", None))
        c.bind("<Motion>", self.on_motion)
        c.bind("<Button-1>", self.on_click)
        self.var.trace_add("write", lambda *a: self.sync_chips())
        for w in (self.win, self.entry, self.label):
            w.bind("<Escape>", lambda e: self.close())
            w.bind("<Return>", lambda e: self.go())
        self.entry.bind("<Up>", lambda e: self.bump(1))
        self.entry.bind("<Down>", lambda e: self.bump(-1))
        self.open_flag = True
        self.hover = None
        self.sync_chips()
        self.prev_down = self.buttons_down()
        self.root.after(80, self.poll)
        self.win.update_idletasks()
        try:
            self.win.focus_force()
            self.entry.focus_set()
            self.entry.select_range(0, "end")
        except tk.TclError:
            pass

    def btn(self, x, y, size, glyph, name):
        c = self.canvas
        r = c.create_polygon(_round_pts(x, y, x + size, y + size, int(9 * self.s)), smooth=True, fill=CARD, outline="")
        t = c.create_text(x + size // 2, y + size // 2 - 1, text=glyph, font=self.f("title"), fill=TEXT)
        self.chip_ids[name] = (r, t)
        self.regions.append((x, y, x + size, y + size, name, None))

    def label_in(self, e):
        if self.label.get() == self.hint and str(self.label.cget("fg")) == MUTED:
            self.label.delete(0, "end")
            self.label.configure(fg=TEXT)

    # ------------------------------------------------------------ logic
    def current(self):
        try:
            v = int(float(self.var.get().strip()))
        except ValueError:
            return None
        return v if 1 <= v <= MAXMIN else None

    def bump(self, d):
        v = self.current() or self.minutes
        self.var.set(str(max(1, min(MAXMIN, v + d))))
        return "break"

    def sync_chips(self):
        v = self.current()
        for m, ids in self.chip_ids.items():
            if isinstance(m, int):
                on = (m == v)
                self.canvas.itemconfigure(ids[0], fill=ACCENT if on else CARD)
                self.canvas.itemconfigure(ids[1], fill="#ffffff" if on else TEXT)

    def go(self):
        v = self.current()
        if v is None:
            self.entry.configure(highlightbackground=DANGER, highlightcolor=DANGER)
            return
        lab = self.label.get().strip()
        if lab == self.hint and str(self.label.cget("fg")) == MUTED:
            lab = ""
        cb = self.on_start
        self.close()
        cb(v, lab[:40])

    # ------------------------------------------------------------ events
    def region_at(self, x, y):
        for r in self.regions:
            if r[0] <= x <= r[2] and r[1] <= y <= r[3]:
                return r
        return None

    def on_motion(self, e):
        r = self.region_at(e.x, e.y)
        key = r[4:] if r else None
        if key == self.hover:
            return
        if self.hover is not None:
            self.paint(self.hover, False)
        self.hover = key
        if key is not None:
            self.paint(key, True)

    def paint(self, key, on):
        kind, arg = key
        if kind == "start":
            self.canvas.itemconfigure(self.start_r, fill=ROW_HOVER if on else ACCENT)
            return
        ids = self.chip_ids.get(arg if kind == "chip" else kind)
        if not ids:
            return
        sel = kind == "chip" and arg == self.current()
        self.canvas.itemconfigure(ids[0], fill=ROW_HOVER if on else (ACCENT if sel else CARD))
        self.canvas.itemconfigure(ids[1], fill=ROW_HOVER_TEXT if on else ("#ffffff" if sel else TEXT))

    def on_click(self, e):
        r = self.region_at(e.x, e.y)
        if not r:
            return
        k = r[4]
        if k == "chip":
            self.var.set(str(r[5]))
            self.paint((k, r[5]), True)
        elif k == "minus":
            self.bump(-5 if (self.current() or 0) > 5 else -1)
        elif k == "plus":
            self.bump(5 if (self.current() or 0) >= 5 else 1)
        elif k == "start":
            self.go()

    def buttons_down(self):
        try:
            import ctypes
            u = ctypes.windll.user32
            return bool((u.GetAsyncKeyState(1) | u.GetAsyncKeyState(2)) & 0x8000)
        except Exception:
            return False

    def poll(self):
        if not self.open_flag or self.win is None:
            return
        try:
            down = self.buttons_down()
            if down and not self.prev_down:
                px, py = self.win.winfo_pointerxy()
                x0, y0 = self.win.winfo_rootx(), self.win.winfo_rooty()
                if not (x0 <= px <= x0 + self.win.winfo_width() and y0 <= py <= y0 + self.win.winfo_height()):
                    self.close()
                    return
            self.prev_down = down
            self.win.lift()
            self.root.after(80, self.poll)
        except tk.TclError:
            pass

    def close(self, animate=True):
        if not self.open_flag:
            return
        self.open_flag = False
        win, self.win = self.win, None
        try:
            if win is not None:
                win.destroy()
        except tk.TclError:
            pass
