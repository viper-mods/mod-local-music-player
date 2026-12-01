#!/usr/bin/env python3
"""Local music bridge for GTA VI - plays MP3s from a folder via MCI."""
import ctypes
import os
import time
import glob

GAME_DIR = r"D:\XCL"
MUSIC_DIR = os.path.join(GAME_DIR, "music")
MOD_DIR = os.path.join(GAME_DIR, "mods", "local-music")
CMD_FILE = os.path.join(MOD_DIR, "cmd.txt")
STATE_FILE = os.path.join(MOD_DIR, "state.txt")

# MCI via ctypes
winmm = ctypes.windll.winmm

def mci(cmd):
    buf = ctypes.create_unicode_buffer(256)
    r = winmm.mciSendStringW(cmd, buf, 256, 0)
    return r, buf.value

# Scan music folder
def scan_tracks():
    tracks = sorted(glob.glob(os.path.join(MUSIC_DIR, "*.mp3")))
    return tracks

tracks = scan_tracks()
current = 0
playing = False
loaded = False

def get_track_name(path):
    return os.path.basename(path).replace(".mp3", "")

def write_state():
    name = get_track_name(tracks[current]) if tracks and current < len(tracks) else ""
    state = "seq=1\nconnected=true\nplaying=%s\ntrack=%s\nartist=Local Music\nalbum=\ndevice=PC\nvolume=100\nerror=\n" % ("true" if playing else "false", name)
    os.makedirs(MOD_DIR, exist_ok=True)
    with open(STATE_FILE, "w", encoding="utf-8") as f:
        f.write(state)

def play_track(idx):
    global current, playing, loaded
    if not tracks or idx >= len(tracks):
        return
    mci("close music")
    r, _ = mci('open "%s" type mpegvideo alias music' % tracks[idx])
    if r == 0:
        mci("play music")
        current = idx
        playing = True
        loaded = True
        print("Now Playing: %s" % get_track_name(tracks[idx]))
    else:
        print("Failed to open track (err %d): %s" % (r, tracks[idx]))
    write_state()

def pause_music():
    global playing
    mci("pause music")
    playing = False
    write_state()

def resume_music():
    global playing
    r, _ = mci("resume music")
    if r != 0:
        play_track(current)
    else:
        playing = True
    write_state()

def stop_music():
    global playing, loaded
    mci("stop music")
    mci("close music")
    playing = False
    loaded = False
    write_state()

def next_track():
    global current
    if not tracks:
        return
    nxt = (current + 1) % len(tracks)
    play_track(nxt)

def prev_track():
    global current
    if not tracks:
        return
    prv = (current - 1) % len(tracks) if current > 0 else len(tracks) - 1
    play_track(prv)

# Main loop
print("Local Music Bridge started. Found %d tracks." % len(tracks))
write_state()

last_cmd_seq = 0
while True:
    try:
        if os.path.exists(CMD_FILE):
            with open(CMD_FILE, "r", encoding="utf-8") as f:
                lines = f.read().strip().split("\n")
            cmd_seq = 0
            cmd = ""
            for line in lines:
                line = line.strip()
                if line.startswith("seq="):
                    try:
                        cmd_seq = int(line[4:])
                    except ValueError:
                        pass
                elif line.startswith("cmd="):
                    cmd = line[4:].strip()

            if cmd_seq > last_cmd_seq and cmd:
                last_cmd_seq = cmd_seq
                print("Command: %s" % cmd)
                if cmd == "play":
                    if not playing:
                        if loaded:
                            resume_music()
                        else:
                            play_track(current)
                elif cmd == "pause":
                    if playing:
                        pause_music()
                elif cmd == "toggle":
                    if playing:
                        pause_music()
                    else:
                        if loaded:
                            resume_music()
                        else:
                            play_track(current)
                elif cmd == "next":
                    next_track()
                elif cmd == "prev":
                    prev_track()
                elif cmd == "stop":
                    stop_music()
                elif cmd == "sync":
                    write_state()
                elif cmd.startswith("vol "):
                    try:
                        vol = int(cmd[4:])
                        mci("setaudio music volume to %d" % (vol * 10))
                    except ValueError:
                        pass
                # Clear cmd file
                try:
                    os.remove(CMD_FILE)
                except OSError:
                    pass
    except Exception as e:
        print("Error: %s" % e)

    time.sleep(0.2)