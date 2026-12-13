"""menu_ui.py - the buddy's modern right-click menu (replaces the stock tkinter menu).

A borderless rounded dark panel with hover highlights, emoji icons, section headers, toggle pills,
2-column action chips, outfit thumbnails, drill-in sub pages with a back row, and a soft fade in/out.

Shared palette (same as the Alexandria wallpaper tray):
    charcoal #1e1f24, sea-blue accent #2f80ed, tram-yellow highlight #f2c14e.

Entries (lists of tuples) a page is built from:
    ("title", text, subtitle)                      big heading row (main page)
    ("header", text)                               small grey section label
    ("sep",)                                       thin divider
    ("item", icon, label, callback)                plain action; closes the menu, then runs callback
    ("item", icon, label, callback, {"half": True})   action chip, two per row
    ("sub", icon, label, page_factory)             opens a sub page (page_factory() -> (title, entries))
    ("toggle", icon, label, getter, callback)      switch pill, menu stays open
    ("radio", label, selected_bool, callback)      marker dot, closes the menu
    ("grid", [(name, photo, selected, callback), ...])   outfit cards, 3 per row
    ("quit", icon, label, callback)                red danger action
"""
import time
import tkinter as tk
import tkinter.font as tkfont

BG = "#1e1f24"
BORDER = "#34363f"
ROW_HOVER = "#f2c14e"          # tram yellow
ROW_HOVER_TEXT = "#1e1f24"
ACCENT = "#2f80ed"             # sea blue
TEXT = "#e8e9ee"
MUTED = "#8a8f9c"
DANGER = "#ff6b6b"
PILL_OFF = "#4a4d57"
CARD = "#292b32"
KEY = "#ff00ff"


def _round_pts(x0, y0, x1, y1, r):
    return [x0 + r, y0, x1 - r, y0, x1, y0, x1, y0 + r, x1, y1 - r, x1, y1, x1 - r, y1, x0 + r, y1,
            x0, y1, x0, y1 - r, x0, y0 + r, x0, y0]


class PopupMenu:
    W = 318
    PAD = 10

    def __init__(self, root, scale=1.0, work_area=None):
        self.root = root
        self.s = max(1.0, scale)
        self.wa = work_area or (0, 0, root.winfo_screenwidth(), root.winfo_screenheight())
        self.win = None
        self.canvas = None
        self.stack = []                 # [(title, entries_or_factory)]
        self.regions = []
        self.hover = None
        self.scroll = 0
        self.pos = (0, 0)
        self.fonts = {}
        self.fade_job = None
        self.open_flag = False

    # ------------------------------------------------------------- fonts
    def font(self, kind):
        f = self.fonts.get(kind)
        if f is None:
            fam = "Segoe UI"
            spec = {"text": (fam, 10), "bold": (fam, 10, "bold"), "title": (fam, 13, "bold"),
                    "small": (fam, 8), "tiny": (fam, 8), "icon": ("Segoe UI Emoji", 11),
                    "hdr": (fam, 8, "bold")}[kind]
            f = tkfont.Font(family=spec[0], size=spec[1], weight="bold" if len(spec) > 2 else "normal")
            self.fonts[kind] = f
        return f

    # ------------------------------------------------------------- public
    def is_open(self):
        return self.open_flag

    def show(self, x, y, title, entries):
        """x, y = where the user right-clicked. `entries` is a list (or a factory returning one)."""
        self.close(animate=False)
        self.stack = [(title, entries)]
        self.pos = (x, y)
        self.scroll = 0
        self.win = tk.Toplevel(self.root)
        self.win.overrideredirect(True)
        self.win.configure(bg=KEY)
        try:
            self.win.attributes("-topmost", True)
            self.win.attributes("-transparentcolor", KEY)
            self.win.attributes("-alpha", 0.0)
        except tk.TclError:
            pass
        self.canvas = tk.Canvas(self.win, bg=KEY, highlightthickness=0, bd=0)
        self.canvas.pack()
        self.canvas.bind("<Motion>", self.on_motion)
        self.canvas.bind("<Leave>", lambda e: self.set_hover(None))
        self.canvas.bind("<Button-1>", self.on_click)
        self.canvas.bind("<MouseWheel>", self.on_wheel)
        self.canvas.bind("<Button-4>", lambda e: self.on_wheel(e, 1))
        self.canvas.bind("<Button-5>", lambda e: self.on_wheel(e, -1))
        self.win.bind("<Escape>", lambda e: self.close())
        self.open_flag = True
        self.prev_down = self.buttons_down()
        self.root.after(80, self.poll)
        self.render()
        self.win.update_idletasks()
        try:
            self.win.focus_force()
            self.win.grab_set()
        except tk.TclError:
            pass
        self.fade(0.0, 0.97, 7)

    def close(self, animate=True):
        if not self.open_flag:
            return
        self.open_flag = False
        win = self.win
        self.win = None
        if win is None:
            return
        try:
            win.grab_release()
        except tk.TclError:
            pass
        if animate:
            def step(a):
                try:
                    if a <= 0.05:
                        win.destroy()
                        return
                    win.attributes("-alpha", a)
                    self.root.after(12, lambda: step(a - 0.33))
                except tk.TclError:
                    pass
            step(0.6)
        else:
            try:
                win.destroy()
            except tk.TclError:
                pass

    # ------------------------------------------------------------- events
    def fade(self, a, to, steps):
        if self.fade_job:
            try:
                self.root.after_cancel(self.fade_job)
            except tk.TclError:
                pass
        step = (to - a) / steps

        def go(v, n):
            if not self.open_flag or self.win is None:
                return
            try:
                self.win.attributes("-alpha", min(1.0, v))
            except tk.TclError:
                return
            if n > 0:
                self.fade_job = self.root.after(14, lambda: go(v + step, n - 1))
        go(a + step, steps - 1)

    def buttons_down(self):
        """Left or right mouse button currently held (any app). Windows only; elsewhere False."""
        try:
            import ctypes
            u = ctypes.windll.user32
            return bool((u.GetAsyncKeyState(1) | u.GetAsyncKeyState(2)) & 0x8000)
        except Exception:
            return False

    def poll(self):
        """Close on a click anywhere outside the panel (also in other apps); never on mere focus changes."""
        if not self.open_flag or self.win is None:
            return
        try:
            down = self.buttons_down()
            if time.time() < getattr(self, "grace_until", 0):
                self.prev_down = down
                self.win.lift()
                self.root.after(80, self.poll)
                return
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

    def on_focus_out(self, e):
        if self.win is not None and e.widget is self.win:
            self.root.after(60, self.check_focus)

    def check_focus(self):
        if not self.open_flag or self.win is None:
            return
        try:
            f = self.win.focus_get()
        except (tk.TclError, KeyError):
            f = None
        if f is None:
            self.close()

    def on_wheel(self, e, direction=None):
        d = direction if direction is not None else (1 if e.delta > 0 else -1)
        self.scroll = max(self.scroll_min, min(0, self.scroll + d * 40))
        self.render()

    def region_at(self, x, y):
        for r in self.regions:
            if r["x0"] <= x <= r["x1"] and r["y0"] <= y <= r["y1"] and r["kind"] != "static":
                return r
        return None

    def on_motion(self, e):
        self.set_hover(self.region_at(e.x, e.y))

    def set_hover(self, r):
        if r is self.hover:
            return
        old = self.hover
        self.hover = r
        if old is not None:
            self.paint(old, False)
        if r is not None:
            self.paint(r, True)
        try:
            self.canvas.config(cursor="hand2" if r is not None else "")
        except tk.TclError:
            pass

    def paint(self, r, on):
        c = self.canvas
        if r.get("bg") is None:
            return
        base = r.get("bg_color", BG)
        c.itemconfig(r["bg"], fill=ROW_HOVER if on else base)
        for t, col in r["texts"]:
            c.itemconfig(t, fill=ROW_HOVER_TEXT if on else col)

    def on_click(self, e):
        # A click inside the panel must never be mistaken by poll() for a click outside: the panel can shrink or
        # move when a page changes, leaving the (still held) mouse button "outside" the new, smaller window.
        self.prev_down = True
        self.grace_until = time.time() + 0.35
        W, H = self.size
        if e.x < 0 or e.y < 0 or e.x > W or e.y > H:
            self.close()
            return
        r = self.region_at(e.x, e.y)
        if r is None:
            return
        k = r["kind"]
        if k == "back":
            self.stack.pop()
            self.scroll = 0
            self.render()
        elif k == "sub":
            title, entries = r["factory"]()
            self.stack.append((title, entries))
            self.scroll = 0
            self.hover = None
            self.render()
        elif k == "toggle":
            try:
                r["cb"]()
            except Exception:
                pass
            self.render()
        else:                                           # item / radio / grid / quit
            cb = r["cb"]
            self.close()
            if cb:
                self.root.after(40, cb)

    # ------------------------------------------------------------- drawing
    def entries_of(self):
        title, ent = self.stack[-1]
        return title, (ent() if callable(ent) else ent)

    def render(self):
        s, c = self.s, self.canvas
        c.delete("all")
        self.regions = []
        self.hover = None
        title, entries = self.entries_of()
        W = int(self.W * s)
        pad = int(self.PAD * s)
        inner = W - 2 * pad
        y = pad + 4
        items = []                                       # (draw_fn, height)
        row_h, hdr_h, sep_h = int(34 * s), int(26 * s), int(11 * s)

        # layout pass -> list of placed things
        placed = []
        if len(self.stack) > 1:
            placed.append(("back", y, int(36 * s), title))
            y += int(36 * s) + 4
        i = 0
        while i < len(entries):
            e = entries[i]
            k = e[0]
            if k == "title":
                placed.append(("title", y, int(52 * s), e))
                y += int(52 * s)
            elif k == "header":
                placed.append(("header", y, hdr_h, e))
                y += hdr_h
            elif k == "sep":
                placed.append(("sep", y, sep_h, e))
                y += sep_h
            elif k == "item" and len(e) > 4 and e[4].get("half"):
                pair = [e]
                if i + 1 < len(entries) and entries[i + 1][0] == "item" and len(entries[i + 1]) > 4 \
                        and entries[i + 1][4].get("half"):
                    pair.append(entries[i + 1])
                    i += 1
                placed.append(("chips", y, row_h, pair))
                y += row_h
            elif k == "grid":
                cells = e[1]
                rows = (len(cells) + 2) // 3
                ch = int(126 * s)
                placed.append(("grid", y, rows * (ch + 6), (cells, ch)))
                y += rows * (ch + 6)
            else:
                placed.append((k, y, row_h, e))
                y += row_h
            i += 1
        total = y + pad
        maxh = int((self.wa[3] - self.wa[1]) * 0.92)
        H = min(total, maxh)
        self.size = (W, H)
        self.scroll_min = min(0, H - total)
        c.config(width=W, height=H)

        # panel (shadow + body)
        c.create_polygon(_round_pts(3, 5, W - 1, H - 1, 18), fill="#0c0c0f", smooth=True)
        c.create_polygon(_round_pts(1, 1, W - 4, H - 6, 16), fill=BORDER, smooth=True)
        c.create_polygon(_round_pts(2, 2, W - 5, H - 7, 15), fill=BG, smooth=True)
        W -= 4
        H -= 6

        off = self.scroll
        for kind, py, ph, data in placed:
            py += off
            if py + ph < 6 or py > H - 6:
                continue
            x0, x1 = pad, W - pad
            if kind == "title":
                c.create_oval(x0 + 2, py + 8, x0 + 14, py + 20, fill=ACCENT, outline="")
                c.create_text(x0 + 24, py + 14, text=data[1], anchor="w", fill=TEXT, font=self.font("title"))
                c.create_text(x0 + 24, py + 36, text=data[2], anchor="w", fill=ACCENT, font=self.font("small"))
            elif kind == "header":
                c.create_text(x0 + 6, py + ph - 8, text=data[1].upper(), anchor="w", fill=MUTED, font=self.font("hdr"))
            elif kind == "sep":
                c.create_line(x0 + 4, py + ph // 2, x1 - 4, py + ph // 2, fill=BORDER)
            elif kind == "back":
                reg = self.add_row(x0, py, x1, py + ph, "back", None, "‹", data, ACCENT, bold=True)
            elif kind == "chips":
                half = (x1 - x0 - 4) // 2
                for n, ent in enumerate(data):
                    cx0 = x0 + n * (half + 4)
                    self.add_row(cx0, py, cx0 + half, py + ph - 2, "item", ent[3], ent[1], ent[2], TEXT)
            elif kind == "grid":
                cells, ch = data
                cw = (x1 - x0) // 3
                for n, (name, photo, sel, cb) in enumerate(cells):
                    cx = x0 + (n % 3) * cw
                    cy = py + (n // 3) * (ch + 6)
                    reg = self.add_card(cx + 2, cy, cx + cw - 2, cy + ch, name, photo, sel, cb)
            elif kind == "item":
                self.add_row(x0, py, x1, py + ph, "item", data[3], data[1], data[2], TEXT)
            elif kind == "sub":
                self.add_row(x0, py, x1, py + ph, "sub", None, data[1], data[2], TEXT, arrow=True, factory=data[3])
            elif kind == "toggle":
                self.add_row(x0, py, x1, py + ph, "toggle", data[4], data[1], data[2], TEXT, pill=bool(data[3]()))
            elif kind == "radio":
                self.add_row(x0, py, x1, py + ph, "item", data[3], "●" if data[2] else "○", data[1],
                             TEXT, icon_color=ACCENT if data[2] else MUTED)
            elif kind == "quit":
                self.add_row(x0, py, x1, py + ph, "item", data[3], data[1], data[2], DANGER)

        # place the window next to the click, kept fully on screen
        x, y = self.pos
        l, t, r, b = self.wa
        wx = x if x + W + 8 <= r else max(l, x - W - 4)
        wy = y if y + H + 8 <= b else max(t, b - H - 8)
        try:
            self.win.geometry("%dx%d%+d%+d" % (W + 4, H + 6, wx, wy))
            self.win.update_idletasks()
            self.win.lift()
        except tk.TclError:
            pass

    @staticmethod
    def fit(text, fnt, room):
        """Cut a label with an ellipsis so it never runs past the edge of its row."""
        try:
            if fnt.measure(text) <= room:
                return text
            while len(text) > 1 and fnt.measure(text + "\u2026") > room:
                text = text[:-1]
            return text.rstrip() + "\u2026"
        except tk.TclError:
            return text

    def add_row(self, x0, y0, x1, y1, kind, cb, icon, label, color, arrow=False, pill=None, factory=None,
                bold=False, icon_color=None):
        c, s = self.canvas, self.s
        bg = c.create_polygon(_round_pts(x0, y0 + 1, x1, y1 - 1, int(9 * s)), fill=BG, smooth=True)
        texts = []
        ic = c.create_text(x0 + int(18 * s), (y0 + y1) // 2, text=icon, fill=icon_color or color,
                           font=self.font("icon") if icon not in ("‹", "●", "○") else self.font("title"))
        texts.append((ic, icon_color or color))
        fnt = self.font("bold" if bold else "text")
        room = (x1 - x0) - int(38 * s) - int(48 * s if (pill is not None or arrow) else 8 * s)
        label = self.fit(label, fnt, room)
        lb = c.create_text(x0 + int(38 * s), (y0 + y1) // 2, text=label, anchor="w", fill=color, font=fnt)
        texts.append((lb, color))
        if arrow:
            ar = c.create_text(x1 - int(14 * s), (y0 + y1) // 2, text="›", fill=MUTED, font=self.font("title"))
            texts.append((ar, MUTED))
        if pill is not None:
            pw, ph = int(34 * s), int(18 * s)
            px1 = x1 - int(10 * s)
            px0 = px1 - pw
            py0 = (y0 + y1) // 2 - ph // 2
            self.pill_items = c.create_polygon(_round_pts(px0, py0, px1, py0 + ph, ph // 2), fill=ACCENT if pill else PILL_OFF,
                                               smooth=True)
            kx = px1 - ph // 2 - 1 if pill else px0 + ph // 2 + 1
            c.create_oval(kx - ph // 2 + 3, py0 + 3, kx + ph // 2 - 3, py0 + ph - 3, fill="#ffffff", outline="")
        reg = {"kind": kind, "x0": x0, "y0": y0, "x1": x1, "y1": y1, "cb": cb, "bg": bg, "texts": texts,
               "factory": factory, "bg_color": BG}
        self.regions.append(reg)
        return reg

    def add_card(self, x0, y0, x1, y1, name, photo, selected, cb):
        c, s = self.canvas, self.s
        base = ACCENT if selected else CARD
        bg = c.create_polygon(_round_pts(x0, y0, x1, y1, int(10 * s)), fill=base, smooth=True)
        texts = []
        cx = (x0 + x1) // 2
        if photo is not None:
            c.create_image(cx, y0 + int(6 * s) + photo.height() // 2, image=photo)
        lines = name.replace(" + ", "\n+ ")
        t = c.create_text(cx, y1 - int(17 * s), text=lines, fill="#ffffff" if selected else TEXT, font=self.font("tiny"),
                          justify="center", width=(x1 - x0) - 6)
        texts.append((t, "#ffffff" if selected else TEXT))
        reg = {"kind": "grid", "x0": x0, "y0": y0, "x1": x1, "y1": y1, "cb": cb, "bg": bg, "texts": texts,
               "factory": None, "bg_color": base}
        self.regions.append(reg)
        return reg
