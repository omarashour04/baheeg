"""music.py - lets the buddy notice music that is playing on this PC.

Privacy: this reads ONE number, the output loudness meter of the default speakers (the same
meter the Windows volume mixer draws).  No audio is captured, recorded, stored or sent anywhere.

    m = MusicWatcher(); m.start()
    m.playing   True while sound has been coming out of the speakers for a few seconds
    m.level     smoothed loudness 0..1
    m.take_beat()  True once per detected beat (call from the UI loop)
"""
import ctypes
import threading
import time
from ctypes import POINTER, byref, c_float, c_void_p, c_ulong, c_int, c_long, HRESULT

IS_WIN = hasattr(ctypes, "windll")

if IS_WIN:
    from ctypes import wintypes

    class GUID(ctypes.Structure):
        _fields_ = [("a", ctypes.c_ulong), ("b", ctypes.c_ushort), ("c", ctypes.c_ushort), ("d", ctypes.c_ubyte * 8)]

    def _guid(s):
        import uuid
        u = uuid.UUID(s)
        g = GUID()
        g.a, g.b, g.c = u.time_low, u.time_mid, u.time_hi_version
        for i, x in enumerate(u.bytes[8:]):
            g.d[i] = x
        return g

    CLSID_ENUM = _guid("BCDE0395-E52F-467C-8E3D-C4579291692E")
    IID_ENUM = _guid("A95664D2-9614-4F35-A746-DE8DB63617E6")
    IID_METER = _guid("C02216F6-8C67-4B5B-9D00-D008E73E0064")

    def _method(obj, index, restype, *argtypes):
        vtbl = ctypes.cast(obj, POINTER(POINTER(c_void_p))).contents
        proto = ctypes.WINFUNCTYPE(restype, c_void_p, *argtypes)
        return lambda *a: proto(vtbl[index])(obj, *a)

    def _release(obj):
        if obj:
            _method(obj, 2, c_ulong)()


def _open_meter():
    """Returns (meter_ptr, [pointers to release]) for the default playback device."""
    ole = ctypes.windll.ole32
    enum = c_void_p()
    hr = ole.CoCreateInstance(byref(CLSID_ENUM), None, 1 | 4, byref(IID_ENUM), byref(enum))
    if hr != 0:
        raise OSError("CoCreateInstance %x" % (hr & 0xffffffff))
    dev = c_void_p()
    hr = _method(enum, 4, c_long, c_int, c_int, POINTER(c_void_p))(0, 1, byref(dev))   # eRender, eMultimedia
    if hr != 0:
        _release(enum)
        raise OSError("no default playback device")
    meter = c_void_p()
    hr = _method(dev, 3, c_long, POINTER(GUID), c_ulong, c_void_p, POINTER(c_void_p))(
        byref(IID_METER), 23, None, byref(meter))                                       # CLSCTX_ALL
    if hr != 0:
        _release(dev)
        _release(enum)
        raise OSError("no meter")
    return meter, [dev, enum]


class BeatTracker:
    """Pure logic (testable): turns a stream of loudness samples into 'music on/off' and beats."""

    def __init__(self):
        self.avg = 0.0          # slow average loudness
        self.fast = 0.0
        self.level = 0.0
        self.on_since = None
        self.off_since = None
        self.playing = False
        self.last_beat = 0.0
        self.beats = 0

    def feed(self, peak, t):
        self.level += (peak - self.level) * 0.35
        self.fast += (peak - self.fast) * 0.6
        self.avg += (peak - self.avg) * 0.03
        loud = self.avg > 0.004 or peak > 0.01
        if loud:
            self.off_since = None
            if self.on_since is None:
                self.on_since = t
            if not self.playing and t - self.on_since > 1.5:
                self.playing = True
        else:
            self.on_since = None
            if self.off_since is None:
                self.off_since = t
            if self.playing and t - self.off_since > 6.0:
                self.playing = False
        beat = False
        if self.playing and peak > self.avg * 1.25 + 0.006 and self.fast > self.avg * 1.15 \
                and t - self.last_beat > 0.28:
            self.last_beat = t
            self.beats += 1
            beat = True
        return beat


class MusicWatcher:
    def __init__(self):
        self.t = BeatTracker()
        self._beat = False
        self._lock = threading.Lock()
        self._stop = False
        self.ok = False
        self.error = ""

    @property
    def playing(self):
        return self.t.playing

    @property
    def level(self):
        return self.t.level

    def take_beat(self):
        with self._lock:
            b, self._beat = self._beat, False
        return b

    def start(self):
        if not IS_WIN:
            return
        threading.Thread(target=self._run, daemon=True, name="music-meter").start()

    def stop(self):
        self._stop = True

    def _run(self):
        ctypes.windll.ole32.CoInitializeEx(None, 0)
        meter, owned, opened = None, [], 0.0
        peak = c_float()
        fails = 0
        while not self._stop:
            now = time.time()
            try:
                if meter is None or now - opened > 15:       # follow a changed default output device
                    for p in [meter] + owned:
                        _release(p)
                    meter, owned = _open_meter()
                    opened = now
                    self.ok = True
                hr = _method(meter, 3, c_long, POINTER(c_float))(byref(peak))
                if hr != 0:
                    raise OSError("peak %x" % (hr & 0xffffffff))
                fails = 0
                if self.t.feed(peak.value, now):
                    with self._lock:
                        self._beat = True
            except Exception as e:
                self.ok = False
                self.error = repr(e)
                meter, owned = None, []
                fails += 1
                time.sleep(min(10, 1 + fails))
                continue
            time.sleep(0.03)
