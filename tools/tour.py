"""Photograph every screen, in Black and in Dusk, without opening a window.

    python tools/tour.py [folder of songs]

Build the tests first: cargo test --offline -p corvio-app --no-run
Pictures go to target/look as black_*.png and dusk_*.png. THEMES=black does
one theme; PARTS=sing,learn does some screens. A made-up voice sings along.
"""
import glob, os, subprocess, sys

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__))).replace("\\", "/")
exe = max(glob.glob(f"{root}/target/debug/deps/corvio_app-*.exe"), key=os.path.getmtime)
demo = f"{root}/demo/Corvio Demo - Line by Line.wav"
voice = f"{root}/target/look/voice.wav"
music = os.path.abspath(sys.argv[1]).replace("\\", "/") if len(sys.argv) > 1 else None

os.makedirs(f"{root}/target/look", exist_ok=True)
if not os.path.exists(voice):
    subprocess.run([sys.executable, f"{root}/demo/make_demo.py", voice], check=True)

# In this order, in one program: starting one can take half a minute.
PARTS = {
    "library": (f"music:{music};click:Library;wait:1.5;shot:{{t}}_wall;right:Red Clay;wait:.1;click:Pin;wait:.2;right:Signal;wait:.1;click:Pin;wait:.3;shot:{{t}}_pins;click:Songs;wait:.5;shot:{{t}}_songs;"
                "click:Playlists;wait:.2;shot:{t}_playlists;") if music else "",
    "album": f"music:{music};click:Covers;wait:.3;click:Signal;wait:.3;click:Play;wait:1.5;click:Player;wait:.5;shot:{{t}}_player_album;" if music else "",
    "dj": f"dj;music:{music};wait:.5;double:Signal;wait:2.5;click:Play;wait:.5;double:Red Clay;wait:2.5;shot:{{t}}_dj;click:Simple;wait:.2;shot:{{t}}_dj_simple;size:860,560;wait:.2;shot:{{t}}_dj_small;click:Full;wait:.2;size:1200,760;" if music else "",
    "start": "click:Library;wait:.3;shot:{t}_start;",
    "player": f"open:{demo};click:Player;wait:4;shot:{{t}}_player;size:1600,900;wait:.3;shot:{{t}}_player_large;size:1200,760;",
    "sing": f"open:{demo};click:Player;click:Karaoke;wait:4;shot:{{t}}_karaoke;wait:.3;"
            "tap:300,560;click:Record;wait:11.5;shot:{t}_recording;click:Stop;wait:2;shot:{t}_take;click:Notes;wait:.3;shot:{t}_notes;click:Above;click:Guide;"
            "wait:.3;shot:{t}_above;",
    "voices": f"open:{demo};click:Player;click:Karaoke;wait:4;wait:.3;click:Record;wait:9;click:Stop;wait:2;shot:{{t}}_voice;"
              "click:Add voice;wait:12;click:Stop;wait:2;{open}click:Delete;wait:2;click:Removed (1);wait:.2;shot:{t}_removed;click:Undo delete;wait:.5;"
              "click:Add voice;wait:6;click:Stop;wait:2;shot:{t}_voices;"
              "size:820,560;wait:.2;shot:{t}_voices_small;size:1200,760;",
    "warm": "click:Learn;click:Warm-up;wait:.2;click:Do re mi fa sol;wait:5;shot:{t}_listen;wait:3;shot:{t}_solfa;click:Stop routine;wait:.1;click:Find range;wait:9;shot:{t}_range;click:Stop;wait:.1;"
            "click:Scales;wait:5;shot:{t}_scales;click:Stop;click:Start routine;wait:7;shot:{t}_breath;click:Five notes down;wait:8;shot:{t}_routine;click:Stop routine;"
            "click:Learn;click:Words;wait:.2;click:Vibrato;wait:.4;shot:{t}_words;",
    "dub": f"open:{demo};click:Menu;click:Dub;click:Own words;wait:.2;click:Your line 1;type:Bring it home to tea;key:Enter;wait:.2;"
           "type:Slowly dine by the fire;wait:.2;click:6 / 5;wait:.2;shot:{t}_dub;click:Sing it;wait:.2;shot:{t}_dub_sing;",
    "learn": f"open:{demo};click:Learn;wait:.5;shot:{{t}}_learn;click:Recall;"
             "wait:.1;click:Line 2;wait:.5;shot:{t}_recall;click:Whole line;wait:.1;click:slowly;click:line;"
             "wait:.1;shot:{t}_recall2;click:by;wait:.05;click:line;wait:.3;shot:{t}_recall3;"
             "click:Player;wait:.1;click:Sync;wait:.3;shot:{t}_sync;click:Sync;wait:.1;click:About;wait:.2;shot:{t}_about;key:Escape;",
    "mini": f"open:{demo};click:Player;wait:1;click:Small window;size:500,92;wait:.3;shot:{{t}}_dash;click:Disc;size:208,208;wait:.3;shot:{{t}}_disc;key:M;size:1200,760;wait:.2;",
    "rest": f"open:{demo};click:Library;wait:.1;click:Recordings;wait:.2;shot:{{t}}_recordings;click:Songs;wait:.3;shot:{{t}}_songs_playing;click:Settings;wait:.2;click:Look;wait:.3;shot:{{t}}_settings;click:Profile;wait:.2;click:Add profile;wait:.3;shot:{{t}}_profile;"
            "click:Sound;wait:.2;shot:{t}_settings_sound;click:Keys;wait:.2;shot:{t}_settings_keys;"
            "click:Library;wait:.1;click:Covers;wait:.3;shot:{t}_start_song;",
    "small": f"size:820,560;open:{demo};click:Player;click:Karaoke;wait:1;shot:{{t}}_small_sing;click:Player;wait:.3;"
             "shot:{t}_small_player;click:Learn;wait:.3;shot:{t}_small_learn;click:Library;wait:.3;shot:{t}_small_library;"
             "click:Learn;click:Warm-up;wait:.3;shot:{t}_small_warm;click:Learn;click:Words;wait:.3;shot:{t}_small_words;"
             "click:Settings;wait:.3;shot:{t}_small_settings;size:1200,760;",
}
themes = os.environ.get("THEMES", "black,dusk").split(",")
parts = os.environ.get("PARTS", ",".join(PARTS)).split(",")
runs = []
for t in themes:
    first = "" if t == "black" else f"click:Settings;wait:.2;click:{t.capitalize()};wait:.2;"
    corvio = first + "".join(PARTS[p] for p in parts if p != "dj")
    # Another program, so another start.
    dj = PARTS["dj"].replace("dj;", "dj;" + first, 1) if "dj" in parts else ""
    for steps in (corvio, dj):
        if steps in ("", first):
            continue
        steps = steps.replace("{t}", t).replace("{open}", "click:Voices;wait:.2;" if t == "dusk" else "")
        env = dict(os.environ, CORVIO_TEST_MIC=voice, CORVIO_STEPS=steps)
        runs.append((t, subprocess.Popen([exe, "look::look", "--ignored", "--nocapture"], env=env, cwd=root,
                                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8")))
for t, p in runs:
    for line in p.communicate()[0].splitlines():
        if any(w in line for w in ("MISSING", "panicked", "no such", "no picture")):
            print(t, line)
    if p.returncode:
        print(t, "failed, code", p.returncode)
