#!/usr/bin/env python3
"""
Omar Buddy - a retro-cartoon desktop pet that looks like you.

Run:  run_buddy.bat   (supervisor.py keeps him alive; pythonw supervisor.py also works)
Right-click the buddy for the menu. Drag him around. Click him for surprises.
"""
import time as _time
_T0 = _time.time()
import base64
import datetime
import glob
import json
import math
import os
import queue
import random
import socket
import http.server
import sys
import threading
import time
import traceback
import urllib.request
import tkinter as tk
import tkinter.font as tkfont
from tkinter import messagebox, simpledialog

import winutil
import app_react
import tram
import music
import phrases
import nokat
import timer_ui

winutil.set_dpi_aware()          # must happen before Tk starts

import sounds                    # noqa: E402
import sprites                   # noqa: E402
import menu_ui                   # noqa: E402


HERE = os.path.dirname(os.path.abspath(__file__))
KEY = "#ff00ff"                  # colour made see-through (Windows)
TICK_MS = 33
INK = "#1b1220"
PAPER = "#fffbe8"


# --------------------------------------------------------------------------
# files and settings
# --------------------------------------------------------------------------
def res_path(name):
    base = getattr(sys, "_MEIPASS", os.path.dirname(os.path.abspath(__file__)))
    return os.path.join(base, name)


USER_DIR = os.path.join(os.environ.get("APPDATA") or os.path.expanduser("~/.config"), "OmarBuddy")
os.makedirs(USER_DIR, exist_ok=True)
SETTINGS_FILE = os.path.join(USER_DIR, "settings.json")
PHRASES_FILE = os.path.join(USER_DIR, "my_phrases.txt")
LOG_FILE = os.path.join(USER_DIR, "buddy.log")
CHAR_FILE = os.path.join(USER_DIR, "character.json")
if not os.path.exists(CHAR_FILE):
    CHAR_FILE = res_path("character.json")

ART_ROOT = res_path("art")

DEFAULTS = {
    "outfit": None,
    "size": "small",
    "follow": False,
    "windows": True,
    "sound": True,
    "talk": True,
    "reminders": True,
    "app_react": True,
    "tram_ride": True,
    "music": True,                  # react to music playing on the PC (reads the speaker loudness meter only)
    "water_min": 45,
    "break_min": 60,
    "ground": "taskbar",            # taskbar | wallpaper
    "wallpaper_auto": False,
    "wallpaper_dir": os.path.join(os.path.expanduser("~"), "Pictures", "RetroWallpapers"),
    "wp_last": 0,
    "wp_original": "",
    "last_coffee": "",
    "autostart_init": False,
    "city": "", "lat": None, "lon": None, "rain_auto": True,
}


def phase(name):
    """Startup profiling: time since the process imported app.py, written to buddy.log."""
    log("startup +%.2fs  %s" % (_time.time() - _T0, name))


def log(msg):
    try:
        line = "%s %s\n" % (datetime.datetime.now().isoformat(timespec="seconds"), msg)
        with open(LOG_FILE, "a", encoding="utf-8") as f:
            f.write(line)
        with open(os.path.join(HERE, "buddy.log"), "a", encoding="utf-8") as f:     # readable next to the code
            f.write(line)
    except OSError:
        pass


tram.LOG = log


def load_settings():
    s = dict(DEFAULTS)
    try:
        with open(SETTINGS_FILE, "r", encoding="utf-8") as f:
            s.update(json.load(f))
    except (OSError, ValueError):
        pass
    s["size"] = "small"                     # one size only
    s["rain_auto"] = True                   # weather is always the live weather of your city
    s["lat"], s["lon"], s["city"] = HOME[0], HOME[1], CITY_NAME
    return s


def save_settings(s):
    try:
        with open(SETTINGS_FILE, "w", encoding="utf-8") as f:
            json.dump(s, f, indent=2)
    except OSError:
        pass


SAMPLE_PHRASES = """# One phrase per line. Lines starting with # are ignored.
# The buddy mixes these into his random speech bubbles (he speaks Franco-Arabic: Arabic in Latin letters).
Ezzayak ya basha?
Yalla bina neshtaghal!
Shaghal gamed!
"""

JOKES = [
    "Fe 10 anwa3 nas: elli fahem el binary w elli la2!",
    "3andi beyeshtaghal!",
    "gareb te2fel w tefta7 tany?",
    "El mobarmegeen el 7a2i2eyeen beye3ddo men 0 ya basha.",
    "Ctrl+S dala2ty. thaqa feya.",
    "Loading... 99%... 99%... 99%... el net 3amel keda tany?",
    "Da5al 3omla 3ashan nekammel!",
    "Ana 32 pixel bas 3andi thiqa feek!",
    "Eshrab maya, matefdalsh 3atshan!",
    "E2ead sa7 zay el abtal ya basha!",
    "Ezzayak ya basha?",
    "Yalla bina neshtaghal!",
    "Shaghal gamed!",
    "Mashi ya 3am, kamel kamel!",
    "Allah yenawar!",
    "Ma3lesh, hanel7a2 :)",
    "Kol 7aga hatkoon tamam!",
    "Eh el akhbar ya 3am?",
    "Ana hena dayman, matwala2sh!",
    "Yalla ya basha, kammel el shoghl!",
]
CLICK_LINES = [
    "Ahlan ya basha!", "Eyh ya 3am!", "Ezzayak?", "3ayez 7aga?", "Haha, bet2aroso!",
    "Gahez ya basha!", "Wala 7elw!", "Hanebny eh enharda?",
]
ANNOYED = ["Ya basha khalas bet2ar!", "Ana mesh zorar!", "Tamam tamam, ana sa7y!", "Khalas! ...wala la2 kamel :)"]
CHEERS = ["Bravo 3alek!", "Ya wa7sh!", "Ostoora!", "Boom! Wa7da tanya khelset!",
          "Ana fakhor beek!", "Shaghal gamed!", "Alf mabrouk!"]
WATER = ["Eshrab maya ya basha!", "Ma tensash el maya, shorb shewaya!",
         "Gesmak 75% maya, kammel el nass!", "Yalla kobbaya maya delwa2ty!"]
BREAKS = ["2oom emsek web2a 3ala el ard dee2a!", "Shoof ba3eed 20 sanya 3ashan 3enek.",
          "7arrak katafak w ere7 sanak :)", "Emshy shewaya, ana mestany."]
MOOD_LINES = {
    "happy": ["Ana mabsoot awy enharda!", "El denya 7elwa!", "Ya salam, el yom gamed!", "Ana sa3eed ya basha!"],
    "excited": ["YAAAY!", "Mesh mostaddeg!", "Eh el 7elawa di!", "Wallahy 7elw!!"],
    "sad": ["Ana za3lan shewaya...", "7ad yeslem 3alaya?", "Ana mekta2eb shewaya...", "Wala 7ad bey2ool 7aga leya..."],
    "cry": ["Hhhhuuu... ana za3lan awy...", "Ma3lesh... ma3lesh...", "7ad yeshaddeny..."],
    "angry": ["Ya3ni eh keda?!", "Ana ze3lan!", "Kefaya ba2a!", "Tamam... mesh hakalemak!"],
    "bored": ["Ana zah2an...", "Mafeesh 7aga na3melha?", "Aaaah... mal 3ala 7aga!", "7ad yetsala ma3aya?"],
    "laugh": ["Hahaha!", "Ha ha ha, ya salam!", "Mesh 2aderr... hahaha!", "Dahe2t! Hahaha!"],
    "sleepy": ["Na3asan awy...", "3ayez anam...", "Aaah... ro7 nam ya basha...", "3eneya betekhbat..."],
}
DANCES = ["dance", "dance_disco", "dance_bounce", "dance_sway", "dance_kick"]
MUSIC_LINES = ["Allah! el mazika di 7elwa", "Dayyen el sound shwaya!", "Eh el 7elawa de!", "Yalla ne2ls 3ala el rhythm!",
               "Ana ba7eb el aghnia di", "Mazika! Hayegeni rakse"]
MOOD_ANIMS = ["happy", "excited", "sad", "cry", "angry", "bored", "laugh", "sleepy"]
WMO = {0: "Sama saafya", 1: "Sama tamam", 2: "Shewaya sa7ab", 3: "Sama ghayma", 45: "Shabora", 48: "Shabora",
       51: "Raza2 5afif", 53: "Raza2", 55: "Raza2 2awy", 56: "Raza2 talg", 57: "Raza2 talg",
       61: "Matar 5afif", 63: "Matar", 65: "Matar 2awy", 66: "Matar talg", 67: "Matar talg",
       71: "Talg 5afif", 73: "Talg", 75: "Talg 2awy", 77: "Talg",
       80: "Matar", 81: "Matar", 82: "Matar 2awy gedan", 85: "Talg", 86: "Talg",
       95: "3asfa ra3deya", 96: "3asfa ra3deya", 99: "3asfa ra3deya"}

# which retro wallpaper for which hour (see wallpapers in Pictures\RetroWallpapers)
WALLPAPER_BY_HOUR = {h: 7 for h in range(24)}
for _h in range(5, 8):
    WALLPAPER_BY_HOUR[_h] = 1
for _h in range(8, 16):
    WALLPAPER_BY_HOUR[_h] = 2
for _h in (16, 17):
    WALLPAPER_BY_HOUR[_h] = 3
WALLPAPER_BY_HOUR[18] = 4
for _h in (19, 20):
    WALLPAPER_BY_HOUR[_h] = 6
for _h in (21, 22):
    WALLPAPER_BY_HOUR[_h] = 5

RAIN_CODES = set(range(51, 58)) | set(range(61, 68)) | set(range(80, 83)) | set(range(95, 100))
UMB_MAP = {"idle": "umb_idle", "look": "umb_idle", "talk": "umb_idle", "walk": "umb_walk",
           "sit": "umb_sit", "sit_down": "umb_sit_down", "sit_up": "umb_sit_up", "sit_tea": "umb_sit_tea",
           "love": "umb_idle", "yawn": "umb_idle"}
_CHARACTER = sprites._read(CHAR_FILE)          # your buddy: name, look, home city (character.json)
RAIN_OUTFIT = _CHARACTER.get("rain_outfit", "Ferrari Jacket")
_CITY = _CHARACTER.get("city") or {}
CITY_NAME = _CITY.get("name", "Alexandria")
HOME = (float(_CITY.get("lat", 31.2001)), float(_CITY.get("lon", 29.9187)))
CONTROL_PORT = 47832                # local control API (127.0.0.1 only), see README
GUST_KMH = 32                       # below this the umbrella is safe


def load_phrases():
    lines = list(JOKES)
    if not os.path.exists(PHRASES_FILE):
        try:
            with open(PHRASES_FILE, "w", encoding="utf-8") as f:
                f.write(SAMPLE_PHRASES)
        except OSError:
            pass
    try:
        with open(PHRASES_FILE, "r", encoding="utf-8") as f:
            for ln in f:
                ln = ln.strip()
                if ln and not ln.startswith("#"):
                    lines.append(ln)
    except OSError:
        pass
    return lines


# --------------------------------------------------------------------------
# the buddy
# --------------------------------------------------------------------------
class Buddy:
    def __init__(self):
        self.cfg = load_settings()
        phase("imports done, creating window")
        self.root = tk.Tk()
        phase("Tk root created")
        self.root.title("OmarBuddy")
        self.root.overrideredirect(True)
        self.root.configure(bg=KEY)
        self.root.attributes("-topmost", True)
        try:
            self.root.attributes("-transparentcolor", KEY)
        except tk.TclError:
            pass                                    # not Windows
        self.dpi = max(1.0, self.root.winfo_fpixels("1i") / 96.0)
        self.screen_w, self.screen_h = winutil.screen_size(self.root)
        self.wa = winutil.work_area(self.root)

        self.char_name = sprites.character_name(CHAR_FILE)
        self.outfits = sprites.outfit_names(CHAR_FILE)
        if self.cfg["outfit"] not in self.outfits:
            self.cfg["outfit"] = sprites.default_outfit(CHAR_FILE)
        phrases.NAME = self.char_name
        self.menu_title = self.char_name + "Buddy"
        self.phrases = load_phrases()
        self.player = sounds.Player(self.cfg["sound"])

        # state
        self.now = time.time()
        self.last = self.now
        self.dt = 0.033
        self.px = self.py = 0.0
        self.vx = self.vy = 0.0
        self.air = True
        self.bounces = 0
        self.app_seen = {}
        self.last_stop_x = None
        self.next_temp_say = time.time() + 1500
        self.tram = tram.TramFeed(os.environ.get('OMARBUDDY_TRAM_URL', tram.DEFAULT_URL))
        self.next_tram = time.time() + 120
        self.next_app_react = time.time() + 400      # first reaction no sooner than ~7 min after start
        self.fg_exe, self.fg_since = None, 0
        self.surface = None             # hwnd of the window we stand on, or None for the floor
        self.surf_l = 0
        self.facing = 1
        self.task = None
        self.task_name = ""
        self.wait_until = 0.0
        self.idle_until = 0.0
        self.offground = False
        self.dragging = False
        self.press = None
        self.samples = []
        self.reversals = []
        self.last_dir = 0
        self.dizzy_pending = False
        self.click_times = []
        self.wins = []
        self.win_by_hwnd = {}
        self.fake_windows = None
        self.next_win_refresh = 0.0
        self.pending = []
        self.wake_flag = False
        self.last_sleep = 0.0
        self.bubble_text = ""
        self.bubble_until = 0.0
        self.bubble_items = []
        self.status_text = ""
        self.status_items = []
        self.pomo = None
        self.timer = None
        self.next_second = 0.0
        self.next_talk = self.now + random.uniform(40, 90)
        self.music = music.MusicWatcher()
        self.last_tea = self.now
        self.music_was = False
        self.next_groove = 0.0
        self.music_start_ok = 0.0
        self.bob = 0.0                                      # little hop on each beat (visual only)
        self.anim_rate = 1.0                                # walk-cycle speed follows the walking speed
        self.next_joke_t = self.now + random.uniform(600, 1200)
        self.next_water = self.now + self.cfg["water_min"] * 60
        self.next_break = self.now + self.cfg["break_min"] * 60
        self.next_wallpaper = self.now + 5
        self.next_top = self.now + 3
        self.q = queue.Queue()
        self.anim = "idle"
        self.fi = 0
        self.ft = 0.0
        self.fixed = None
        self.loop = True
        self.done = False
        self.img_cache = {}
        self.umb_held = False
        self.rain_mode = False
        self.outfit_override = None
        self.peeking = False
        self.first_frame = False
        self.manual_pick = False
        self.popup = None
        self.picker = None
        self.thumbs = None
        self.last_interact = time.time()
        self.mood_stage = 0
        self.last_mood = 0.0
        self.wind = 0.0
        self.wind_dir = 270.0
        self.wx_force = None
        self.next_wx = self.now + 20
        self.next_gust = self.now + 25
        self.fly = None
        self.fly_win = None
        self.fly_cv = None
        self.fly_item = None
        self.umb_cache = {}
        self.umb_sheet = None
        self.hidden = False
        self.wx_cache = {}
        self.shown_key = None
        self.geom = None
        self.var_refs = []

        self.canvas = None
        self.build_window()
        phase("window + sprite sheet loaded")
        self.load_outfit(self.cfg["outfit"])

        # start on the floor somewhere near the right-hand side
        self.px = random.uniform(self.wa[0] + self.S, max(self.wa[0] + self.S + 1, self.wa[2] - self.S * 2))
        self.py = self.floor_y() - self.FOOT - 200 * self.k
        self.air = True
        self.set_anim("fall")
        self.start(self.greet_task(), "greet")
        self.default_autostart()
        self.music.start()
        self.start_control_server()
        phase("control server up, starting loop")
        self.root.after(TICK_MS, self.tick)

    # ---------------------------------------------------------------- setup
    def build_window(self):
        self.size_name, self.meta = sprites.pick_size(ART_ROOT, self.cfg["size"], self.dpi)
        self.sheets = {}
        self.img_cache = {}
        self.umb_sheet = None
        self.preload_pending = []
        self.SW, self.SH = self.meta["frame_w"], self.meta["frame_h"]
        self.S = self.SH                      # "height-like" size used for distances
        self.HW = self.SW / 2.0               # frame centre
        self.BODY = self.meta["body_w"]       # width of the figure
        self.FOOT = self.meta["ground"]
        self.k = self.SH / 142.0
        self.BW = int(self.SW + 220 * self.dpi)
        self.BHT = int(150 * self.dpi)
        self.BH = self.BHT + self.SH
        self.sx = (self.BW - self.SW) // 2
        if self.canvas is not None:
            self.canvas.destroy()
        self.canvas = tk.Canvas(self.root, width=self.BW, height=self.BH, bg=KEY, highlightthickness=0, bd=0)
        self.canvas.pack()
        self.sprite_item = self.canvas.create_image(self.sx, self.BHT, anchor="nw")
        self.font = tkfont.Font(family="Courier New", size=11, weight="bold")
        self.small_font = tkfont.Font(family="Courier New", size=9, weight="bold")
        self.canvas.bind("<ButtonPress-1>", self.on_press)
        self.canvas.bind("<B1-Motion>", self.on_motion)
        self.canvas.bind("<ButtonRelease-1>", self.on_release)
        self.canvas.bind("<Button-3>", self.on_menu)
        self.reload_sheet()
        self.geom = None
        self.bubble_items = []
        self.status_items = []

    def cur_outfit(self):
        return self.outfit_override or self.cfg["outfit"]

    def get_sheet(self, outfit, group="core"):
        key = (outfit, group)
        sh = self.sheets.get(key)
        if sh is None:
            t_ = _time.time()
            sh = sprites.load_sheet(tk, ART_ROOT, self.size_name, outfit, group)
            log("sheet %s@%s decoded in %.2fs (%dx%d)" % (outfit, group, _time.time() - t_, sh.width(), sh.height()))
            self.sheets[key] = sh
            while len(self.sheets) > 24:         # keep a generous handful; frames of dropped ones go too
                for k in list(self.sheets):
                    if k[0] not in (outfit, self.cur_outfit()):
                        del self.sheets[k]
                        for ck in [c for c in self.img_cache if c[0] == k[0]]:
                            del self.img_cache[ck]
                        break
                else:
                    break
        return sh

    def reload_sheet(self):
        self.outfit_now = self.cur_outfit()
        self.get_sheet(self.outfit_now, "core")
        if self.umb_sheet is None or getattr(self, "umb_size", None) != self.size_name:
            self.umb_sheet = sprites.load_umbrella(tk, ART_ROOT, self.size_name)
            self.umb_size = self.size_name
            self.umb_cache.clear()
        self.frames = {n: [(None, None, ms) for ms in a["ms"]] for n, a in self.meta["anims"].items()}
        self.shown_key = None
        self.preload_pending = [g for g in self.meta.get("group_order", ["core"]) if g != "core"]
        self.root.after(900, self.preload_next)

    def preload_next(self):
        """While idle, load the remaining small groups of the current outfit, one per call (never a long stall)."""
        try:
            if self.preload_pending and not self.dragging and not self.popup_open():
                self.get_sheet(self.cur_outfit(), self.preload_pending.pop(0))
            if self.preload_pending:
                self.root.after(500, self.preload_next)
        except Exception as e:
            log("preload: %s" % e)

    def popup_open(self):
        return ((self.popup is not None and self.popup.is_open())
                or (self.picker is not None and self.picker.is_open()))

    def load_outfit(self, name):
        self.cfg["outfit"] = name
        self.reload_sheet()

    def image_for(self, anim, fi, direction):
        key = (self.outfit_now, anim, fi, direction)
        img = self.img_cache.get(key)
        if img is None:
            sheet = self.get_sheet(self.outfit_now, self.meta["agroup"][anim])
            img = sprites.cut_frame(tk, sheet, self.meta, anim, fi, direction == 1)
            self.img_cache[key] = img
        return img

    # ------------------------------------------------------------ animation
    def set_anim(self, name, frame=None, loop=True):
        if self.umb_held:
            name = UMB_MAP.get(name, name)
        if name == self.anim and frame == self.fixed and loop == self.loop and not self.done:
            return
        if name != self.anim:
            self.anim_rate = 1.0
        self.anim, self.fixed, self.loop = name, frame, loop
        self.fi = 0 if frame is None else min(frame, len(self.frames[name]) - 1)
        self.ft = 0.0
        self.done = False

    def advance(self, dt):
        seq = self.frames[self.anim]
        if self.fixed is not None:
            self.fi = min(self.fixed, len(seq) - 1)
            return
        self.ft += dt * 1000 * self.anim_rate
        guard = 0
        while self.ft >= seq[self.fi][2] and guard < 8:
            guard += 1
            self.ft -= seq[self.fi][2]
            if self.fi + 1 >= len(seq):
                if self.loop:
                    self.fi = 0
                else:
                    self.done = True
                    self.ft = 0
                    break
            else:
                self.fi += 1

    def render(self):
        if not self.first_frame:
            self.first_frame = True
            phase("first frame drawn")
        d = 0 if self.facing >= 0 else 1
        key = (self.anim, self.fi, d)
        if key != self.shown_key:
            img, ox, oy = self.image_for(*key)
            self.canvas.itemconfig(self.sprite_item, image=img)
            self.canvas.coords(self.sprite_item, self.sx + ox, self.BHT + oy)
            self.shown_key = key
        wx = int(round(self.px)) - self.sx
        wy = int(round(self.py)) - self.BHT - int(self.bob * 7 * self.k)
        g = (wx, wy)
        if g != self.geom:
            self.root.geometry("%dx%d%+d%+d" % (self.BW, self.BH, wx, wy))
            self.geom = g

    # --------------------------------------------------------------- speech
    def say(self, text, secs=None, sound=True):
        text = text[:170]
        self.bubble_text = text
        self.bubble_until = self.now + (secs or max(3.0, 1.8 + 0.055 * len(text)))
        self.draw_bubble()
        if sound:
            self.player.play("pop")

    def clear_bubble(self):
        if self.bubble_text:
            self.bubble_text = ""
            self.draw_bubble()

    def bubble_bottom(self):
        return self.BHT - int(12 * self.dpi) - (int(24 * self.dpi) if self.status_text else 0)

    def draw_bubble(self):
        c = self.canvas
        for i in self.bubble_items:
            c.delete(i)
        self.bubble_items = []
        if not self.bubble_text:
            return
        pad = int(8 * self.dpi)
        t = c.create_text(self.BW // 2, 0, text=self.bubble_text, font=self.font, width=self.BW - int(50 * self.dpi),
                          justify="center", fill=INK, anchor="s")
        x0, y0, x1, y1 = c.bbox(t)
        c.move(t, 0, (self.bubble_bottom() - pad) - y1)
        x0, y0, x1, y1 = c.bbox(t)
        bx0, by0, bx1, by1 = x0 - pad, y0 - pad, x1 + pad, y1 + pad
        d = max(3, int(4 * self.dpi))

        def poly(inset, color):
            a, b, e, f = bx0 + inset, by0 + inset, bx1 - inset, by1 - inset
            return c.create_polygon(a + d, b, e - d, b, e, b + d, e, f - d, e - d, f, a + d, f, a, f - d, a, b + d,
                                    fill=color, outline="")

        cx = self.BW // 2
        tl = int(12 * self.dpi)
        items = [poly(0, INK), poly(2, PAPER),
                 c.create_polygon(cx - 9, by1 - 1, cx + 9, by1 - 1, cx, by1 + tl, fill=INK, outline=""),
                 c.create_polygon(cx - 6, by1 - 2, cx + 6, by1 - 2, cx, by1 + tl - 4, fill=PAPER, outline="")]
        c.tag_raise(t)
        self.bubble_items = items + [t]

    def draw_status(self):
        c = self.canvas
        for i in self.status_items:
            c.delete(i)
        self.status_items = []
        if not self.status_text:
            return
        y = self.BHT - int(11 * self.dpi)
        t = c.create_text(self.BW // 2, y, text=self.status_text, font=self.small_font, fill="#ffffff")
        x0, y0, x1, y1 = c.bbox(t)
        r = c.create_rectangle(x0 - 7, y0 - 3, x1 + 7, y1 + 3, fill="#2a2140", outline=INK, width=2)
        c.tag_raise(t)
        self.status_items = [r, t]

    # ------------------------------------------------------------ geometry
    def floor_y(self):
        if self.cfg["ground"] == "wallpaper":
            return min(self.wa[3], int(self.screen_h * 0.865))
        return self.wa[3]

    def bounds(self):
        e = self.BODY * 0.3 - self.HW
        if self.surface is not None and self.surface in self.win_by_hwnd:
            w = self.win_by_hwnd[self.surface]
            return w.get("vl", w["l"]) + e, w.get("vr", w["r"]) - self.BODY * 0.3 - self.HW
        lo, hi = self.screen_x_range()                       # same limits as the hard screen clamp
        return lo + self.BODY * 0.2, hi - self.BODY * 0.2

    def refresh_windows(self):
        if self.fake_windows is not None:
            wins = list(self.fake_windows)
        elif self.cfg["windows"]:
            try:
                wins = winutil.visible_windows()
            except Exception:
                wins = []
        else:
            wins = []
        ok = []
        for w in wins:
            if w["t"] < self.wa[1] + self.S + 20 or w["t"] > self.floor_y() - self.S // 2:
                continue
            if w["r"] < self.wa[0] or w["l"] > self.wa[2]:
                continue
            # only the really visible, on-screen stretch of its top edge counts as ground
            segs = [(max(a, self.wa[0]), min(b, self.wa[2])) for a, b in w.get("segs", [(w["l"], w["r"])])]
            segs = [(a, b) for a, b in segs if b - a >= self.S * 0.5]
            if not segs:
                continue
            w["segs"] = segs
            w["vl"], w["vr"] = max(segs, key=lambda ab: ab[1] - ab[0])
            ok.append(w)
        self.wins = ok if (self.cfg["windows"] or self.fake_windows is not None) else []
        self.win_by_hwnd = {w["hwnd"]: w for w in self.wins}
        sig = tuple(sorted(self.win_by_hwnd))
        if sig != getattr(self, "_win_sig", None) and time.time() - getattr(self, "_win_log_t", 0) > 8:
            self._win_sig, self._win_log_t = sig, time.time()
            log("surfaces wa=%s: %s" % (tuple(self.wa), "; ".join(
                "%s [%d..%d @%d] vis=%s" % (w["title"][:24], w["l"], w["r"], w["t"],
                                            [(int(a), int(b)) for a, b in w["segs"]]) for w in self.wins[:12])))

    # ---------------------------------------------------------------- tasks
    def start(self, gen, name=""):
        self.interrupt(keep_air=True)
        self.task, self.task_name, self.wait_until = gen, name, 0.0

    def interrupt(self, keep_air=False):
        if self.task is not None:
            try:
                self.task.close()
            except Exception:
                pass
        self.task, self.task_name = None, ""
        self.peeking = False
        if self.anim in ("poof_in", "poof_out"):           # never leave the smoke cloud on screen
            self.set_anim("idle")
        if self.offground:
            self.offground = False
            if not keep_air:
                self.air = True
                self.vy = 0
        self.clear_fixed()

    def clear_fixed(self):
        self.fixed = None

    def run_task(self):
        if self.task is None or self.now < self.wait_until:
            return
        try:
            d = next(self.task)
            self.wait_until = self.now + (d or 0)
        except StopIteration:
            self.task, self.task_name = None, ""
            self.offground = False
            self.idle_until = self.now + random.uniform(0.4, 1.8)
        except Exception:
            log("task error: " + traceback.format_exc())
            self.task, self.task_name = None, ""
            self.offground = False

    # ---- movement helpers (generators; use with `yield from`)
    def screen_x_range(self):
        """Allowed frame-left positions so the whole body stays on the screen (work area)."""
        half = self.BODY * 0.5
        return self.wa[0] + half - self.HW, self.wa[2] - half - self.HW

    def clamp_screen(self):
        if self.peeking:
            return
        lo, hi = self.screen_x_range()
        if (self.px < lo or self.px > hi) and time.time() - getattr(self, "_edge_log_t", 0) > 3:
            self._edge_log_t = time.time()
            log("edge hit px=%.0f range=%.0f..%.0f surface=%s wa=%s" % (self.px, lo, hi, self.surface, tuple(self.wa)))
        if self.px < lo:
            self.px = lo
            self.vx = abs(self.vx) * 0.4
            self.facing = 1
        elif self.px > hi:
            self.px = hi
            self.vx = -abs(self.vx) * 0.4
            self.facing = -1

    def walk_to(self, tx, speed=None, anim="walk"):
        """Walk to tx.  Eases in and out, and the stride speeds up / slows down with the pace."""
        lo, hi = self.screen_x_range()
        tx = max(lo, min(hi, tx))
        sp = (speed or random.uniform(55, 95)) * self.k
        self.set_anim(anim)
        t0 = self.now
        try:
            while True:
                dx = tx - self.px
                run_in = min(1.0, 0.3 + (self.now - t0) / 0.5)           # speed up over the first half second
                run_out = min(1.0, 0.3 + abs(dx) / (sp * 0.55 + 1))      # slow down into the stop
                v = sp * min(run_in, run_out)
                if abs(dx) <= v * self.dt * 1.5 + 1:
                    self.px = tx
                    return
                self.facing = 1 if dx > 0 else -1
                self.px += self.facing * v * self.dt
                self.anim_rate = max(0.6, min(1.5, (v / self.k) / 75.0))
                yield 0
        finally:
            self.anim_rate = 1.0

    def play_for(self, anim, secs, loop=True):
        self.set_anim(anim, loop=loop)
        end = self.now + secs
        while self.now < end:
            yield 0

    # ---- behaviours
    def greet_task(self):
        while self.air:
            yield 0
        h = datetime.datetime.now().hour
        if 5 <= h < 12:
            msg = "%s %s! %s" % (phrases.pick("greet_morning"), self.char_name, phrases.pick("morning_extra"))
        elif 12 <= h < 17:
            msg = "%s %s! Gahez!" % (phrases.pick("greet_noon"), self.char_name)
        elif 17 <= h < 22:
            msg = "%s %s! %s" % (phrases.pick("greet_evening"), self.char_name, phrases.pick("evening_extra"))
        else:
            msg = phrases.pick("greet_night")
        self.player.play("hello")
        self.say(msg[:170], 5)
        yield from self.play_for("wave", 2.2)

    def b_idle(self):
        self.set_anim(random.choice(["idle", "idle", "look"]))
        yield random.uniform(2.0, 5.0)

    def b_walk(self):
        """Wander for a while (stops now and then to look around).  A tea break comes round every ~3 minutes."""
        end = self.now + random.uniform(20, 45)
        while self.now < end:
            lo, hi = self.bounds()
            tx = random.uniform(lo, hi)
            if abs(tx - self.px) < self.S * 0.8:
                tx = lo if self.px > (lo + hi) / 2 else hi
            yield from self.walk_to(tx)
            if random.random() < 0.35:
                self.set_anim(random.choice(["look", "idle"]))
                yield random.uniform(0.8, 2.4)
            else:
                yield 0

    def b_tea_break(self):
        self.last_tea = self.now
        yield from self.play_for("sit_down", 0.48, loop=False)
        rest_end = self.now + 60.0
        self.say("a777...elshay da mazag", 4.2, sound=False)
        yield from self.play_for("sit_tea", 4.2)
        self.set_anim("sit")
        yield max(0.0, rest_end - self.now)
        yield from self.play_for("sit_up", 0.48, loop=False)

    def b_walk_off(self):
        w = self.win_by_hwnd.get(self.surface)
        if not w:
            return
        go_left = (self.px + self.HW) < (w["l"] + w["r"]) / 2
        yield from self.walk_to(w["l"] - self.HW - self.BODY * 0.5 if go_left else w["r"] - self.HW + self.BODY * 0.5)

    def b_sit(self):
        self.set_anim("sit")
        yield random.uniform(4, 10)
        if random.random() < 0.4:
            self.say(self.idle_line())
            yield 3

    def b_say(self, text=None):
        self.set_anim("talk")
        self.say(text or self.idle_line())
        yield max(2.0, self.bubble_until - self.now - 0.8)
        self.set_anim("idle")
        yield 0.5

    def b_wave(self):
        self.say(phrases.pick("click"), 2.5)
        yield from self.play_for("wave", 2.4)

    def b_love(self):
        self.say(phrases.pick("love"), 2.5)
        yield from self.play_for("love", 2.4)

    def b_dance(self):
        self.say(phrases.pick("dance"), 2.5)
        self.player.play("hello")
        yield from self.play_for(random.choice(DANCES), 4.4)

    def music_on(self):
        return bool(self.cfg["music"] and self.music.playing)

    def b_music_start(self):
        """The buddy just noticed music: perk up and dance for a while."""
        self.say(random.choice(MUSIC_LINES), 3.2, sound=False)
        yield from self.b_groove(random.uniform(9, 16))

    def b_groove(self, secs=12.0):
        """Dance while the music plays (stops early when it stops)."""
        self.next_groove = self.now + secs + random.uniform(8, 20)
        end = self.now + secs
        move = None
        while self.now < end and self.music_on():
            if move is None or self.now >= move_end:         # change the move every few seconds
                move = random.choice([d for d in DANCES if d != move])
                move_end = self.now + random.uniform(2.6, 4.5)
                self.set_anim(move)
            yield 0
        self.set_anim("idle")
        yield 0.3

    def b_jump(self):
        self.set_anim("jump", frame=0)
        yield 0.18
        self.player.play("jump")
        self.vy = -820 * self.k
        self.vx = random.choice([-1, 0, 1]) * 90 * self.k
        self.air = True
        self.surface_hold = self.surface
        yield 0

    def b_guitar(self):
        self.say(phrases.pick("guitar"), 2.5)
        for i in range(3):
            self.player.play("guitar")
            yield from self.play_for("guitar", 0.95)
        self.say(phrases.pick("pushup"), 2.5)
        yield from self.play_for("wave", 1.5)

    def b_pushup(self):
        self.set_anim("pushup")
        for i in range(1, 7):
            self.say(str(i), 0.8, sound=False)
            self.player.play("click")
            yield 0.85
        self.say(phrases.pick("pushup_end"), 2.2)
        yield from self.play_for("cheer", 1.6)

    def b_kick(self):
        self.set_anim("kick", loop=False)
        yield 0.32
        self.player.play("kick")
        yield 1.0
        self.say(phrases.pick("kick"), 2.8)
        self.player.play("cheer")
        yield from self.play_for("cheer", 2.2)

    def b_phone(self):
        self.say(phrases.pick("phone"), 2.8)
        yield from self.play_for("phone", 6.5)
        self.say("...e7na kam sa3a bn-scroll?", 3)
        yield from self.play_for("surprised", 2.5)

    def b_coffee(self):
        self.say(phrases.pick("coffee"), 2.5)
        yield from self.play_for("coffee", 7)

    def b_yawn(self):
        self.player.play("yawn")
        yield from self.play_for("yawn", 2.0)

    def b_cheer(self, text=None):
        self.say(text or phrases.pick("cheer"), 3.5)
        self.player.play("cheer")
        yield from self.play_for("cheer", 3.2)

    def b_mood(self, kind, secs=3.0, text=None, sound="pop"):
        """Show an emotion: the matching animation plus a Franco line."""
        self.say(text or phrases.pick(kind), max(2.5, secs), sound=bool(sound))
        yield from self.play_for(kind, secs)

    def b_swap(self, apply, line=""):
        """Change clothes with a puff of smoke; `apply` swaps the outfit while the cloud hides him."""
        done = [False]
        try:
            self.player.play("hello")
            yield from self.play_for("poof_in", 0.33, loop=False)
            try:
                apply()
            except Exception:
                log("outfit swap error: " + traceback.format_exc())
            done[0] = True
            yield from self.play_for("poof_out", 0.45, loop=False)
        finally:
            if not done[0]:                         # interrupted before the swap: still apply it, drop the cloud
                try:
                    apply()
                except Exception:
                    log("outfit swap error: " + traceback.format_exc())
            if self.anim in ("poof_in", "poof_out"):
                self.set_anim("idle")
        if line is not None:                        # None = stay quiet (the rain jacket has its own line)
            self.say(line or phrases.pick("outfit"), 3)
        yield from self.play_for("happy", 1.3)

    def b_annoyed(self):
        self.say(phrases.pick("annoyed"), 2.8)
        self.player.play("dizzy")
        yield from self.play_for("angry", 2.4)

    def b_dizzy(self):
        self.say(phrases.pick("dizzy"), 3.5)
        self.player.play("dizzy")
        yield from self.play_for("dizzy", 3.5)
        self.say(phrases.pick("back"), 2.2)
        yield 0.2

    def b_land(self):
        self.set_anim("land", loop=False)
        self.clear_bubble() if self.bubble_text == "" else None
        if self.dizzy_pending:
            self.dizzy_pending = False
            yield 0.2
            yield from self.b_dizzy()
        else:
            yield 0.3

    def b_reminder(self, text, anim="wave", sound="coin"):
        self.player.play(sound)
        self.say(text, 7, sound=False)
        yield from self.play_for(anim, 6.5)

    def b_sleep(self, secs=None):
        self.last_sleep = self.now
        self.wake_flag = False
        self.say(phrases.pick("sleep"), 3)
        yield from self.b_yawn()
        self.set_anim("sit")
        yield 0.8
        end = self.now + (secs or random.uniform(70, 200))
        self.set_anim("sleep")
        while self.now < end and not self.wake_flag:
            yield 0
        self.player.play("pop")
        if self.wake_flag:
            self.say(phrases.pick("wake"), 3)
            yield from self.play_for("sleepy", 2.0)
        else:
            self.say(phrases.pick("wake"), 3)
            yield from self.play_for("wave", 2.0)
        self.wake_flag = False

    def b_follow(self):
        """Chase the mouse cursor for as long as 'Follow my cursor' is on."""
        idle_since = self.now
        while self.cfg["follow"]:
            tx = self.root.winfo_pointerx() - self.HW
            lo, hi = self.bounds()
            tx = max(lo, min(hi, tx))
            dx = tx - self.px
            if abs(dx) > self.S * 0.7:
                self.facing = 1 if dx > 0 else -1
                self.set_anim("walk")
                self.px += self.facing * min(abs(dx), 150 * self.k * self.dt * (1.6 if abs(dx) > 500 * self.k else 1))
                idle_since = self.now
            else:
                self.facing = 1 if dx >= 0 else -1
                if self.now - idle_since > 7:
                    self.say(phrases.pick("click"), 2.5)
                    self.set_anim("wave")
                    yield 2.4
                    idle_since = self.now
                else:
                    self.set_anim("look" if self.now - idle_since > 1.5 else "idle")
            yield 0

    def b_ride_tram(self, forced=False):
        """Walk to the tram stop, wait (as long as it takes) for the doors, step in, ride, hop off at the end."""
        st = self.tram.poll_now()                      # one real look first, never a stale "no tram"
        t0 = self.now
        told = False
        while not st or st["phase"] not in ("approaching", "stopped", "doors_open", "doors_closing"):
            if self.now - t0 > (240 if forced else 90):
                self.say(phrases.pick("tram_none"), 3)
                yield from self.play_for("look", 1.5)
                return
            if not told:
                told = True
                self.say("Mafeesh tram delwa2ty, hastanna 3and el mo2af.", 4)
            if self.last_stop_x is not None:
                tx = self.last_stop_x - self.HW
                if abs(tx - self.px) > 6:
                    yield from self.walk_to(tx, speed=100)
            self.set_anim("idle")
            if self.now - t0 > 45 and not self.tram.seen:
                self.say("Mesh bashoof tram abadan... law el wallpaper mesh 3ala el harbour (el corniche), el tram mesh hayegy.", 6)
                self.tram.seen = True                  # say it once
            yield 0.5
            st = self.tram.poll()
        self.last_stop_x = st["stop_x"]
        self.set_anim("look")
        self.say(phrases.pick("tram_look"), 2.5)
        deadline = self.now + 90
        # 1) go to the stop and wait for the doors
        while self.now < deadline:
            st = self.tram.poll()
            if not st:
                yield 0.3
                st = self.tram.poll()
                if not st:
                    return
            self.last_stop_x = st["stop_x"]
            if st["phase"] == "doors_open" and st["door_open"] > 0.5:
                break
            tx = st["stop_x"] - self.HW
            if abs(tx - self.px) > 6:
                yield from self.walk_to(tx, speed=120)
            else:
                self.facing = 1 if st["x"] > self.px + self.HW else -1
                self.set_anim("idle")
            yield 0.2
        else:
            return
        # 2) step through the door
        st = self.tram.poll()
        if not st or st["phase"] != "doors_open":
            return
        yield from self.walk_to(st["door_x"] - self.HW, speed=110)
        st = self.tram.poll() or st
        board_stop = st["stop_id"]
        self.player.play("hello")
        # 3) ride: stay glued to the door while the tram moves
        self.riding = True
        self.set_anim("sit")
        self.say(phrases.pick("tram_board"), 3)
        try:
            ride_end = self.now + 120
            seen_move = False
            while self.now < ride_end:
                st = self.tram.poll()
                if not st:
                    break
                lo, hi = self.screen_x_range()
                self.px = max(lo, min(hi, st["door_x"] - self.HW))
                if st.get("floor_y"):
                    self.py = float(st["floor_y"]) - self.FOOT
                if st["phase"] in ("departing",) or abs(st["vx"]) > 15:
                    seen_move = True
                at_new_stop = st["phase"] == "idle" or st["stop_id"] != board_stop      # tram gone / a new one came
                near_edge = self.px <= lo + 4 or self.px >= hi - 4
                if at_new_stop or (seen_move and near_edge):
                    break
                yield 0
        finally:
            self.riding = False
        # 4) hop off
        self.facing = -self.facing if random.random() < 0.5 else self.facing
        self.vx = self.facing * 140 * self.k
        self.vy = -420 * self.k
        self.air = True
        self.set_anim("jump", frame=1)
        self.surface = None
        self.say(phrases.pick("tram_off"), 3)
        self.next_tram = self.now + random.uniform(600, 1200)
        yield 0.2

    def b_joke(self):
        """Tell a nokta in two bubbles (setup, then punchline) and laugh."""
        setup, punch = nokat.next_joke()
        self.next_joke_t = self.now + random.uniform(1200, 2400)
        self.set_anim("talk")
        self.say(setup, 12)
        yield max(4.0, 1.6 + 0.07 * len(setup))
        self.set_anim("idle")
        yield 1.4
        self.say(punch, 6, sound=False)
        self.player.play("hello")
        yield 1.6
        yield from self.play_for("laugh", 3.0)

    def b_climb(self):
        wa = self.wa
        left = (self.px + self.HW) < (wa[0] + wa[2]) / 2
        wall_x = wa[0] + self.BODY * 0.42 - self.HW if left else wa[2] - self.BODY * 0.42 - self.HW
        yield from self.walk_to(wall_x)
        self.facing = 1 if left else -1
        self.offground = True
        floor_top = self.floor_y() - self.FOOT
        top_limit = wa[1] + 10
        ty = floor_top - random.uniform(0.35, 0.85) * max(10, floor_top - top_limit)
        self.set_anim("climb")
        self.say(phrases.pick("climb"), 2.2)
        while self.py > ty:
            self.py -= 62 * self.k * self.dt
            yield 0
        self.set_anim("hang")
        self.say(phrases.pick("climb"), 3)
        yield random.uniform(2.5, 4)
        if random.random() < 0.5:
            self.set_anim("climb")
            while self.py < floor_top:
                self.py += 62 * self.k * self.dt
                yield 0
            self.py = floor_top
            self.offground = False
        else:
            self.say("Yaaaay!", 2)
            self.offground = False
            self.air = True
            self.vy = 0
            self.vx = (1 if left else -1) * 60 * self.k
            yield 0

    def b_peek(self):
        wa = self.wa
        left = random.random() < 0.5
        S, B = self.S, self.BODY
        hidden = wa[0] - self.HW + B * 0.1 if left else wa[2] - self.HW - B * 0.1
        shown = wa[0] - self.HW + B * 0.5 if left else wa[2] - self.HW - B * 0.5
        self.facing = 1 if left else -1
        self.peeking = True
        self.px = hidden
        self.set_anim("peek")
        sp = abs(shown - hidden) / 0.9
        while abs(self.px - shown) > sp * self.dt * 1.5:
            self.px += (1 if shown > self.px else -1) * sp * self.dt
            yield 0
        self.px = shown
        yield 2.5
        self.say(phrases.pick("peek"), 2.5)
        yield 3
        while abs(self.px - hidden) > sp * self.dt * 1.5:
            self.px += (1 if hidden > self.px else -1) * sp * self.dt * 1.4
            yield 0
        yield 1.0
        self.peeking = False
        yield from self.walk_to(random.uniform(wa[0] - self.HW + 2 * B, wa[2] - self.HW - 2 * B))

    def b_leap(self):
        """Jump up onto the top edge of an open window."""
        g = 2400 * self.k
        foot = self.py + self.FOOT
        cx = self.px + self.HW
        cands = []
        for w in self.wins:
            if w["hwnd"] == self.surface:
                continue
            h = foot - w["t"]
            if h < self.S * 0.3 or h > self.S * 3.2:
                continue
            lo, hi = w.get("vl", w["l"]) + self.S * 0.3, w.get("vr", w["r"]) - self.S * 0.3
            if hi <= lo:
                continue
            tx = max(lo, min(hi, cx))
            if abs(tx - cx) > 650 * self.k:
                continue
            cands.append((abs(tx - cx), w, tx, h))
        if not cands:
            self.set_anim("look")
            yield 1
            return
        _, w, tx, h = random.choice(cands)
        apex = h + self.S * 0.3
        vy0 = -math.sqrt(2 * g * apex)
        t_total = abs(vy0) / g + math.sqrt(2 * self.S * 0.3 / g)
        self.facing = 1 if tx > cx else -1
        self.set_anim("jump", frame=0)
        yield 0.2
        self.say(phrases.pick("jump"), 1.6)
        self.player.play("jump")
        self.vy = vy0
        self.vx = (tx - cx) / t_total
        self.air = True
        yield 0

    # ---- picking what to do next
    def hour(self):
        return datetime.datetime.now().hour

    def focus_mode(self):
        return bool(self.pomo and self.pomo["phase"] == "work")

    def pick_behavior(self):
        lo, hi = self.bounds()
        if self.px < lo - 2 or self.px > hi + 2:
            tx = max(lo, min(hi, self.px))
            return self.walk_gen(tx), "walk"
        if self.cfg["follow"]:
            return self.b_follow(), "follow"
        if self.rain_mode:
            if self.umb_held:
                return random.choice([(self.b_idle(), "idle"), (self.b_walk(), "walk"), (self.b_walk(), "walk")])
            if self.fly is not None and self.fly["phase"] != "landed":
                return self.b_wet(), "wet"
            if self.fly is not None:
                return self.b_fetch_umbrella(), "fetch"
        h = self.hour()
        if h < 5 and self.now - self.last_sleep > 300 and random.random() < 0.6:
            return self.b_sleep(random.uniform(120, 300)), "sleep"
        if not self.focus_mode() and self.surface is None and not self.umb_held and self.now - self.last_tea > 180:
            return self.b_tea_break(), "tea"
        opts = []
        if self.focus_mode():
            opts = [(5, self.b_idle, "idle"), (3, self.b_sit, "sit"), (1, self.b_walk, "walk")]
        else:
            opts = [(3, self.b_idle, "idle"), (4, self.b_walk, "walk"), (1.6, self.b_sit, "sit"),
                    (0.8, self.b_guitar, "guitar"), (0.7, self.b_pushup, "pushup"), (0.7, self.b_kick, "kick"),
                    (0.9, self.b_phone, "phone"), (0.7, self.b_dance, "dance"), (0.5, self.b_coffee, "coffee")]
            if self.surface is None:
                opts += [(0.9, self.b_climb, "climb"), (0.6, self.b_peek, "peek")]
            if self.cfg["windows"] and self.wins:
                opts += [(1.6, self.b_leap, "leap")]
            if self.cfg["tram_ride"] and self.surface is None and self.now >= self.next_tram:
                ts = self.tram.poll()
                if ts and ts["phase"] in ("approaching", "stopped", "doors_open"):
                    opts += [(6, self.b_ride_tram, "tram")]
            if self.music_on() and self.now >= self.next_groove and not self.umb_held:
                opts += [(7, self.b_groove, "groove")]
            if self.surface is not None:
                opts += [(1.2, self.b_walk_off, "walkoff")]
            if h >= 23 or h < 5:
                opts += [(1.5, self.b_yawn, "yawn"), (1.2, lambda: self.b_mood("sleepy", 3.2), "mood")]
            idle = self.now - self.last_interact
            opts += [(0.7, lambda: self.b_mood("happy", 2.6), "mood"), (0.5, lambda: self.b_mood("laugh", 2.4), "mood")]
            if idle > 150:
                opts += [(1.0, lambda: self.b_mood("bored", 3.5), "mood")]
            if self.cfg["talk"] and self.now >= self.next_talk:
                opts += [(8, self.b_say, "say")]
            if self.cfg["talk"] and self.now >= self.next_joke_t and not self.rain_mode:
                opts += [(3, self.b_joke, "joke")]
        total = sum(w for w, _, _ in opts)
        r = random.uniform(0, total)
        for w, f, n in opts:
            r -= w
            if r <= 0:
                if n == "say":
                    self.next_talk = self.now + random.uniform(45, 110)
                return f(), n
        return self.b_idle(), "idle"

    def walk_gen(self, tx):
        yield from self.walk_to(tx)

    # ---------------------------------------------------------------- mouse
    def on_press(self, e):
        self.last_interact = self.now
        self.mood_stage = 0
        self.press = {"x": e.x_root, "y": e.y_root, "t": self.now, "ox": e.x_root - self.px, "oy": e.y_root - self.py,
                      "moved": False}

    def on_motion(self, e):
        p = self.press
        if not p:
            return
        if not p["moved"]:
            if abs(e.x_root - p["x"]) + abs(e.y_root - p["y"]) < 7:
                return
            p["moved"] = True
            self.interrupt()
            self.dragging = True
            self.air = False
            self.surface = None
            self.samples = []
            self.reversals = []
            self.last_dir = 0
            self.dizzy_pending = False
            self.set_anim("drag")
            self.player.play("grab")
            self.clear_bubble()
        old = self.px
        self.px = e.x_root - p["ox"]
        self.py = e.y_root - p["oy"]
        self.samples.append((time.time(), e.x_root, e.y_root))
        self.samples = self.samples[-12:]
        dx = self.px - old
        if abs(dx) > 5:
            d = 1 if dx > 0 else -1
            if d != self.last_dir and self.last_dir != 0:
                self.reversals.append(time.time())
            self.last_dir = d
            self.reversals = [t for t in self.reversals if time.time() - t < 1.4]
            if len(self.reversals) >= 6 and not self.dizzy_pending:
                self.dizzy_pending = True
                self.say(phrases.pick("dizzy"), 2.5)
                self.player.play("dizzy")

    def on_release(self, e):
        p, self.press = self.press, None
        if not p:
            return
        if self.dragging:
            self.dragging = False
            vx = vy = 0.0
            now = time.time()
            recent = [s for s in self.samples if now - s[0] < 0.12]
            if len(recent) >= 2:
                dt = max(0.02, recent[-1][0] - recent[0][0])
                vx = (recent[-1][1] - recent[0][1]) / dt
                vy = (recent[-1][2] - recent[0][2]) / dt
            cap = 1700 * self.k
            self.vx = max(-cap, min(cap, vx))
            self.vy = max(-cap, min(cap, vy))
            self.air = True
            self.bounces = 0
            self.set_anim("fall")
        elif self.status_text and self.on_status_pill(e.x, e.y):
            self.status_click_menu(e.x_root, e.y_root)       # clicked the countdown: pause / cancel
        elif e.y < self.BHT - 4:
            self.clear_bubble()                    # clicked the speech bubble
        else:
            self.on_click()

    def on_click(self):
        self.click_times = [t for t in self.click_times if self.now - t < 2.5] + [self.now]
        self.player.play("click")
        if self.task_name == "sleep":
            self.wake_flag = True
            return
        if self.air:
            return
        if len(self.click_times) >= 5:
            self.click_times = []
            self.start(self.b_annoyed(), "annoyed")
            return
        if self.now - self.last_interact > 480:
            self.last_interact = self.now
            self.start(self.b_mood("excited", 2.6, "Wahashtny ya basha! Kont fein?"), "mood")
            return
        self.last_interact = self.now
        choice = random.choice(["wave", "jump", "dance", "love", "say", "wave", "cheer", "happy", "happy", "laugh"])
        gens = {"wave": self.b_wave, "jump": self.b_jump, "dance": self.b_dance, "love": self.b_love,
                "say": lambda: self.b_say(phrases.pick("click")),
                "cheer": lambda: self.b_cheer("Yaaay!"),
                "happy": lambda: self.b_mood("happy", 2.6), "laugh": lambda: self.b_mood("laugh", 2.4)}
        self.start(gens[choice](), choice)

    # ----------------------------------------------------------------- menu
    def on_menu(self, e):
        self.last_interact = self.now
        self.mood_stage = 0
        if self.popup is None:
            self.popup = menu_ui.PopupMenu(self.root, self.dpi, self.wa)
        self.popup.wa = self.wa
        try:
            self.popup.show(e.x_root, e.y_root, self.menu_title, self.main_entries)
        except Exception:
            log("menu error: " + traceback.format_exc())

    def thumb(self, name):
        """Small card picture of an outfit (from art/<size>/thumbs.png)."""
        if self.thumbs is None:
            self.thumbs = {}
            try:
                meta = json.load(open(os.path.join(ART_ROOT, self.size_name, "thumbs.json"), encoding="utf-8"))
                strip = tk.PhotoImage(file=os.path.join(ART_ROOT, self.size_name, "thumbs.png"))
                cw, chh = meta["cell"]
                for n, nm in enumerate(meta["names"]):
                    img = tk.PhotoImage()
                    img.tk.call(img, "copy", strip, "-from", n * cw, 0, (n + 1) * cw, chh)
                    self.thumbs[nm] = img
            except Exception:
                log("thumbs: " + traceback.format_exc())
        return self.thumbs.get(name)

    def do(self, factory, name):
        def run():
            if self.air or self.dragging:
                return
            self.wake_flag = True
            self.start(factory(), name)
        return run

    def toggle(self, key, after=None):
        def run():
            self.cfg[key] = not self.cfg[key]
            if after:
                after()
            save_settings(self.cfg)
        return run

    def flip(self, key, after=None):
        def cb():
            self.toggle(key, after)()
        return cb

    def main_entries(self):
        d = self.do
        acts = [("\U0001F44B", "Wave", self.b_wave, "wave"), ("\U0001F998", "Jump", lambda: self.b_jump(), "jump"),
                ("\U0001F483", "Dance", self.b_dance, "dance"), ("\U0001F3B8", "Play guitar", self.b_guitar, "guitar"),
                ("\U0001F4AA", "Push-ups", self.b_pushup, "pushup"), ("\u26BD", "Kick the ball", self.b_kick, "kick"),
                ("\U0001F4F1", "Scroll phone", self.b_phone, "phone"), ("\u2615", "Coffee break", self.b_coffee, "coffee"),
                ("\u2615", "Sit and drink tea", self.b_tea_break, "tea"),
                ("\U0001F971", "Yawn", self.b_yawn, "yawn"), ("\U0001F634", "Take a nap", self.b_sleep, "sleep"),
                ("\u2764\uFE0F", "Show love", self.b_love, "love"), ("\U0001F9D7", "Climb the wall", self.b_climb, "climb"),
                ("\U0001F648", "Peek-a-boo", self.b_peek, "peek"), ("\U0001FA9F", "Hop on window", self.b_leap, "leap"),
                ("\U0001F68B", "Ride the tram", lambda: self.b_ride_tram(True), "tram")]
        moods = [("happy", "\U0001F604", "Happy"), ("excited", "\U0001F929", "Excited"), ("sad", "\U0001F622", "Sad"),
                 ("cry", "\U0001F62D", "Crying"), ("angry", "\U0001F620", "Angry"), ("bored", "\U0001F611", "Bored"),
                 ("laugh", "\U0001F602", "Laughing"), ("sleepy", "\U0001F62A", "Sleepy")]

        def page_acts():
            ent = [("item", ic, lb, d(f, n), {"half": True}) for ic, lb, f, n in acts]
            return "Do something", ent

        def page_moods():
            return "Mood", [("item", ic, lb, d((lambda m=m: self.b_mood(m, 3.5)), m), {"half": True})
                                for m, ic, lb in moods]

        def page_outfits():
            cells = [(n, self.thumb(n), n == self.cfg["outfit"], (lambda n=n: self.change_outfit(n))) for n in self.outfits]
            return "Outfit", [("grid", cells)]

        def page_pomo():
            return "Pomodoro", [("item", "\U0001F345", "25 min work / 5 min break", lambda: self.start_pomodoro(25, 5)),
                                ("item", "\U0001F525", "50 min work / 10 min break", lambda: self.start_pomodoro(50, 10)),
                                ("item", "\u23F9\uFE0F", "Stop Pomodoro", self.cancel_timers)]

        def page_ground():
            g = self.cfg["ground"]
            return "Ground", [("radio", "Walk along the taskbar", g == "taskbar", lambda: self.set_ground("taskbar")),
                              ("radio", "Walk on the wallpaper strip", g == "wallpaper", lambda: self.set_ground("wallpaper"))]

        def page_wall():
            return "Wallpaper", [
                ("toggle", "\U0001F305", "Change by time of day", lambda: self.cfg["wallpaper_auto"],
                 self.flip("wallpaper_auto", self.wallpaper_toggled)),
                ("item", "\U0001F5BC\uFE0F", "Change it now", lambda: self.apply_wallpaper(force=True, say=True)),
                ("item", "\u21A9\uFE0F", "Restore my old wallpaper", self.restore_wallpaper)]

        def page_settings():
            return "Settings", [
                ("toggle", "\U0001F43E", "Follow my cursor", lambda: self.cfg["follow"],
                 self.flip("follow", lambda: self.interrupt(keep_air=True))),
                ("toggle", "\U0001FA9F", "Sit on windows", lambda: self.cfg["windows"],
                 self.flip("windows", self.refresh_windows)),
                ("toggle", "\U0001F4AC", "Random speech bubbles", lambda: self.cfg["talk"], self.flip("talk")),
                ("toggle", "\U0001F3B5", "Dance to music", lambda: self.cfg["music"], self.flip("music")),
                ("toggle", "\U0001F68B", "Auto tram rides", lambda: self.cfg["tram_ride"], self.flip("tram_ride")),
                ("toggle", "\U0001F5A5", "App reactions", lambda: self.cfg["app_react"], self.flip("app_react")),
                ("toggle", "\U0001F4A7", "Water / break reminders", lambda: self.cfg["reminders"], self.flip("reminders")),
                ("toggle", "\U0001F50A", "Sound effects", lambda: self.cfg["sound"],
                 self.flip("sound", lambda: setattr(self.player, "enabled", self.cfg["sound"]))),
                ("sub", "\U0001F6B6", "Ground", page_ground),
                ("toggle", "\U0001F680", "Start with Windows", winutil.get_autostart,
                 lambda: self.set_autostart(not winutil.get_autostart())),
                ("item", "\u270F\uFE0F", "Edit my phrases...", self.edit_phrases),
                ("item", "\U0001F3AF", "Bring me back to the middle", self.recenter)]

        return [
            ("title", self.menu_title, "Your desktop buddy"),
            ("item", "\U0001F4AC", "Say something", d(self.b_say, "say")),
            ("item", "\U0001F602", "Tell a joke", d(self.b_joke, "joke")),
            ("sub", "\U0001F3AD", "Do something", page_acts),
            ("sub", "\U0001F642", "Mood", page_moods),
            ("item", "\U0001F389", "Cheer me on!", d(self.b_cheer, "cheer")),
            ("sub", "\U0001F455", "Outfit", page_outfits),
            ("sep",),
            ("sub", "\U0001F345", "Pomodoro", page_pomo),
            ("item", "\u23F1\uFE0F", "Timer...", self.ask_timer),
            *self.timer_entries(),
            ("item", "\U0001F326\uFE0F", "Weather", self.fetch_weather),
            ("sub", "\U0001F5BC\uFE0F", "Wallpaper", page_wall),
            ("sep",),
            ("sub", "\u2699\uFE0F", "Settings", page_settings),
            ("quit", "\u23FB", "Quit", self.quit),
        ]

    # ------------------------------------------------------------- settings
    def default_autostart(self):
        """First run: start with Windows by default (can be switched off in the menu)."""
        if self.cfg["autostart_init"]:
            return
        self.cfg["autostart_init"] = True
        save_settings(self.cfg)
        def work():
            try:
                winutil.set_autostart(True)
            except Exception:
                log("autostart error: " + traceback.format_exc())
        threading.Thread(target=work, daemon=True).start()

    def change_outfit(self, name):
        if self.air or self.dragging or self.hidden:
            self.manual_pick = self.rain_mode
            self.outfit_override = None
            self.load_outfit(name)
            save_settings(self.cfg)
            return

        def apply():
            self.manual_pick = self.rain_mode          # a hand-picked outfit beats the automatic rain jacket
            self.outfit_override = None
            self.load_outfit(name)
            save_settings(self.cfg)
        self.start(self.b_swap(apply), "swap")

    def set_size(self, name):
        self.cfg["size"] = name
        save_settings(self.cfg)
        foot_y = self.py + self.FOOT
        cx = self.px + self.HW
        self.build_window()
        self.px = cx - self.HW
        self.py = foot_y - self.FOOT
        self.draw_bubble()
        self.draw_status()

    def set_ground(self, which):
        self.cfg["ground"] = which
        save_settings(self.cfg)
        if self.surface is None:
            self.air = True
            self.vy = 0
            self.interrupt(keep_air=True)

    def set_autostart(self, on):
        self.say(phrases.pick("login") if on else "Mesh hafta7 ma3 el Windows.", 3)

        def work():
            try:
                winutil.set_autostart(on)
            except Exception:
                log("autostart error: " + traceback.format_exc())
        threading.Thread(target=work, daemon=True).start()

    def edit_phrases(self):
        load_phrases()
        try:
            winutil.open_file(PHRASES_FILE)
        except Exception:
            messagebox.showinfo(self.menu_title, "Edit this file:\n%s" % PHRASES_FILE)
        self.say("3adel, e3mel save, w ana ha-load tany lama a3ed a-start.", 4)

    def recenter(self):
        self.interrupt()
        self.surface = None
        self.px = (self.wa[0] + self.wa[2]) / 2 - self.HW
        self.py = self.floor_y() - self.FOOT - 120 * self.k
        self.vx = self.vy = 0
        self.air = True

    def quit(self):
        """Vanish at once: hide every window, save, then end the process (nothing waits for threads or sockets)."""
        try:
            self.root.withdraw()
            if self.popup is not None:
                self.popup.close(animate=False)
            if self.fly_win is not None:
                self.fly_win.withdraw()
            self.root.update_idletasks()
        except Exception:
            pass
        try:
            save_settings(self.cfg)
        finally:
            log("quit from menu: exiting now")
            os._exit(0)                      # exit code 0 = "you chose Quit" for the supervisor

    # ---------------------------------------------------- pomodoro / timers
    def start_pomodoro(self, work, brk):
        self.timer = None
        self.pomo = {"paused": None, "work": work * 60, "brk": brk * 60, "phase": "work", "end": time.time() + work * 60, "n": 1}
        self.player.play("coin")
        self.queue_event(lambda: self.b_reminder(phrases.pick("pomo_start", 1, work),
                                                 "wave", "coin"))

    def ask_timer(self):
        """Open the styled timer picker next to the mouse."""
        if self.picker is None:
            self.picker = timer_ui.TimerPicker(self.root, self.dpi, self.wa)
        self.picker.wa = self.wa
        if self.popup is not None:
            self.popup.close(animate=False)
        x, y = self.root.winfo_pointerxy()
        self.picker.show(x + 10, y, self.start_timer)

    def start_timer(self, mins, label=""):
        self.pomo = None
        self.timer = {"end": time.time() + mins * 60, "label": label, "paused": None}
        self.say(("%s (%s, %d de2ee2a)" % (phrases.pick("timer_start"), label, round(mins))) if label
                 else "%s %d de2ee2a." % (phrases.pick("timer_start"), round(mins)), 3.5)

    def running(self):
        return bool(self.timer or self.pomo)

    def cancel_timers(self, quiet=False):
        had = self.running()
        self.pomo = None
        self.timer = None
        self.status_text = ""
        self.draw_status()
        if had and not quiet:
            self.say(phrases.pick("timer_cancel"), 2.5)

    stop_timers = cancel_timers

    def paused(self):
        t = self.timer or self.pomo
        return bool(t and t.get("paused") is not None)

    def toggle_pause(self, want=None):
        t = self.timer or self.pomo
        if not t:
            return
        if t.get("paused") is None and want in (None, True):
            t["paused"] = max(1, t["end"] - time.time())
            self.say(phrases.pick("timer_pause"), 2.2)
        elif t.get("paused") is not None and want in (None, False):
            t["end"] = time.time() + t["paused"]
            t["paused"] = None
            self.say(phrases.pick("timer_resume"), 2.2)

    def on_status_pill(self, x, y):
        try:
            if not self.status_items:
                return False
            x0, y0, x1, y1 = self.canvas.bbox(self.status_items[0])
            return x0 - 4 <= x <= x1 + 4 and y0 - 4 <= y <= y1 + 4
        except tk.TclError:
            return False

    def timer_entries(self):
        """Pause / cancel items, shown only while a timer or pomodoro is running."""
        if not self.running():
            return []
        out = [("item", "\u25B6\uFE0F" if self.paused() else "\u23F8\uFE0F",
                "Resume" if self.paused() else "Pause", self.toggle_pause)]
        if self.timer:
            out.append(("item", "\u274C", "Cancel timer", self.cancel_timers))
        if self.pomo:
            out.append(("item", "\u23F9\uFE0F", "Stop Pomodoro", self.cancel_timers))
        return out

    def status_click_menu(self, x, y):
        paused = self.paused()
        ent = [("item", "\u25B6\uFE0F" if paused else "\u23F8\uFE0F", "Resume" if paused else "Pause", self.toggle_pause),
               ("item", "\u23F9\uFE0F", "Stop Pomodoro" if self.pomo else "Cancel timer", self.cancel_timers)]
        if self.popup is None:
            self.popup = menu_ui.PopupMenu(self.root, self.dpi, self.wa)
        self.popup.wa = self.wa
        self.popup.show(x, y, "Pomodoro" if self.pomo else "Timer", ent)

    def check_app_awareness(self):
        """Now and then comment on the program Omar is using. Local only: reads the process name, never titles."""
        if not self.cfg.get("app_react", True):
            self.fg_exe = None
            return
        info = winutil.foreground_info()
        if not info:
            return
        exe, path, full = info
        if exe != getattr(self, "fg_exe", None):
            self.fg_exe, self.fg_since = exe, self.now
            return
        if full or app_react.looks_like_game(exe, path):
            self.react_block_until = self.now + 600       # never during fullscreen or games
            return
        if (self.now - self.fg_since < 25 or self.now < getattr(self, "react_block_until", 0)
                or self.now < self.next_app_react):
            return
        if (self.dragging or self.air or self.task is not None or self.pending or self.popup_open()
                or self.focus_mode() or self.bubble_until > self.now or self.now - self.last_interact < 20):
            return
        seen = self.app_seen
        if self.now < seen.get(exe, 0):
            return
        text = app_react.pick(exe, generic_ok=random.random() < 0.15)
        if not text:
            return
        seen[exe] = self.now + 3600                        # same app: at most once an hour
        self.next_app_react = self.now + random.uniform(900, 1500)   # any app: every 15-25 min at most
        self.queue_event(lambda t=text: self.b_say(t))

    def update_second(self):
        now = self.now
        try:
            self.check_app_awareness()
        except Exception:
            log("app awareness error: " + traceback.format_exc())
        self.maybe_gust()
        # status pill
        txt = ""
        for tt in (self.pomo, self.timer):
            if tt and tt.get("paused") is not None:
                tt["end"] = now + tt["paused"]          # frozen: the end keeps sliding away
        if self.pomo:
            left = int(self.pomo["end"] - now)
            if left <= 0:
                if self.pomo["phase"] == "work":
                    n = self.pomo["n"]
                    self.pomo.update(phase="break", end=now + self.pomo["brk"])
                    self.queue_event(lambda: self.b_mood("excited", 3.2, phrases.pick("pomo_work_end", n, self.pomo["brk"] // 60)))
                else:
                    self.pomo.update(phase="work", end=now + self.pomo["work"], n=self.pomo["n"] + 1)
                    self.queue_event(lambda: self.b_reminder(phrases.pick("pomo_break_end", self.pomo["n"]),
                                                             "wave", "alarm"))
                left = int(self.pomo["end"] - now)
            txt = "%s %02d:%02d" % ("FOCUS" if self.pomo["phase"] == "work" else "BREAK", left // 60, left % 60)
            if self.pomo.get("paused") is not None:
                txt = "PAUSED " + txt
        elif self.timer:
            left = int(self.timer["end"] - now)
            if left <= 0:
                lab = self.timer.get("label") or ""
                self.timer = None
                self.queue_event(lambda: self.b_reminder(phrases.pick("timer_done") + (" (%s)" % lab if lab else ""), "cheer", "alarm"))
            else:
                lab = (self.timer.get("label") or "TIMER").upper()
                txt = "%s %02d:%02d" % (lab[:14], left // 60, left % 60)
                if self.timer.get("paused") is not None:
                    txt = "PAUSED " + txt
        if txt != self.status_text:
            self.status_text = txt
            self.draw_status()
            if self.bubble_text:
                self.draw_bubble()
        # reminders
        if self.cfg["reminders"]:
            if now >= self.next_water:
                self.next_water = now + self.cfg["water_min"] * 60
                if not self.focus_mode():
                    self.queue_event(lambda: self.b_reminder(phrases.pick("water"), "wave", "coin"))
            if now >= self.next_break:
                self.next_break = now + self.cfg["break_min"] * 60
                self.queue_event(lambda: self.b_reminder(phrases.pick("break"), "yawn", "coin"))
        # ignored for a while: bored, then sad, then crying a little
        ign = now - self.last_interact
        if not self.focus_mode() and not self.air and not self.dragging:
            if ign > 420 and self.mood_stage < 1:
                self.mood_stage = 1
                self.queue_event(lambda: self.b_mood("bored", 4.0))
            elif ign > 1200 and self.mood_stage < 2:
                self.mood_stage = 2
                self.queue_event(lambda: self.b_mood("sad", 4.5))
            elif ign > 2400 and self.mood_stage < 3:
                self.mood_stage = 3
                self.queue_event(lambda: self.b_mood("cry", 4.5))
        # morning coffee
        h = self.hour()
        today = datetime.date.today().isoformat()
        if 5 <= h < 11 and self.cfg["last_coffee"] != today and not self.focus_mode() and now > self.next_top - 1:
            self.cfg["last_coffee"] = today
            save_settings(self.cfg)
            self.queue_event(self.b_coffee)
        # wallpaper
        if self.cfg["wallpaper_auto"] and now >= self.next_wallpaper:
            self.next_wallpaper = now + 60
            self.apply_wallpaper()
        # keep on top
        if now >= self.next_top:
            self.next_top = now + 3
            if self.popup is not None and self.popup.is_open():
                return                                      # never cover or steal focus from the open menu
            if winutil.is_topmost(self.root):
                return                                      # still on top: do NOT re-raise (it would cover other menus)
            try:
                self.root.attributes("-topmost", True)
                self.root.lift()
            except tk.TclError:
                pass

    def queue_event(self, factory):
        self.pending.append(factory)

    # ------------------------------------------------------- local control API
    def actions(self):
        return {"wave": self.b_wave, "jump": lambda: self.b_jump(), "dance": self.b_dance, "guitar": self.b_guitar,
                "pushup": self.b_pushup, "kick": self.b_kick, "phone": self.b_phone, "coffee": self.b_coffee,
                "tea": self.b_tea_break,
                "yawn": self.b_yawn, "sleep": self.b_sleep, "love": self.b_love, "cheer": self.b_cheer,
                "climb": self.b_climb, "peek": self.b_peek, "leap": self.b_leap, "tram": lambda: self.b_ride_tram(True), "joke": self.b_joke, "say": self.b_say,
                **{m: (lambda m=m: self.b_mood(m, 3.5)) for m in MOOD_ANIMS}}

    def status(self):
        p = self.pomo
        return {"ok": True, "app": "OmarBuddy", "pid": os.getpid(), "port": CONTROL_PORT, "visible": not self.hidden,
                "outfit": self.cfg["outfit"], "outfits": self.outfits, "size": "Small",
                "muted": not self.cfg["sound"], "rain_mode": self.rain_mode,
                "umbrella": self.umb_held, "wind_kmh": round(self.wind),
                "anim": self.anim,
                "pomodoro": ({"phase": p["phase"], "left_s": max(0, int(p["end"] - time.time())), "n": p["n"]} if p else None),
                "timer_left_s": (max(0, int(self.timer["end"] - time.time())) if self.timer else None),
                "timer_label": (self.timer.get("label") if self.timer else None), "timer_paused": self.paused(),
                "follow": bool(self.cfg["follow"]), "windows": bool(self.cfg["windows"]), "talk": bool(self.cfg["talk"]),
                "reminders": bool(self.cfg["reminders"]), "music": bool(self.cfg["music"]),
                "music_playing": bool(self.music.playing), "ground": self.cfg["ground"],
                "wallpaper_auto": bool(self.cfg["wallpaper_auto"]), "autostart": winutil.get_autostart(),
                "actions": sorted(self.actions())}

    COMMANDS = ("show", "hide", "toggle", "quit", "start", "outfit", "mute", "pomodoro", "timer", "say",
                "do", "follow", "windows", "talk", "reminders", "music", "ground", "wallpaper", "wallpaper_auto", "weather",
                "recenter", "autostart")

    def validate_cmd(self, d):
        c, v = d.get("cmd"), d.get("value")
        if c not in self.COMMANDS:
            return "unknown cmd %r (known: %s)" % (c, ", ".join(self.COMMANDS))
        if c == "outfit" and v not in self.outfits and v not in ("next", "prev"):
            return "outfit must be one of %s or next/prev" % self.outfits
        if c == "do" and v not in self.actions():
            return "do value must be one of %s" % sorted(self.actions())
        if c == "ground" and v not in ("taskbar", "wallpaper"):
            return "ground: taskbar | wallpaper"
        if c == "pomodoro" and str(v) not in ("25/5", "50/10", "stop", "pause", "resume") and not (isinstance(v, dict) and "work" in v):
            return 'pomodoro value: "25/5" | "50/10" | "stop" | "pause" | "resume" | {"work": min, "break": min}'
        if c == "timer" and v is not None and str(v).lower() not in ("stop", "cancel", "pause", "resume"):
            try:
                mv = v.get("minutes") if isinstance(v, dict) else v
                if not 0 <= float(mv) <= 600:
                    raise ValueError
            except (TypeError, ValueError, AttributeError):
                return 'timer value: minutes (1-600), {"minutes": n, "label": "text"}, 0/"stop" to cancel, "pause" or "resume"'
        if c == "say" and not str(v or "").strip():
            return "say needs a text value"
        return None

    def set_bool(self, key, v, after=None):
        cur = bool(self.cfg[key])
        new = (not cur) if v in (None, "toggle") else (v if isinstance(v, bool) else str(v).lower() in ("1", "true", "on", "yes"))
        if new != cur:
            self.cfg[key] = new
            if after:
                after()
            save_settings(self.cfg)

    def run_cmd(self, d):
        c, v = d["cmd"], d.get("value")
        if c in ("show", "start") or (c == "toggle" and self.hidden):
            if self.hidden:
                self.hidden = False
                self.root.deiconify()
                self.root.attributes("-topmost", True)
                self.geom = None
                self.say(phrases.pick("welcome_back"), 3)
        elif c in ("hide",) or c == "toggle":
            self.hidden = True
            self.root.withdraw()
        elif c == "quit":
            self.quit()
        elif c == "outfit":
            if v in ("next", "prev"):
                i = self.outfits.index(self.cfg["outfit"]) if self.cfg["outfit"] in self.outfits else 0
                v = self.outfits[(i + (1 if v == "next" else -1)) % len(self.outfits)]
            self.change_outfit(v)
        elif c == "mute":
            muted = (not self.cfg["sound"]) if v in (None, "toggle") else (v if isinstance(v, bool) else str(v).lower() in ("1", "true", "on", "yes"))
            self.cfg["sound"] = not muted
            self.player.enabled = self.cfg["sound"]
            save_settings(self.cfg)
        elif c == "pomodoro":
            if str(v) == "stop":
                self.cancel_timers()
            elif str(v) in ("pause", "resume"):
                self.toggle_pause(str(v) == "pause")
            elif isinstance(v, dict):
                self.start_pomodoro(int(v["work"]), int(v.get("break", 5)))
            else:
                w, b = str(v).split("/")
                self.start_pomodoro(int(w), int(b))
        elif c == "timer":
            sv = str(v).lower() if v is not None else "0"
            if sv in ("stop", "cancel"):
                self.cancel_timers()
            elif sv in ("pause", "resume"):
                self.toggle_pause(sv == "pause")
            else:
                lab = ""
                if isinstance(v, dict):
                    lab, v = str(v.get("label") or "")[:40], v.get("minutes")
                mins = float(v or 0)
                if mins <= 0:
                    self.cancel_timers()
                else:
                    self.start_timer(mins, lab)
        elif c == "say":
            self.say(str(v)[:170], 6)
        elif c == "do":
            if not (self.air or self.dragging):
                self.wake_flag = True
                f = self.actions()[v]
                self.start(f(), v)
        elif c == "follow":
            self.set_bool("follow", v, lambda: self.interrupt(keep_air=True))
        elif c == "windows":
            self.set_bool("windows", v, self.refresh_windows)
        elif c in ("talk", "reminders", "app_react", "tram_ride", "music"):
            self.set_bool(c, v)
        elif c == "ground":
            self.set_ground(v)
        elif c == "wallpaper":
            self.apply_wallpaper(force=True, say=True)
        elif c == "wallpaper_auto":
            self.set_bool("wallpaper_auto", v, self.wallpaper_toggled)
        elif c == "weather":
            self.fetch_weather()
        elif c == "recenter":
            self.recenter()
        elif c == "autostart":
            on = v if isinstance(v, bool) else str(v).lower() in ("1", "true", "on", "yes")
            self.set_autostart(on)

    def start_control_server(self):
        buddy = self

        class H(http.server.BaseHTTPRequestHandler):
            def log_message(self, *a):
                pass

            def _send(self, code, obj):
                body = json.dumps(obj).encode("utf-8")
                self.send_response(code)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Cache-Control", "no-store")
                self.end_headers()
                self.wfile.write(body)

            def do_GET(self):
                path = self.path.split("?")[0].rstrip("/")
                if path in ("", "/status"):
                    self._send(200, buddy.status())
                elif path == "/weather":
                    wx = dict(buddy.wx_cache) if buddy.wx_cache else {"ok": False, "error": "no weather yet"}
                    if "refresh=1" in self.path or not buddy.wx_cache or time.time() - buddy.wx_cache.get("time", 0) > 900:
                        buddy.start_wx_check()
                        wx["refreshing"] = True
                    if buddy.wx_cache:
                        wx["age_s"] = int(time.time() - buddy.wx_cache.get("time", 0))
                    self._send(200, wx)
                else:
                    self._send(404, {"ok": False, "error": "GET /status, GET /weather[?refresh=1], POST /cmd"})

            def do_POST(self):
                if self.path.split("?")[0].rstrip("/") != "/cmd":
                    return self._send(404, {"ok": False, "error": "POST /cmd"})
                try:
                    n = int(self.headers.get("Content-Length") or 0)
                    d = json.loads(self.rfile.read(n).decode("utf-8") or "{}")
                    if not isinstance(d, dict):
                        raise ValueError("body must be a JSON object")
                except Exception as ex:
                    return self._send(400, {"ok": False, "error": "bad JSON: %s" % ex})
                err = buddy.validate_cmd(d)
                if err:
                    return self._send(400, {"ok": False, "error": err})
                buddy.q.put(("cmd", d))
                self._send(200, {"ok": True, "cmd": d["cmd"]})

        try:
            srv = http.server.ThreadingHTTPServer(("127.0.0.1", CONTROL_PORT), H)
        except OSError as ex:
            log("control API not started: %r" % ex)
            return
        threading.Thread(target=srv.serve_forever, daemon=True).start()

    # ------------------------------------------------------- rain + umbrella
    def start_wx_check(self):
        threading.Thread(target=self._wx_thread, daemon=True).start()

    def _wx_thread(self):
        try:
            lat, lon = HOME                            # from character.json, never IP-guessed
            self.cfg.update(city=CITY_NAME, lat=lat, lon=lon)
            url = ("https://api.open-meteo.com/v1/forecast?latitude=%s&longitude=%s&current=weather_code,precipitation,"
                   "rain,wind_speed_10m,wind_gusts_10m,wind_direction_10m,temperature_2m&timezone=auto" % (lat, lon))
            with urllib.request.urlopen(url, timeout=8) as r:
                cur = json.loads(r.read().decode("utf-8"))["current"]
            rain = (int(cur.get("weather_code", 0)) in RAIN_CODES or float(cur.get("precipitation") or 0) >= 0.1
                    or float(cur.get("rain") or 0) >= 0.1)
            log("weather: code=%s precip=%s rain=%s wind=%s -> rain mode %s" % (
                cur.get("weather_code"), cur.get("precipitation"), cur.get("rain"), cur.get("wind_speed_10m"), rain))
            wind = max(float(cur.get("wind_speed_10m") or 0), float(cur.get("wind_gusts_10m") or 0) * 0.8)
            self.wx_cache = {"ok": True, "time": time.time(), "city": self.cfg.get("city") or "", "lat": lat, "lon": lon,
                             "weather_code": int(cur.get("weather_code", 0)), "desc": WMO.get(int(cur.get("weather_code", 0)), ""),
                             "temp_c": cur.get("temperature_2m"), "precipitation": cur.get("precipitation"),
                             "rain": rain, "wind_kmh": float(cur.get("wind_speed_10m") or 0),
                             "gust_kmh": float(cur.get("wind_gusts_10m") or 0),
                             "wind_dir": float(cur.get("wind_direction_10m") or 270), "source": "open-meteo"}
            self.q.put(("wx", {"rain": rain, "wind": wind, "dir": float(cur.get("wind_direction_10m") or 270)}))
        except Exception as ex:
            log("rain check error: %r" % ex)
            self.next_wx = self.now + 60

    def apply_wx(self, d):
        if self.wx_force is not None:
            d = self.wx_force
        self.wind, self.wind_dir = d["wind"], d["dir"]
        self.temp_comment()
        if d["rain"] and not self.rain_mode:
            self.rain_mode = True
            self.umb_held = True
            self.manual_pick = False

            def put_on():
                self.outfit_override = RAIN_OUTFIT if RAIN_OUTFIT in self.outfits else None
                self.reload_sheet()
            self.queue_event(lambda: self.b_swap(put_on, None))
            txt = phrases.pick("rain_start")
            if self.wind >= GUST_KMH:
                txt += " El reeh 2awya, hamsek kewayes..."
            self.queue_event(lambda t=txt: self.b_reminder(t, "talk", "coin"))
        elif not d["rain"] and self.rain_mode:
            self.rain_mode = False
            self.umb_held = False
            self.fly_end()

            self.manual_pick = False

            def take_off():
                self.outfit_override = None
                self.reload_sheet()
            self.queue_event(lambda: self.b_swap(take_off, None))
            self.queue_event(lambda: self.b_mood("happy", 3.0, phrases.pick("rain_end")))

    def temp_comment(self):
        """Now and then remark on heat, cold or a nice day (live temperature in your city)."""
        t = self.wx_cache.get("temp_c") if self.wx_cache else None
        if t is None or self.now < self.next_temp_say or self.wx_force is not None or self.rain_mode:
            return
        cat = "hot" if t >= 33 else "cold" if t <= 14 else ("weather_ok" if random.random() < 0.3 else None)
        if cat:
            self.next_temp_say = self.now + 5400
            self.queue_event(lambda c=cat: self.b_say(phrases.pick(c)))

    def idle_line(self):
        extra = [p for p in self.phrases if p not in phrases.BANK["idle"]]
        return phrases.pick_from("idle", phrases.BANK["idle"] + phrases._extra().get("idle", []) + extra[-8:])

    def force_weather(self, rain, wind):
        self.wx_force = {"rain": rain, "wind": wind, "dir": random.choice([90, 270])} if rain is not None else None
        if self.wx_force is None:
            c = self.wx_cache
            self.apply_wx({"rain": bool(c.get("rain")), "wind": c.get("wind_kmh", 0.0), "dir": c.get("wind_dir", 270.0)}
                          if c else {"rain": False, "wind": 0.0, "dir": 270.0})
            self.start_wx_check()
            self.say("Rege3na ll gaw el 7a2i2y.", 3)
            return
        self.next_gust = self.now + 6
        self.apply_wx(self.wx_force)

    def maybe_gust(self):
        """called once a second: strong wind can ambush the umbrella."""
        if not (self.umb_held and self.wind >= GUST_KMH) or self.now < self.next_gust:
            return
        if self.dragging or self.air or self.pending or self.task_name in ("gust", "fetch", "wet"):
            return
        self.next_gust = self.now + (random.uniform(10, 22) if self.wind >= 55 else random.uniform(20, 45))
        self.queue_event(self.b_gust)

    def b_gust(self):
        self.player.play("pop")
        self.set_anim("umb_gust")
        self.say(phrases.pick("wind"), 2.6)
        yield 1.7
        lose = min(0.92, max(0.0, (self.wind - 38) / 28.0))
        if random.random() >= lose:
            self.say(phrases.pick("wind_umbrella"), 2.8)
            self.set_anim("umb_idle")
            yield 1.0
            return
        self.set_anim("umb_grab")
        self.say("La la la la...", 1.5)
        yield 1.3
        self.umb_held = False
        self.set_anim("umb_oops")
        self.fly_start()
        self.player.play("dizzy")
        self.say("EL SHAMSIYA BTA3ETY!!", 3)
        yield 2.4
        self.set_anim("umb_oops", frame=1)
        yield 1.4
        self.set_anim("umb_wet")
        self.say("Ana ba-ta2ala3 mayya...", 3)
        while self.fly is not None and self.fly["phase"] != "landed" and self.rain_mode:
            self.set_anim("umb_wet")
            yield 0.5
        if self.fly is not None and self.rain_mode:
            yield from self.b_fetch_umbrella()

    def b_fetch_umbrella(self):
        st = self.fly
        if st is None:
            return
        self.say(phrases.pick("umbrella_caught"), 2.5)
        lo, hi = self.bounds()
        yield from self.walk_to(max(lo, min(hi, st["x"] - self.HW)), speed=130)
        self.set_anim("look")
        yield 0.7
        self.fly_end()
        if self.rain_mode:
            self.umb_held = True
            self.player.play("coin")
            self.say(phrases.pick("umbrella_caught"), 3)
            self.set_anim("umb_idle")
            yield 1.2
            self.umb_held = False
            yield from self.play_for("laugh", 1.6)
            self.umb_held = True

    def b_wet(self):
        self.set_anim("umb_wet")
        yield random.uniform(2, 3.5)

    # --- the runaway umbrella lives in its own small transparent window
    def fly_start(self):
        if self.umb_sheet is None:
            return
        fs = self.meta["umbrella"]["frame"]
        u = self.SH / 280.0
        x = self.px + self.HW + 18 * u
        y = self.py + 70 * u
        wdir = 1 if math.sin(math.radians(self.wind_dir + 180)) > 0 else -1
        spd = (160 + 4.0 * min(self.wind, 80)) * self.k
        self.fly = {"x": x, "y": y, "vx": wdir * spd, "vy": -330 * self.k, "t": 0.0, "wdir": wdir, "phase": "up",
                    "wait": 0.0, "fs": fs}
        if self.fly_win is None:
            w = tk.Toplevel(self.root)
            w.overrideredirect(True)
            w.configure(bg=KEY)
            w.attributes("-topmost", True)
            try:
                w.attributes("-transparentcolor", KEY)
            except tk.TclError:
                pass
            cv = tk.Canvas(w, width=fs, height=fs, bg=KEY, highlightthickness=0, bd=0)
            cv.pack()
            self.fly_win, self.fly_cv = w, cv
            self.fly_item = cv.create_image(0, 0, anchor="nw")
        else:
            self.fly_win.deiconify()
        self.fly_draw()

    def fly_end(self):
        self.fly = None
        if self.fly_win is not None:
            self.fly_win.withdraw()

    def umb_image(self, row, idx):
        key = (row, idx)
        img = self.umb_cache.get(key)
        if img is None:
            img = sprites.cut_umbrella(tk, self.umb_sheet, self.meta, row, idx)
            self.umb_cache[key] = img
        return img

    def fly_draw(self, frame=None):
        st = self.fly
        if st is None or self.fly_win is None:
            return
        fs = st["fs"]
        if frame is None:
            n = self.meta["umbrella"]["cols"]
            idx = int(st["t"] * (9 if st["phase"] == "up" else 4)) % n
            row = 1 if (st["phase"] == "up" and int(st["t"] * 3) % 2 == 0) else 0
            frame = (row, idx)
        self.fly_cv.itemconfig(self.fly_item, image=self.umb_image(*frame))
        self.fly_win.geometry("%dx%d%+d%+d" % (fs, fs, int(st["x"] - fs / 2), int(st["y"] - fs / 2)))

    def fly_tick(self, dt):
        st = self.fly
        if st is None:
            return
        st["t"] += dt
        wa = self.wa
        fs = st["fs"]
        ph = st["phase"]
        if ph == "up":
            st["x"] += st["vx"] * dt
            st["y"] += st["vy"] * dt
            st["vy"] += 70 * self.k * dt
            gone = st["x"] < wa[0] - fs or st["x"] > wa[2] + fs or st["y"] < wa[1] - fs
            if gone or st["t"] > 7:
                st["phase"], st["wait"] = "away", random.uniform(7, 13)
                self.fly_win.withdraw()
            else:
                self.fly_draw()
        elif ph == "away":
            st["wait"] -= dt
            if st["wait"] <= 0:
                st.update(phase="down", t=0.0, x=random.uniform(wa[0] + fs, wa[2] - fs), y=wa[1] - fs,
                          vy=40 * self.k, vx=st["wdir"] * 50 * self.k)
                self.fly_win.deiconify()
                self.fly_draw()
        elif ph == "down":
            st["vy"] = min(st["vy"] + 260 * self.k * dt, 170 * self.k)
            st["x"] += (st["vx"] + 40 * self.k * math.sin(st["t"] * 2.3)) * dt
            st["y"] += st["vy"] * dt
            ground = self.floor_y() - fs * 0.22
            if st["y"] >= ground:
                st.update(phase="landed", y=ground)
                self.fly_draw(frame=(0, 3))
                self.player.play("land")
            else:
                self.fly_draw()
        elif ph == "landed":
            self.fly_draw(frame=(0, 3))

    # -------------------------------------------------------------- weather
    def fetch_weather(self):
        self.say("Ba-shoof el sama...", 3)
        threading.Thread(target=self._weather_thread, daemon=True).start()

    def _weather_thread(self):
        try:
            url = ("https://api.open-meteo.com/v1/forecast?latitude=%s&longitude=%s"
                   "&current=temperature_2m,weather_code,wind_speed_10m&timezone=auto" % HOME)
            with urllib.request.urlopen(url, timeout=8) as r:
                cur = json.loads(r.read().decode("utf-8"))["current"]
            desc = WMO.get(int(cur["weather_code"]), "El gaw mesh ma3rof")
            city = CITY_NAME
            self.q.put(("weather", "%s: %d daraga, %s. El reeh %d km/s." % (city, round(cur["temperature_2m"]), desc,
                                                                  round(cur["wind_speed_10m"]))))
        except Exception as ex:
            log("weather error: %r" % ex)
            self.q.put(("weather", "Mesh 3aref aeool el gaw delwa2ty. El net sha8al?"))

    def poll_queue(self):
        try:
            while True:
                kind, text = self.q.get_nowait()
                if kind == "weather":
                    self.queue_event(lambda t=text: self.b_reminder(t, "talk", "coin"))
                elif kind == "wx":
                    self.apply_wx(text)
                elif kind == "cmd":
                    try:
                        self.run_cmd(text)
                    except Exception:
                        log("cmd error: " + traceback.format_exc())
        except queue.Empty:
            pass

    # ------------------------------------------------------------ wallpaper
    def wallpaper_toggled(self):
        if self.cfg["wallpaper_auto"]:
            if not self.cfg["wp_original"]:
                self.cfg["wp_original"] = winutil.get_wallpaper()
                save_settings(self.cfg)
            self.cfg["wp_last"] = 0
            self.apply_wallpaper(say=True)
        else:
            self.say("Khalas mesh ha8ayar el wallpaper.", 2.5)

    def find_wallpaper(self, n):
        files = glob.glob(os.path.join(self.cfg["wallpaper_dir"], "**", "wp_%02d_*.png" % n), recursive=True)
        if not files:
            return None
        sw = str(self.screen_w)

        def score(p):
            parent = os.path.basename(os.path.dirname(p))
            return (0 if sw in parent else 1, p)
        return sorted(files, key=score)[0]

    def apply_wallpaper(self, force=False, say=False):
        n = WALLPAPER_BY_HOUR[self.hour()]
        if n == self.cfg["wp_last"] and not force:
            return
        path = self.find_wallpaper(n)
        if not path:
            if say:
                self.say("Ma la2etsh wallpapers fi %s" % self.cfg["wallpaper_dir"], 5)
            return
        if winutil.set_wallpaper(path):
            self.cfg["wp_last"] = n
            save_settings(self.cfg)
            if say:
                self.say("Wallpaper gedeed lel wa2t da!", 3)
        elif say:
            self.say("Ma3raftsh a8ayar el wallpaper.", 3)

    def restore_wallpaper(self):
        old = self.cfg.get("wp_original")
        self.cfg["wallpaper_auto"] = False
        if old and os.path.exists(old) and winutil.set_wallpaper(old):
            self.say("Wallpaper el adeem rege3.", 3)
        else:
            self.say("Mesh 3andi el wallpaper el adeem.", 3)
        save_settings(self.cfg)

    # -------------------------------------------------------------- physics
    def surfaces(self):
        out = [{"y": self.floor_y(), "hwnd": None, "l": -1e9, "r": 1e9}]
        for w in self.wins:
            for a, b in w.get("segs", [(w["l"], w["r"])]):
                out.append({"y": w["t"], "hwnd": w["hwnd"], "l": a, "r": b, "wl": w["l"]})
        return out

    def physics(self, dt):
        g = 2400 * self.k
        old_foot = self.py + self.FOOT
        self.vy += g * dt
        self.px += self.vx * dt
        self.py += self.vy * dt
        new_foot = self.py + self.FOOT
        cx = self.px + self.HW
        # screen sides
        if cx < self.wa[0]:
            self.px = self.wa[0] - self.HW
            self.vx = abs(self.vx) * 0.5
        elif cx > self.wa[2]:
            self.px = self.wa[2] - self.HW
            self.vx = -abs(self.vx) * 0.5
        if self.py < self.wa[1] - self.S:                    # ceiling
            self.py = self.wa[1] - self.S
            self.vy = abs(self.vy) * 0.3
        best = None
        if self.vy > 0:
            for s in self.surfaces():
                y = s["y"]
                if s["hwnd"] is None:
                    hit = new_foot >= y
                else:
                    hit = old_foot <= y + 3 and new_foot >= y and s["l"] + self.S * 0.2 <= cx <= s["r"] - self.S * 0.2
                if hit and (best is None or y < best["y"]):
                    best = s
        if best:
            self.land(best)
        else:
            self.set_anim("fall" if self.vy > 0 else "jump", frame=None if self.vy > 0 else 1)
            if self.vy <= 0:
                self.set_anim("jump", frame=1)

    def land(self, surf):
        self.py = surf["y"] - self.FOOT
        impact = self.vy
        if impact > 520 * self.k and self.bounces < 2:
            self.vy = -impact * 0.38
            self.vx *= 0.7
            self.bounces += 1
            self.player.play("bounce")
            return
        self.air = False
        self.vx = self.vy = 0
        self.bounces = 0
        self.surface = surf["hwnd"]
        if self.surface is not None:
            self.surf_l = surf.get("wl", surf["l"])
        self.player.play("land")
        self.start(self.b_land(), "land")

    # ----------------------------------------------------------------- tick
    def tick(self):
        t = time.time()
        self.dt = max(0.001, min(0.1, t - self.last))
        self.last = t
        self.now = t
        try:
            self.update()
        except Exception:
            log("update error: " + traceback.format_exc())
        try:
            self.root.after(TICK_MS, self.tick)
        except tk.TclError:
            pass

    def update(self):
        now, dt = self.now, self.dt
        if now >= self.next_win_refresh:
            self.next_win_refresh = now + 0.5
            self.wa = winutil.work_area(self.root)
            self.refresh_windows()
        if now >= self.next_second:
            self.next_second = now + 1.0
            self.update_second()
        if now >= self.next_wx:
            self.next_wx = now + 600
            self.start_wx_check()
        self.fly_tick(dt)
        self.poll_queue()
        self.music_tick(dt)
        if self.bubble_text and now >= self.bubble_until:
            self.clear_bubble()

        if self.dragging:
            self.set_anim("drag")
        elif self.air:
            self.physics(dt)
        else:
            self.follow_surface()
            if not self.air:
                if self.pending and self.task_name not in ("land", "swap"):
                    self.start(self.pending.pop(0)(), "event")
                self.run_task()
                if self.task is None and not self.air and now >= self.idle_until:
                    gen, name = self.pick_behavior()
                    self.start(gen, name)
        if self.anim in ("poof_in", "poof_out") and self.task_name != "swap":
            self.set_anim("idle")                           # safety net against a stuck cloud frame
        self.clamp_screen()
        self.advance(dt)
        self.render()

    def music_tick(self, dt):
        """Beat hops, and a little dance when music starts.  Reads only the loudness meter, nothing is recorded."""
        on = self.music_on()
        if on and self.music.take_beat() and not self.air and not self.dragging and not self.hidden:
            self.bob = 1.0
        else:
            self.bob = max(0.0, self.bob - dt * 6.5)
        if on and not self.music_was and not self.focus_mode() and not self.hidden and self.now >= self.music_start_ok:
            self.pending.append(self.b_music_start)
        elif on and self.now >= self.next_groove and self.task_name in ("idle", "walk", "sit") \
                and not self.pending and not self.umb_held and not self.focus_mode():
            self.next_groove = self.now + 3.0               # joins in soon after the music has been going a while
            self.pending.append(self.b_groove)
        self.music_was = on

    def follow_surface(self):
        if self.surface is None or self.offground:
            return
        w = self.win_by_hwnd.get(self.surface)
        cx = self.px + self.HW
        if not w or not any(a <= cx <= b for a, b in w.get("segs", [(w["l"], w["r"])])):
            self.air = True
            self.vy = 0
            self.surface = None
            self.interrupt(keep_air=True)
            self.set_anim("fall")
            return
        self.px += w["l"] - self.surf_l
        self.surf_l = w["l"]
        self.py = w["t"] - self.FOOT

    def run(self):
        self.root.mainloop()


def single_instance():
    s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    try:
        s.bind(("127.0.0.1", 47831))
    except OSError:
        return None
    return s


def main():
    lock = single_instance()
    if lock is None:
        if "--quiet" not in sys.argv:
            try:
                r = tk.Tk()
                r.withdraw()
                messagebox.showinfo("Desktop Buddy", "Your buddy is already running on the desktop!")
            except Exception:
                pass
        sys.exit(2)                         # tells the supervisor not to start another one
    try:
        import tempfile
        with open(os.path.join(tempfile.gettempdir(), "omar_buddy_app.pid"), "w") as f:
            f.write(str(os.getpid()))
    except OSError:
        pass
    try:
        Buddy().run()
    except Exception:
        log("fatal: " + traceback.format_exc())
        raise
    sys.exit(0)                             # clean exit = you picked Quit


if __name__ == "__main__":
    main()
