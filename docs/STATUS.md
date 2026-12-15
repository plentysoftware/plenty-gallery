# Plenty Gallery: status

## Version

- **Released:** 0.20.4 (beta) on `main` (Kotlin, Fossify Gallery with the Plenty layer; holds the parcels work).
- **Rust rewrite, 0.21.0 (beta), branch `rust`, part A (16 Dec):** engine (`crates/gallery`), logic (`crates/logic`), screens (`crates/app`), `android/`, Build and Release; Plenty Core on `gallery-core` (plenty-photo, `plenty_sync::parcels`, the shell's `media`). Outline: inbox `4-Apps/Gallery/20261216 Plenty Gallery Rust outline 1.0.0.md`.

## Where part A got to

- Build green on `rust` (da06ca2, run 49618656961): the engine's 47 and the logic's 13 tests, the app's tests, Clippy for Android, three APKs. Check green on `gallery-core` (6dcd80f, run 49612027726). Screens: first open passes, then "no Settings button on the main screen" (from this push the emulator is given photo access first); Household now has its test-server script.

- Done: every setting with 0.20.4's keys; the takeover (Prefs, `gallery.db` favourites, dates, widgets, the bin with its days, the inbox key in place); Photos (by day, memories, Waiting for you card, search, chips), Albums (camera first, sort, the bin tile), Favourites, an album, picking with ✕, the viewer (app-colour bars, tap hides, swipe, double-tap zoom, buttons from Settings, Details, Live, videos in Android's player), the bin, Share (family sealed parcels, QR phone to phone, Another app, location taken out), Waiting for you (Save, Turn down), Shared with me in the background round, Receive photos, Your data, every Settings page (§7), first open.
- **Next (part A, second pass, before part B):** the photo editor and video editor (the recipe and filters are in the engine, tested); slideshow; Turn; Resize; Print; pinch to change the grid; pinch zoom; the older family share (PhotoShares); Other ways to sync (albums and settings records are in the engine); the folder widget (`.helpers.MyWidgetProvider`) and pinned shortcuts; the doors that answer another app (Pick, Get content, Edit, Crop, Set as wallpaper: they need a Plenty Core "reply" piece); the boot job; the locks on hidden and left-out folders.

## Decisions made for Declan

- 16 Dec: deleting goes straight to the bin with Undo (answer 36), not the handover's question; the first time explains the bin; with the bin off it asks once, in red.
- 16 Dec: pictures are decoded and videos played by the phone through Plenty Core's shell (answer 48), not the NDK from Rust: the same decoders, no `unsafe` of ours. Videos use Android's own player and controls for now.
- 16 Dec: videos sent to you go into Pictures › Shared with me with the photos (the handover's one folder), not Movies.
- 16 Dec: Hide from screenshots starts on (answer 23); "device" in pairing and Transfer (answer 34).
- 16 Dec: the location is taken out of JPEGs by blanking their GPS block in place (nothing else in the photo moves); PNG and WebP go as they are.

## Held (suggested answers; the suggestion is built)

- FFmpeg's fallback decoders: add after part B shows which test videos the Pixel can't play; until then "This video can't be played here".
- HEIC and AVIF on Android 8 to 10 without a decoder: a plain tile, no C library.
- A live photo's clip plays in the full-screen player when Live is tapped; playing it over the photo as it opens is part B's (Settings › Videos and live photos keeps the switch).

## Click-test first (part B)

- Open after 0.20.4: favourites, bin items with days left, left-out folders and settings are there; no first open.
- Photos grid scrolls with thumbnails; open, swipe, Details, Live, a video.
- Delete then Undo; the bin's Bring it back.
- Send to family (sealed), and a parcel arriving with Save them straight away on and off.

## For the Plenty Connect chat

- Standard §9: Gallery has no Backups (Declan); §19.6: Gallery's new things in the rewrite release.
- Privacy policy, `apps.py`, README and website: photos sent to you are saved straight into Pictures › Shared with me unless turned off; drop "keeping your look and settings"; "Sync with another device".

## For the Plenty Core chat

- Merge `gallery-core` (plenty-photo, `plenty_sync::parcels` for Gallery and Files, the shell's `media`). A "reply" piece (`setResult` with picked files) for Gallery's Pick and Get content doors.
