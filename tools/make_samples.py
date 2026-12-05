#!/usr/bin/env python3
"""
Makes the sample photos and videos the tour checks Plenty Gallery with (needs ffmpeg). Usage: make_samples.py <dir>

- photo.jpg: a plain photo
- anim.gif, anim.webp, anim.apng: real animations (should move and loop)
- clip_silent.mp4: a 3 second video with no sound (a "GIF" from a keyboard: should loop by itself)
- talk.mp4: H.264 with AAC sound
- hevc_ac3.mkv: HEVC with AC-3 sound (AC-3 needs FFmpeg's decoder on most phones)
- vp9_opus.webm, av1.mp4, mpeg4_mp3.avi, mpeg2.mpg, camcorder.mts: the other common kinds
- PXL_motion.jpg: a Pixel-style motion photo (MP4 inside, XMP with MicroVideoOffset)
- SAMSUNG_motion.jpg: a Samsung-style motion photo (MotionPhoto_Data marker, then the MP4)
- IMG_0001.JPG and IMG_0001.MOV: an iPhone live photo (the photo with its video beside it)
"""
import os
import struct
import subprocess
import sys

OUT = sys.argv[1]
os.makedirs(OUT, exist_ok=True)
results = []


def ff(*args, name):
    path = os.path.join(OUT, name)
    r = subprocess.run(["ffmpeg", "-y", "-loglevel", "error", *args, path], capture_output=True, text=True)
    ok = r.returncode == 0 and os.path.exists(path) and os.path.getsize(path) > 0
    results.append(f"{name}: {'made' if ok else 'COULD NOT MAKE ' + r.stderr.strip()[-200:]}")
    return path if ok else None


SRC = ["-f", "lavfi", "-i", "testsrc2=size=640x480:rate=24"]
TONE = ["-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000"]

ff(*SRC, "-frames:v", "1", "-q:v", "3", name="photo.jpg")
ff("-f", "lavfi", "-i", "testsrc2=size=320x240:rate=10", "-t", "2", "-loop", "0", name="anim.gif")
ff("-f", "lavfi", "-i", "testsrc2=size=320x240:rate=10", "-t", "2", "-loop", "0", "-c:v", "libwebp_anim", name="anim.webp")
ff("-f", "lavfi", "-i", "testsrc2=size=320x240:rate=10", "-t", "2", "-plays", "0", "-f", "apng", name="anim.apng")
clip = ff(*SRC, "-t", "3", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-an", name="clip_silent.mp4")
ff(*SRC, *TONE, "-t", "6", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac", "-shortest", name="talk.mp4")
ff(*SRC, *TONE, "-t", "4", "-c:v", "libx265", "-pix_fmt", "yuv420p", "-c:a", "ac3", "-shortest", name="hevc_ac3.mkv")
ff(*SRC, *TONE, "-t", "4", "-c:v", "libvpx-vp9", "-b:v", "500k", "-c:a", "libopus", "-shortest", name="vp9_opus.webm")
ff(*SRC, "-t", "3", "-c:v", "libaom-av1", "-cpu-used", "8", "-b:v", "300k", "-an", name="av1.mp4")
ff(*SRC, *TONE, "-t", "4", "-c:v", "mpeg4", "-q:v", "5", "-c:a", "libmp3lame", "-shortest", name="mpeg4_mp3.avi")
ff(*SRC, *TONE, "-t", "4", "-c:v", "mpeg2video", "-q:v", "5", "-c:a", "mp2", "-shortest", "-f", "mpeg", name="mpeg2.mpg")
ff(*SRC, *TONE, "-t", "4", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "ac3", "-shortest", "-f", "mpegts", name="camcorder.mts")

photo = os.path.join(OUT, "photo.jpg")
if clip and os.path.exists(photo):
    jpg = open(photo, "rb").read()
    mp4 = open(clip, "rb").read()
    # Pixel: XMP (in an APP1 segment just after the start) says the video is the last N bytes
    xmp = (
        '<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">'
        '<rdf:Description xmlns:GCamera="http://ns.google.com/photos/1.0/camera/" '
        f'GCamera:MicroVideo="1" GCamera:MicroVideoVersion="1" GCamera:MicroVideoOffset="{len(mp4)}" '
        'GCamera:MicroVideoPresentationTimestampUs="1000000"/></rdf:RDF></x:xmpmeta>'
    ).encode()
    payload = b"http://ns.adobe.com/xap/1.0/\x00" + xmp
    app1 = b"\xff\xe1" + struct.pack(">H", len(payload) + 2) + payload
    with open(os.path.join(OUT, "PXL_20261205_motion.MP.jpg"), "wb") as f:
        f.write(jpg[:2] + app1 + jpg[2:] + mp4)
    results.append("PXL_20261205_motion.MP.jpg: made")
    # Samsung: the marker, then the video, after the picture
    with open(os.path.join(OUT, "SAMSUNG_motion.jpg"), "wb") as f:
        f.write(jpg + b"MotionPhoto_Data" + mp4)
    results.append("SAMSUNG_motion.jpg: made")
    # iPhone: the photo, and its video beside it with the same name
    with open(os.path.join(OUT, "IMG_0001.JPG"), "wb") as f:
        f.write(jpg)
    ff(*SRC, "-t", "3", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-an", "-f", "mov", name="IMG_0001.MOV")

print("\n".join(results))
