# Gallery tour: org.plentysoftware.gallery.debug

## Problems

- mpeg2.mpg doesn't play in the viewer (Unsupported format. · 00:00 · 00:00 · mpeg2.mpg · Properties · Hide · More options · Toggle favorite · Edit · Share · Delete)
- The video editor has no Turn tool
- The video editor has no Sound tool
- The video editor has no Text tool
- The video editor has no Frame tool
- CRASH at **video editor › Save**
```
view.View.mViewFlags' on a null object reference in method 'void android.view.ViewGroup.dispatchCollectViewAttributes(android.view.View$AttachInfo, int)'
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewGroup.dispatchCollectViewAttributes(ViewGroup.java:1667)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewGroup.dispatchCollectViewAttributes(ViewGroup.java:1667)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewGroup.dispatchCollectViewAttributes(ViewGroup.java:1667)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewGroup.dispatchCollectViewAttributes(ViewGroup.java:1667)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewGroup.dispatchCollectViewAttributes(ViewGroup.java:1667)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewGroup.dispatchCollectViewAttributes(ViewGroup.java:1667)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewGroup.dispatchCollectViewAttributes(ViewGroup.java:1667)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewRootImpl.collectViewAttributes(ViewRootImpl.java:2494)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewRootImpl.performTraversals(ViewRootImpl.java:3090)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewRootImpl.doTraversal(ViewRootImpl.java:2465)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.ViewRootImpl$TraversalRunnable.run(ViewRootImpl.java:9305)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.Choreographer$CallbackRecord.run(Choreographer.java:1339)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.Choreographer$CallbackRecord.run(Choreographer.java:1348)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.Choreographer.doCallbacks(Choreographer.java:952)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.Choreographer.doFrame(Choreographer.java:882)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.view.Choreographer$FrameDisplayEventReceiver.run(Choreographer.java:1322)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.os.Handler.handleCallback(Handler.java:958)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.os.Handler.dispatchMessage(Handler.java:99)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.os.Looper.loopOnce(Looper.java:205)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.os.Looper.loop(Looper.java:294)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at android.app.ActivityThread.main(ActivityThread.java:8177)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at java.lang.reflect.Method.invoke(Native Method)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at com.android.internal.os.RuntimeInit$MethodAndArgsCaller.run(RuntimeInit.java:552)
12-05 13:04:14.386  4917  4917 E AndroidRuntime: 	at com.android.internal.os.ZygoteInit.main(ZygoteInit.java:971)

```

- pushed 16 sample files to /storage/emulated/0/DCIM/Camera

![tour: first open 1](shots/001-tour-first-open-1.png)  
tour: first open 1

![tour: first open 2](shots/002-tour-first-open-2.png)  
tour: first open 2

![tour: first open 3](shots/003-tour-first-open-3.png)  
tour: first open 3

![tour: first open 4](shots/004-tour-first-open-4.png)  
tour: first open 4


## The viewer


![viewer: anim.gif](shots/005-viewer-anim-gif.png)  
viewer: anim.gif

- anim.gif: moving (right)

![viewer: anim.webp](shots/006-viewer-anim-webp.png)  
viewer: anim.webp

- anim.webp: moving (right)

![viewer: anim.apng](shots/007-viewer-anim-apng.png)  
viewer: anim.apng

- anim.apng: moving (right)

![viewer: photo.jpg](shots/008-viewer-photo-jpg.png)  
viewer: photo.jpg

- photo.jpg: still (right)

![viewer: clip_silent.mp4 playing](shots/009-viewer-clip-silent-mp4-playing.png)  
viewer: clip_silent.mp4 playing

![viewer: clip_silent.mp4 after 8 seconds](shots/010-viewer-clip-silent-mp4-after-8-seconds.png)  
viewer: clip_silent.mp4 after 8 seconds

- clip_silent.mp4: plays by itself, loops

![viewer: talk.mp4 playing](shots/011-viewer-talk-mp4-playing.png)  
viewer: talk.mp4 playing

- talk.mp4: plays

![viewer: hevc_ac3.mkv playing](shots/012-viewer-hevc-ac3-mkv-playing.png)  
viewer: hevc_ac3.mkv playing

- hevc_ac3.mkv: plays

![viewer: vp9_opus.webm playing](shots/013-viewer-vp9-opus-webm-playing.png)  
viewer: vp9_opus.webm playing

- vp9_opus.webm: plays

![viewer: av1.mp4 playing](shots/014-viewer-av1-mp4-playing.png)  
viewer: av1.mp4 playing

- av1.mp4: plays

![viewer: mpeg4_mp3.avi playing](shots/015-viewer-mpeg4-mp3-avi-playing.png)  
viewer: mpeg4_mp3.avi playing

- mpeg4_mp3.avi: plays

![viewer: mpeg2.mpg playing](shots/016-viewer-mpeg2-mpg-playing.png)  
viewer: mpeg2.mpg playing

- mpeg2.mpg: does NOT play — shows: Unsupported format. · 00:00 · 00:00 · mpeg2.mpg · Properties · Hide · More options · Toggle favorite · Edit · Share · Delete

![viewer: camcorder.mts playing](shots/017-viewer-camcorder-mts-playing.png)  
viewer: camcorder.mts playing

- camcorder.mts: plays


## Live photos


![live photo: PXL_20261205_motion.MP.jpg](shots/018-live-photo-pxl-20261205-motion-mp-jpg.png)  
live photo: PXL_20261205_motion.MP.jpg

- PXL_20261205_motion.MP.jpg: Live button shown, played when opened

  - tapping Live: plays

![live photo: SAMSUNG_motion.jpg](shots/019-live-photo-samsung-motion-jpg.png)  
live photo: SAMSUNG_motion.jpg

- SAMSUNG_motion.jpg: Live button shown, did not play when opened

  - tapping Live: plays

![live photo: IMG_0001.JPG](shots/020-live-photo-img-0001-jpg.png)  
live photo: IMG_0001.JPG

- IMG_0001.JPG: Live button shown, played when opened

  - tapping Live: plays


## The photo editor


![editor: opens on Adjust](shots/021-editor-opens-on-adjust.png)  
editor: opens on Adjust

![editor: Crop](shots/022-editor-crop.png)  
editor: Crop

- Crop: opened

- Crop › Straighten: there

![editor: Adjust](shots/023-editor-adjust.png)  
editor: Adjust

- Adjust: opened

![editor: Adjust › Auto](shots/024-editor-adjust-auto.png)  
editor: Adjust › Auto

![editor: Adjust › Colour](shots/025-editor-adjust-colour.png)  
editor: Adjust › Colour

![editor: Adjust › Detail](shots/026-editor-adjust-detail.png)  
editor: Adjust › Detail

![editor: Adjust › Effects](shots/027-editor-adjust-effects.png)  
editor: Adjust › Effects

![editor: Filters](shots/028-editor-filters.png)  
editor: Filters

- Filters: opened

![editor: Draw](shots/029-editor-draw.png)  
editor: Draw

- Draw: opened

![editor: Draw › a line](shots/030-editor-draw-a-line.png)  
editor: Draw › a line

![editor: Draw › Eraser rubbed over the line](shots/031-editor-draw-eraser-rubbed-over-the-line.png)  
editor: Draw › Eraser rubbed over the line

- Draw › Eraser: used

![editor: Text](shots/032-editor-text.png)  
editor: Text

- Text: opened

![editor: Text › added](shots/033-editor-text-added.png)  
editor: Text › added

![editor: Text › writing](shots/034-editor-text-writing.png)  
editor: Text › writing

- Text: typed (shows Plenty Gallery)

![editor: Text › done](shots/035-editor-text-done.png)  
editor: Text › done

- Save: a copy was made (photo_edited.jpg)


## The video editor


![video editor: opens on Trim](shots/036-video-editor-opens-on-trim.png)  
video editor: opens on Trim

![video editor: Trim](shots/037-video-editor-trim.png)  
video editor: Trim

- Trim: opened

- video editor › Save: **crashed**


## Settings


![settings](shots/038-settings.png)  
settings

![settings: Viewing photos](shots/039-settings-viewing-photos.png)  
settings: Viewing photos

- Viewing photos: opened

![settings: Videos and live photos](shots/040-settings-videos-and-live-photos.png)  
settings: Videos and live photos

- Videos and live photos: opened

![settings: Editing](shots/041-settings-editing.png)  
settings: Editing

- Editing: opened

![settings: Folders and albums](shots/042-settings-folders-and-albums.png)  
settings: Folders and albums

- Folders and albums: opened

![settings: Plenty Connect](shots/043-settings-plenty-connect.png)  
settings: Plenty Connect

- Plenty Connect: opened

![settings: Your data](shots/044-settings-your-data.png)  
settings: Your data

- Your data: opened

![settings: Help](shots/045-settings-help.png)  
settings: Help

- Help: opened

![settings: About](shots/046-settings-about.png)  
settings: About

- About: opened

- Advanced: gone (its rows are in Your data)

![settings: Send feedback asks how](shots/047-settings-send-feedback-asks-how.png)  
settings: Send feedback asks how

- Send feedback: offers email and GitHub

![recycle bin](shots/048-recycle-bin.png)  
recycle bin


## The recycle bin


![photos with the samples](shots/049-photos-with-the-samples.png)  
photos with the samples

![recycle bin with a photo in it](shots/050-recycle-bin-with-a-photo-in-it.png)  
recycle bin with a photo in it

- the deleted photo is in the bin with its days left

![recycle bin: More](shots/051-recycle-bin-more.png)  
recycle bin: More

![recycle bin: put back](shots/052-recycle-bin-put-back.png)  
recycle bin: put back

- Put back: done

## Samples
photo.jpg: made
anim.gif: made
anim.webp: made
anim.apng: made
clip_silent.mp4: made
talk.mp4: made
hevc_ac3.mkv: made
vp9_opus.webm: made
av1.mp4: made
mpeg4_mp3.avi: made
mpeg2.mpg: made
camcorder.mts: made
PXL_20261205_motion.MP.jpg: made
SAMSUNG_motion.jpg: made
IMG_0001.MOV: made
