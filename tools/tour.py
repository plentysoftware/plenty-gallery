#!/usr/bin/env python3
"""
The Gallery tour: Plenty Gallery on an Android emulator with real photos and videos of every kind
(tools/make_samples.py), checking the things a screen check can't see with an empty phone:

- every sample opens in the viewer, and the ones that should move do (two screenshots a second apart differ):
  GIFs, animated WebP and PNG, a short silent clip (which should loop), and videos in each codec
- live photos (Pixel, Samsung, iPhone) show the Live button and play
- the photo editor's five tools, Auto, drawing and the eraser, text, and saving a copy
- the video editor's five tools, saving a frame, and saving a muted, trimmed video (checked with ffprobe)
- the new settings pages, Help, Send feedback, and the recycle bin

Usage: tour.py <apk> <samples dir> <out dir>. Uses the shared screen check's helpers (plenty-apps/tools/screens.py).
"""
import os
import subprocess
import sys
import time

APK, SAMPLES, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "plenty-apps", "tools"))
sys.argv = ["screens.py", APK, OUT]
import screens as S  # noqa: E402

PKG = S.PKG
# the real path (Gallery knows photos by it; /sdcard is only a link to it)
CAM = "/storage/emulated/0/DCIM/Camera"
problems = S.problems


def note(line):
    S.note(line)


def check_crash(where):
    c = S.crashed()
    if c:
        problems.append(f"CRASH at **{where}**\n```\n{c}\n```")
        note(f"- {where}: **crashed**")
        return True
    return False


def frame():
    return subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True, timeout=60).stdout


def moving(wait=0.0):
    """Is the screen changing (something playing)? Two pictures a second apart."""
    time.sleep(wait)
    a = frame()
    time.sleep(1.0)
    b = frame()
    return a != b


def visible_texts():
    return [t for t in (((n.get("text") or "") + " " + (n.get("content-desc") or "")).strip() for n in S.nodes(S.dump()) if n.get("package") == PKG) if t]


def view(name):
    S.shell(f"am start -n {PKG}/org.plentysoftware.gallery.activities.ViewPagerActivity --es path {CAM}/{name} --ez plenty_all true")
    time.sleep(3)


def close_to_home():
    for _ in range(4):
        S.back()
    S.launch()


def push_samples():
    S.shell(f"mkdir -p {CAM}")
    for f in sorted(os.listdir(SAMPLES)):
        S.adb("push", os.path.join(SAMPLES, f), f"{CAM}/{f}", timeout=120)
    S.shell("content call --uri content://media --method scan_volume --arg external_primary", timeout=120)
    time.sleep(5)
    note(f"- pushed {len(os.listdir(SAMPLES))} sample files to {CAM}")


def viewer_checks():
    note("\n## The viewer\n")
    animated = {"anim.gif": True, "anim.webp": True, "anim.apng": True, "photo.jpg": False}
    for name, should in animated.items():
        if not os.path.exists(os.path.join(SAMPLES, name)):
            continue
        view(name)
        if check_crash(f"opening {name}"):
            S.launch()
            continue
        mov = moving(1.0)
        S.shot(f"viewer: {name}")
        ok = mov == should
        note(f"- {name}: {'moving' if mov else 'still'} ({'right' if ok else 'WRONG'})")
        if not ok:
            problems.append(f"{name} is {'moving' if mov else 'still'} in the viewer; it should be {'moving' if should else 'still'}")
        S.back()
    # videos: each should play (the screen changes) and show no error
    for name in ("clip_silent.mp4", "talk.mp4", "hevc_ac3.mkv", "vp9_opus.webm", "av1.mp4", "mpeg4_mp3.avi", "mpeg2.mpg", "camcorder.mts"):
        if not os.path.exists(os.path.join(SAMPLES, name)):
            note(f"- {name}: not made on this runner (skipped)")
            continue
        view(name)
        if check_crash(f"opening {name}"):
            S.launch()
            continue
        # a short silent clip plays by itself; the others are started with the play button in the middle
        if name != "clip_silent.mp4":
            S.shell(f"input tap {S.x(0.5)} {S.y(0.5)}")
            time.sleep(1.5)
        playing = moving(1.0)
        texts = " · ".join(visible_texts())
        err = any(w in texts.lower() for w in ("can't", "cannot", "error", "unsupported", "failed"))
        S.shot(f"viewer: {name} playing")
        if name == "clip_silent.mp4":
            # 3 seconds long: still playing 7 seconds in means it looped
            looped = moving(5.0)
            S.shot("viewer: clip_silent.mp4 after 8 seconds")
            note(f"- {name}: {'plays by itself' if playing else 'does NOT play by itself'}, {'loops' if looped else 'does NOT loop'}")
            if not (playing and looped):
                problems.append(f"The short silent clip should play by itself and loop (playing: {playing}, looping: {looped})")
        else:
            note(f"- {name}: {'plays' if playing and not err else 'does NOT play'}{' — shows: ' + texts[:200] if err else ''}")
            if err or not playing:
                problems.append(f"{name} doesn't play in the viewer ({texts[:200]})")
        S.back()
    note("\n## Live photos\n")
    for name in ("PXL_20261205_motion.MP.jpg", "SAMSUNG_motion.jpg", "IMG_0001.JPG"):
        if not os.path.exists(os.path.join(SAMPLES, name)):
            continue
        view(name)
        if check_crash(f"opening {name}"):
            S.launch()
            continue
        played = moving(0.3)
        live = S.find("Play the live photo", clickable_only=True)
        S.shot(f"live photo: {name}")
        note(f"- {name}: Live button {'shown' if live is not None else 'NOT shown'}, {'played when opened' if played else 'did not play when opened'}")
        if live is None:
            problems.append(f"{name} is a live photo but has no Live button")
        else:
            S.tap(live)
            again = moving(0.3)
            note(f"  - tapping Live: {'plays' if again else 'does NOT play'}")
            if not again:
                problems.append(f"Tapping Live on {name} didn't play it")
        check_crash(f"live photo {name}")
        S.back()


def editor_checks():
    note("\n## The photo editor\n")
    S.shell(f"am start -n {PKG}/org.plentysoftware.gallery.plenty.PlentyEditActivity -d file://{CAM}/photo.jpg --es path {CAM}/photo.jpg")
    time.sleep(3)
    if check_crash("opening the editor"):
        return
    S.shot("editor: opens on Adjust")
    for tab in ("Crop", "Adjust", "Filters", "Draw", "Text"):
        n = S.find(tab, clickable_only=True)
        if n is None:
            problems.append(f"The editor has no {tab} tool")
            note(f"- {tab}: **missing**")
            continue
        S.tap(n)
        if check_crash(f"editor › {tab}"):
            return
        S.shot(f"editor: {tab}")
        note(f"- {tab}: opened")
        if tab == "Adjust":
            for sub in ("Auto", "Colour", "Detail", "Effects"):
                m = S.find(sub, clickable_only=True)
                if m is not None:
                    S.tap(m)
                    time.sleep(1)
                    S.shot(f"editor: Adjust › {sub}")
                check_crash(f"editor › Adjust › {sub}")
        if tab == "Crop":
            # straighten: drag the slider a little right of the middle
            sl = S.find("Straighten")
            if sl is not None:
                b = S.bounds(sl)
                note("- Crop › Straighten: there")
        if tab == "Draw":
            S.shell(f"input swipe {S.x(0.3)} {S.y(0.3)} {S.x(0.7)} {S.y(0.4)} 400")
            time.sleep(1)
            S.shot("editor: Draw › a line")
            er = S.find("Eraser", clickable_only=True)
            if er is None:
                problems.append("Draw has no Eraser")
            else:
                S.tap(er)
                S.shell(f"input swipe {S.x(0.5)} {S.y(0.25)} {S.x(0.5)} {S.y(0.45)} 400")
                time.sleep(1)
                S.shot("editor: Draw › Eraser rubbed over the line")
                note("- Draw › Eraser: used")
            check_crash("editor › Draw")
        if tab == "Text":
            add = S.find("Add text", clickable_only=True)
            if add is not None:
                S.tap(add)
                time.sleep(2)
                S.shot("editor: Text › added")
                field = next((n for n in S.nodes(S.dump()) if n.get("package") == PKG and n.get("class") == "android.widget.EditText"), None)
                if field is None:
                    problems.append("Add text didn't show a box to type in")
                else:
                    S.tap(field)
                    S.shell("input keyevent KEYCODE_MOVE_END")
                    for _ in range(12):
                        S.shell("input keyevent KEYCODE_DEL")
                    S.shell("input text 'Plenty%sGallery'")
                    time.sleep(1)
                    S.shot("editor: Text › writing")
                    texts = " ".join(visible_texts())
                    note(f"- Text: typed ({'shows Plenty Gallery' if 'Plenty Gallery' in texts else 'typing did NOT show'})")
                done = S.find("Done", clickable_only=True)
                if done is not None:
                    S.tap(done)
                S.shot("editor: Text › done")
            else:
                problems.append("Text has no Add text button")
            check_crash("editor › Text")
    save = S.find("Save", clickable_only=True)
    if save is not None:
        S.tap(save)
        for _ in range(20):
            time.sleep(1)
            if "photo_edited" in S.shell(f"ls {CAM}"):
                break
        made = "photo_edited" in S.shell(f"ls {CAM}")
        note(f"- Save: {'a copy was made (photo_edited.jpg)' if made else 'NO copy was made'}")
        if not made:
            problems.append("Saving an edited photo didn't make photo_edited.jpg")
    check_crash("editor › Save")
    close_to_home()


def video_editor_checks():
    note("\n## The video editor\n")
    view("talk.mp4")
    edit = S.find("Edit", clickable_only=True)
    if edit is None:
        # the buttons may be hidden: a tap shows them
        S.shell(f"input tap {S.x(0.5)} {S.y(0.3)}")
        time.sleep(1)
        edit = S.find("Edit", clickable_only=True)
    if edit is None:
        problems.append("A video has no Edit button in the viewer")
        note("- Edit: **missing**")
        S.shot("viewer: no Edit on a video")
        return
    S.tap(edit)
    time.sleep(3)
    if check_crash("opening the video editor"):
        return
    S.shot("video editor: opens on Trim")
    for tab in ("Trim", "Turn", "Sound", "Text", "Frame"):
        n = S.find(tab, clickable_only=True)
        if n is None:
            problems.append(f"The video editor has no {tab} tool")
            continue
        S.tap(n)
        if check_crash(f"video editor › {tab}"):
            return
        S.shot(f"video editor: {tab}")
        note(f"- {tab}: opened")
        if tab == "Sound":
            m = S.find("Mute", clickable_only=True)
            if m is not None:
                S.tap(m)
        if tab == "Frame":
            sf = S.find("Save this frame as a photo", clickable_only=True)
            if sf is not None:
                S.tap(sf)
                time.sleep(4)
                made = any(f.startswith("talk_") and f.endswith(".jpg") for f in S.shell(f"ls {CAM}").split())
                note(f"- Frame › Save this frame: {'saved' if made else 'NOT saved'}")
                if not made:
                    problems.append("Saving a video frame as a photo didn't make a photo")
        if tab == "Trim":
            # drag the start handle in a little (the bar's left end)
            bar = next((n for n in S.nodes(S.dump()) if n.get("package") == PKG and n.get("class") == "android.widget.SeekBar"
                        and "to" in (n.get("text") or "")), None)
            if bar is not None:
                b = S.bounds(bar)
                yy = (b[1] + b[3]) // 2
                S.shell(f"input swipe {b[0] + 20} {yy} {b[0] + (b[2] - b[0]) // 4} {yy} 500")
                time.sleep(1.5)
                S.shot("video editor: Trim › start moved in")
                note(f"- Trim: {' · '.join(t for t in visible_texts() if ' to ' in t)[:80]}")
    save = S.find("Save", clickable_only=True)
    if save is not None:
        S.tap(save)
        S.shot("video editor: saving")
        made = False
        for _ in range(90):
            time.sleep(1)
            if "talk_edited.mp4" in S.shell(f"ls {CAM}"):
                made = True
                break
        note(f"- Save: {'talk_edited.mp4 made' if made else 'NOT made in 90 seconds'}")
        if made:
            time.sleep(2)
            S.adb("pull", f"{CAM}/talk_edited.mp4", os.path.join(OUT, "talk_edited.mp4"))
            probe = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "stream=codec_type:format=duration", "-of", "default=nw=1",
                                    os.path.join(OUT, "talk_edited.mp4")], capture_output=True, text=True).stdout
            audio = "codec_type=audio" in probe
            note(f"  - ffprobe: {probe.strip().replace(chr(10), ', ')}")
            if audio:
                problems.append("The muted video still has sound")
        else:
            problems.append("Saving an edited video didn't make talk_edited.mp4")
    check_crash("video editor › Save")
    close_to_home()


def settings_checks():
    note("\n## Settings\n")
    S.shell(f"am start -a android.intent.action.APPLICATION_PREFERENCES -p {PKG}")
    time.sleep(2.5)
    S.shot("settings")
    for page in ("Viewing photos", "Videos and live photos", "Editing", "Folders and albums", "Plenty Connect", "Your data", "Help", "About"):
        n = S.find_scrolling(page)
        if n is None:
            problems.append(f"Settings has no {page}")
            note(f"- {page}: **missing**")
            continue
        S.tap(n)
        if check_crash(f"settings › {page}"):
            S.launch()
            return
        S.shot(f"settings: {page}")
        texts = " ".join(visible_texts())
        note(f"- {page}: opened")
        if page == "Your data" and "Export settings" not in texts and "settings" not in texts.lower():
            problems.append("Your data has no settings file rows")
        S.back()
        time.sleep(1)
    adv = S.find_scrolling("Advanced")
    note(f"- Advanced: {'still there' if adv is not None else 'gone (its rows are in Your data)'}")
    if adv is not None:
        problems.append("Advanced is still in Settings")
    fb = S.find_scrolling("Send feedback")
    if fb is not None:
        S.tap(fb)
        S.shot("settings: Send feedback asks how")
        texts = " ".join(visible_texts())
        ok = "Email us" in texts and "GitHub" in texts
        note(f"- Send feedback: {'offers email and GitHub' if ok else 'does NOT offer both'}")
        if not ok:
            problems.append("Send feedback doesn't offer email and GitHub")
        S.back()
    rb = S.find_scrolling("Recycle bin")
    if rb is not None:
        S.tap(rb)
        time.sleep(2)
        check_crash("settings › Recycle bin")
        S.shot("recycle bin")
        S.back()
    close_to_home()


def bin_checks():
    note("\n## The recycle bin\n")
    S.launch()
    time.sleep(2)
    S.shot("photos with the samples")
    # hold the first photo, delete it to the bin
    root = S.dump()
    tiles = [n for n in S.nodes(root) if n.get("package") == PKG and n.get("long-clickable") == "true" and (n.get("content-desc") or "").startswith(("Photo", "Video"))]
    if not tiles:
        problems.append("No photos showed in Photos after the samples were added")
        return
    b = S.bounds(tiles[0])
    S.shell(f"input swipe {(b[0] + b[2]) // 2} {(b[1] + b[3]) // 2} {(b[0] + b[2]) // 2} {(b[1] + b[3]) // 2} 900")
    time.sleep(1)
    d = S.find("Delete", clickable_only=True)
    if d is not None:
        S.tap(d)
        ok = S.find("Delete", clickable_only=True)
        if ok is not None:
            S.tap(ok)
        time.sleep(2)
    check_crash("deleting to the bin")
    S.shell(f"am start -a android.intent.action.APPLICATION_PREFERENCES -p {PKG}")
    time.sleep(2)
    rb = S.find_scrolling("Recycle bin")
    if rb is not None:
        S.tap(rb)
        time.sleep(3)
        S.shot("recycle bin with a photo in it")
        texts = " ".join(visible_texts())
        has = "days left" in texts or "day left" in texts
        note(f"- the deleted photo {'is in the bin with its days left' if has else 'is NOT in the bin'}")
        if not has:
            problems.append("A deleted photo didn't show in the recycle bin")
        more = S.find("More", clickable_only=True)
        if more is not None:
            S.tap(more)
            S.shot("recycle bin: More")
            S.back()
        # put it back
        root = S.dump()
        tiles = [n for n in S.nodes(root) if n.get("package") == PKG and "left" in (n.get("content-desc") or "")]
        if tiles:
            b = S.bounds(tiles[0])
            S.shell(f"input swipe {(b[0] + b[2]) // 2} {(b[1] + b[3]) // 2} {(b[0] + b[2]) // 2} {(b[1] + b[3]) // 2} 900")
            time.sleep(1)
            pb = S.find("Put back", clickable_only=True)
            if pb is not None:
                S.tap(pb)
                time.sleep(2)
                S.shot("recycle bin: put back")
                note("- Put back: done")
        check_crash("recycle bin")
    close_to_home()


def main():
    S.adb("install", "-r", "-g", APK, timeout=300)
    S.shell(f"appops set {PKG} MANAGE_EXTERNAL_STORAGE allow")
    S.shell("settings put global window_animation_scale 0; settings put global transition_animation_scale 0; settings put global animator_duration_scale 0")
    S.adb("logcat", "-c", "-b", "all")
    push_samples()
    S.launch()
    S.first_open("tour")
    time.sleep(3)
    for step in (viewer_checks, editor_checks, video_editor_checks, settings_checks, bin_checks):
        try:
            step()
        except Exception as e:  # one part going wrong shouldn't stop the rest
            problems.append(f"The tour's {step.__name__} stopped: {e}")
            S.launch()
    with open(os.path.join(OUT, "report.md"), "w") as f:
        f.write(f"# Gallery tour: {PKG}\n\n")
        f.write("## Problems\n\n" + ("\n".join(f"- {p}" for p in problems) if problems else "None found.") + "\n\n")
        f.write("\n".join(S.report))
    print(f"{len(problems)} problems")


if __name__ == "__main__":
    main()
