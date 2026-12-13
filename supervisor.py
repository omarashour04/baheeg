"""supervisor.py - keeps the buddy alive, always.

  pythonw supervisor.py            start (what run_buddy.bat and the login entry do); clears 'paused'
  pythonw supervisor.py --ensure   watchdog: start only if he is not running and you did not Quit
  python  supervisor.py --stop     quit him now and stay quit until the next login / run_buddy.bat
  python  supervisor.py --status   show whether he is running and whether auto-start is on
  python  supervisor.py --install | --uninstall    login start + 5-minute watchdog on / off

Menu -> Quit exits cleanly (exit code 0): the supervisor writes the paused flag and stops, so the
watchdog leaves him alone until the next login. Any other exit (crash, killed in Task Manager) is
restarted within seconds; if the supervisor itself is killed, the 5-minute watchdog brings him back.
"""
import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
TMP = tempfile.gettempdir()
PIDFILE = os.path.join(TMP, "omar_buddy.pid")
PAUSED = os.path.join(TMP, "omar_buddy.paused")
NOWIN = 0x08000000 if os.name == "nt" else 0
SLOG = os.path.join(HERE, "supervisor.log")
ERRLOG = os.path.join(HERE, "buddy_stderr.log")


def slog(msg):
    try:
        if os.path.exists(SLOG) and os.path.getsize(SLOG) > 200000:
            os.replace(SLOG, SLOG + ".old")
        with open(SLOG, "a", encoding="utf-8") as f:
            f.write("%s [%d] %s\n" % (time.strftime("%Y-%m-%d %H:%M:%S"), os.getpid(), msg))
    except OSError:
        pass


def child_env():
    """Anaconda's python needs its Library\\bin folders on PATH (Tk/Tcl DLLs); at login there is no conda shell."""
    env = dict(os.environ)
    if os.name == "nt":
        base = os.path.dirname(sys.executable)
        extra = [base, os.path.join(base, "Library", "bin"), os.path.join(base, "Library", "mingw-w64", "bin"),
                 os.path.join(base, "Library", "usr", "bin"), os.path.join(base, "Scripts"), os.path.join(base, "DLLs")]
        env["PATH"] = os.pathsep.join([p for p in extra if os.path.isdir(p)] + [env.get("PATH", "")])
    return env


def read_pid():
    try:
        with open(PIDFILE) as f:
            return int(f.read().strip())
    except (OSError, ValueError):
        return None


def pid_alive(pid):
    if not pid:
        return False
    if os.name == "nt":
        import ctypes
        k = ctypes.windll.kernel32
        h = k.OpenProcess(0x1000, False, pid)           # PROCESS_QUERY_LIMITED_INFORMATION
        if not h:
            return False
        code = ctypes.c_ulong()
        k.GetExitCodeProcess(h, ctypes.byref(code))
        k.CloseHandle(h)
        return code.value == 259                        # STILL_ACTIVE
    try:
        os.kill(pid, 0)
        return True
    except OSError:
        return False


def set_paused(on):
    try:
        if on:
            with open(PAUSED, "w") as f:
                f.write("1")
        elif os.path.exists(PAUSED):
            os.remove(PAUSED)
    except OSError:
        pass


def run(ensure=False):
    me = os.getpid()
    old = read_pid()
    if ensure and (os.path.exists(PAUSED) or (old and old != me and pid_alive(old))):
        return 0
    if not ensure:
        set_paused(False)
    if old and old != me and pid_alive(old):
        return 0                                        # already supervised
    with open(PIDFILE, "w") as f:
        f.write(str(me))
    slog("supervisor start ensure=%s python=%s" % (ensure, sys.executable))
    try:                                                 # lets run_buddy.bat / stop_buddy.bat find this exact Python fast
        exe = sys.executable
        console = os.path.join(os.path.dirname(exe), "python.exe")
        with open(os.path.join(HERE, "python_path.txt"), "w", encoding="utf-8") as f:
            f.write(exe + "\n" + (console if os.path.exists(console) else exe) + "\n")
    except OSError:
        pass

    def install():                                      # slow (schtasks): never block the buddy's start
        try:
            import winutil
            winutil.ensure_autostart()                  # login start + 5-min watchdog, unless switched off
            slog("autostart ensured")
        except Exception as e:
            slog("autostart failed: %r" % e)
    import threading
    threading.Thread(target=install, daemon=True).start()
    app = os.path.join(HERE, "app.py")
    quick = 0
    while True:
        started = time.time()
        try:
            with open(ERRLOG, "a", encoding="utf-8") as ef:
                ef.write("--- %s start\n" % time.strftime("%Y-%m-%d %H:%M:%S"))
                ef.flush()
                code = subprocess.call([sys.executable, app, "--quiet"], cwd=HERE, creationflags=NOWIN,
                                       env=child_env(), stdout=ef, stderr=ef, stdin=subprocess.DEVNULL)
        except OSError as e:
            slog("could not start app: %r" % e)
            code = 1
        slog("app exited code=%s after %.1fs" % (code, time.time() - started))
        if code == 0:                                   # you chose Quit
            set_paused(True)
            break
        if code == 2:                                   # a buddy is already up (orphan): keep watching him
            time.sleep(30)
            continue
        quick = quick + 1 if time.time() - started < 10 else 0
        time.sleep(3 if quick < 5 else 60)
    try:
        os.remove(PIDFILE)
    except OSError:
        pass
    return 0


def kill_pid(pid):
    if pid and pid != os.getpid() and pid_alive(pid):
        if os.name == "nt":
            subprocess.run(["taskkill", "/F", "/PID", str(pid)], capture_output=True, creationflags=NOWIN, timeout=5)
        else:
            try:
                os.kill(pid, 15)
            except OSError:
                pass


def stop():
    set_paused(True)                                     # first: the watchdog must not revive him
    try:                                                 # kill the visible app FIRST so he vanishes at once
        with open(os.path.join(TMP, "omar_buddy_app.pid")) as f:
            kill_pid(int(f.read().strip()))
    except (OSError, ValueError):
        pass
    kill_pid(read_pid())
    try:
        os.remove(PIDFILE)
    except OSError:
        pass


if __name__ == "__main__":
    a = sys.argv[1] if len(sys.argv) > 1 else ""
    if a == "--stop":
        stop()
        print("Buddy stopped. He stays away until the next login or run_buddy.bat.")
    elif a in ("--install", "--uninstall"):
        import winutil
        winutil.set_autostart(a == "--install")
        print("Auto-start and watchdog:", "ON" if a == "--install" else "OFF")
    elif a == "--status":
        import winutil
        pid = read_pid()
        print("running:", bool(pid and pid_alive(pid)), "| paused:", os.path.exists(PAUSED),
              "| login start:", winutil.get_autostart(), "| watchdog:", winutil.watchdog_installed())
    else:
        try:
            sys.exit(run(ensure=(a == "--ensure")))
        except SystemExit:
            raise
        except BaseException:
            import traceback
            slog("supervisor crashed: " + traceback.format_exc())
            raise
