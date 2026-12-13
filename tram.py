"""Live tram feed from the wallpaper runner (local endpoint only).

Expected JSON (all x values are screen pixels, left to right; adjust `normalise` if the real API differs):
  {"present": true, "phase": "approaching|stopped|doors_open|doors_closing|departing",
   "x": <front of tram>, "door_x": <centre of the nearest door>, "stop_x": <platform centre>,
   "vx": <px/s, signed>, "stop_id": <int, increments for every new tram>, "door_open": 0..1, floor_y, tram_left, tram_right}
"""
import json
import threading
import time
import urllib.request

DEFAULT_URL = "http://127.0.0.1:47833/tram"      # served by the live wallpaper runner
LOG = None            # set by app.py: LOG(text) writes to buddy.log
PHASES = ("approaching", "stopped", "doors_open", "doors_closing", "departing", "idle")


class TramFeed:
    def __init__(self, url=DEFAULT_URL):
        self.url = url
        self.state = None
        self.t = 0.0
        self._busy = False
        self.seen = False

    def normalise(self, d):
        """Feed JSON -> state dict. Missing/None numbers fall back (a None door_x must not hide a real tram)."""
        if not isinstance(d, dict) or not d.get("present"):
            return None
        ph = str(d.get("phase", "")).lower()
        ph = {"stopping": "stopped", "arriving": "approaching", "leaving": "departing"}.get(ph, ph)
        if ph not in PHASES or ph == "idle":
            return None

        def num(*keys, default=None):
            for k in keys:
                v = d.get(k)
                if v is not None:
                    try:
                        return float(v)
                    except (TypeError, ValueError):
                        pass
            return default
        x = num("x", "door_x", "stop_x")
        door = num("door_x", "x", "stop_x")
        stop = num("stop_x", "door_x", "x")
        if door is None or stop is None or x is None:
            return None
        return {"phase": ph, "x": x, "door_x": door, "stop_x": stop, "vx": num("vx", default=0.0),
                "stop_id": d.get("stop_id"), "door_open": num("door_open", default=1.0 if ph == "doors_open" else 0.0),
                "floor_y": num("floor_y"), "tram_left": num("tram_left"), "tram_right": num("tram_right")}

    def _fetch(self):
        err = None
        try:
            with urllib.request.urlopen(self.url, timeout=0.6) as r:
                raw = json.loads(r.read().decode("utf-8"))
            self.state = self.normalise(raw)
            self.raw_present = bool(isinstance(raw, dict) and raw.get("present"))
        except Exception as e:
            self.state = None
            self.raw_present = False
            err = str(e)[:60]
        self.t = time.time()
        self._busy = False
        key = (self.state["phase"] if self.state else None, err)
        if key != getattr(self, "_last_key", object()):
            self._last_key = key
            if LOG:
                LOG("tram feed: %s%s" % ("phase=" + self.state["phase"] if self.state else "no tram",
                                          " error=" + err if err else ""))

    def poll_now(self):
        """Synchronous fetch (<=0.6 s) for the moment he is asked to ride; the UI waits at most that long."""
        if not self._busy:
            self._busy = True
            self._fetch()
        return self.state

    def poll(self, max_age=0.25):
        """Latest state (None = no tram); refreshes in a background thread so the UI never waits."""
        if time.time() - self.t > max_age and not self._busy:
            self._busy = True
            threading.Thread(target=self._fetch, daemon=True).start()
        return self.state if time.time() - self.t < 3 else None
