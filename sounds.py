"""sounds.py - tiny 8-bit sound effects, synthesised at start-up (no audio files needed)."""
import math
import os
import random
import struct
import sys
import tempfile
import wave

RATE = 22050

try:
    import winsound
except ImportError:          # not Windows: stay silent
    winsound = None


def _seg(f0, f1, dur, vol=0.45, duty=0.5, noise=False):
    n = int(RATE * dur)
    out = []
    phase = 0.0
    for i in range(n):
        t = i / max(1, n - 1)
        f = f0 + (f1 - f0) * t
        phase = (phase + f / RATE) % 1.0
        env = 1.0 - 0.6 * t
        if noise:
            s = random.uniform(-1, 1)
        else:
            s = 1.0 if phase < duty else -1.0
        out.append(s * vol * env)
    return out


def _rest(dur):
    return [0.0] * int(RATE * dur)


def _notes(seq, dur=0.09, vol=0.4, duty=0.5):
    out = []
    for f in seq:
        out += _rest(0.012) if f == 0 else _seg(f, f, dur, vol, duty)
    return out


C5, D5, E5, G5, A5, B5, C6, E6, G6 = 523, 587, 659, 784, 880, 988, 1047, 1319, 1568

SOUNDS = {
    "click":  lambda: _seg(660, 880, 0.05) + _seg(880, 880, 0.05),
    "pop":    lambda: _seg(500, 1100, 0.06, 0.35),
    "jump":   lambda: _seg(280, 900, 0.16, 0.4, duty=0.25),
    "land":   lambda: _seg(180, 60, 0.07, 0.5) + _seg(0, 0, 0.05, 0.3, noise=True),
    "bounce": lambda: _seg(420, 200, 0.08, 0.4, duty=0.25),
    "grab":   lambda: _seg(700, 500, 0.06, 0.35) + _seg(500, 700, 0.06, 0.35),
    "coin":   lambda: _seg(B5, B5, 0.07, 0.4) + _seg(E6, E6, 0.28, 0.4),
    "cheer":  lambda: _notes([C5, E5, G5, C6, 0, G5, C6], 0.09) + _seg(E6, E6, 0.3, 0.4),
    "alarm":  lambda: sum([_seg(A5, A5, 0.1, 0.4) + _rest(0.06) + _seg(A5, A5, 0.1, 0.4) + _rest(0.25) for _ in range(3)], []),
    "dizzy":  lambda: sum([_seg(300 + 40 * i, 340 + 40 * i, 0.07, 0.3, duty=0.25) for i in range(5)], []),
    "yawn":   lambda: _seg(500, 250, 0.5, 0.25, duty=0.25),
    "zzz":    lambda: _seg(330, 280, 0.2, 0.18, duty=0.25),
    "guitar": lambda: _notes([330, 392, 440, 392, 330, 294, 330], 0.11, 0.3, duty=0.125),
    "kick":   lambda: _seg(200, 80, 0.06, 0.5) + _seg(900, 300, 0.12, 0.3, duty=0.25),
    "hello":  lambda: _notes([G5, C6, E6], 0.08, 0.35),
    "bye":    lambda: _notes([E6, C6, G5, C5], 0.09, 0.35),
}


class Player:
    def __init__(self, enabled=True):
        self.enabled = enabled
        self.dir = None
        if winsound is None:
            return
        self.dir = tempfile.mkdtemp(prefix="omarbuddy_")
        for name, make in SOUNDS.items():
            self._write(os.path.join(self.dir, name + ".wav"), make())

    @staticmethod
    def _write(path, samples):
        with wave.open(path, "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(1)
            w.setframerate(RATE)
            w.writeframes(bytes(max(0, min(255, int(128 + 127 * s))) for s in samples))

    def play(self, name):
        if not self.enabled or winsound is None or not self.dir:
            return
        path = os.path.join(self.dir, name + ".wav")
        if os.path.exists(path):
            try:
                winsound.PlaySound(path, winsound.SND_FILENAME | winsound.SND_ASYNC)
            except RuntimeError:
                pass
