# Plenty Gallery: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-gallery/releases/tag/v0.22.0 (pre-release, beta), from `main` 63b4fa1, Release run 50441641955.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50443733373 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50446206769 green; plentysoftware.org/apps/gallery/ shows 0.22.0.
- **Old releases:** 0.20.4 deleted; 0.21.0 kept as the fallback. Tags kept.

## Alignment round (18 Dec): 0.22.0 ready on `rust` (not released)

**0.22.0 ready:** on Plenty Core v0.33.0 (the submodule at the tag, b75dbcd), `VERSION_CODE` 11, release note `.github/release-note.md`. **All green on `rust` 9c5dcfd (19 Dec):** Build 50418399304, Screens 50418399309 (all six screens; its build re-run once after Maven Central's 429), Household 50418399352. Fixed this round: (1) Settings › Plenty Connect's note is shorter (1e3a4be), so Join Plenty Connect shows on a small phone. It sat under Android's gesture bar, and Plenty Core's screens walker taps a row's clipped middle there, which does nothing (a Core walker fault: it should skip rows cut by the screen's edge). (2) Household's "no Settings button" after joining (9c5dcfd): joining from a link opened from outside the app, Got it went to Settings › Plenty Connect when the app was already welcomed (Household's `screens-before.sh` seeds `Prefs.xml`, which the 0.20.4 takeover counts as welcomed); now Got it and Back go to your photos. Run 50382830673's join failed only because the emulator had no network that run: `tools/household-reach.sh` (d374c0a) now prints whether the emulator reaches the test server before each walk. **No two columns on a tablet or sideways:** Gallery's albums and the viewer share one screen, and the viewer is full screen, so there is no list-and-detail pair to put side by side.

- **Transfer between devices:** Share opened no share sheet: Gallery's copy went to a file picker as Save did (`take_copy` ignored which button). It opens Android's share sheet now (`share_bytes`). Send to a device nearby, From a file and Scan another device's code did nothing; `crates/app/src/transfer.rs` answers them (Gallery's file offered once over the Wi-Fi with a code; one brought in from a file or another device; a locked copy asks for its password first).
- **Permissions:** a row that's already allowed (Where photos were taken, Camera, Photos and videos with all allowed) opens Android's page for the app (it asked again, and Android did nothing; Standard §8.9, alignment 3). With some photos only, Photos and videos still asks, so Android offers more.
- **Core 0.32.0 (from 0.22.0):** What's stored and the rest through `Tapped::Move`; Help, Plenty Software and the privacy policy through `Tapped::Open`; `export` says Gallery's file has no Plenty Connect details; licence `GPL-3.0-only`; Slint from `plenty-core/tools/slint.sh`; Screens with 180 minutes a screen. With the move come Plenty Core's fixes for every app: About shows the Core version and Privacy is last; wrapped rows no longer drawn over the next; scrolling shared pages keep clear of the gesture bar; tap to type (a swipe over a text box no longer opens the keyboard); first open's buttons scroll with the words at large text; bottom-bar labels keep their room; the screens walk reaches Settings' end and reports one that stops early.

### Feature parity (0.22.0)

Against 0.20.4 (Fossify Gallery) and everything agreed since (part A's passes below, part B on the Pixel).

- [x] Photos, Albums, Favourites, an album; picking; the viewer with pinch zoom; Photos across by pinching; the slideshow with 0.20.4's choices
- [x] The photo editor (Crop with shapes and Straighten, Adjust, Filters, Draw; Undo, Redo, compare) and the video editor (Trim, Turn, Sound, Save this frame)
- [x] Turn, Resize, Print, Make a shortcut; Turn, Move and Delete on files other apps made (with All files)
- [x] Hidden and left-out folders with their own locks; the recycle bin with Undo
- [x] Share (sealed parcels, QR phone to phone, another app, the location taken out), Waiting for you, Shared with me, Receive photos, the older family share
- [x] Doors for other apps: Pick and Get content, Edit, Crop, Set as wallpaper
- [x] The folder widget under 0.20.4's names, Widget style; old pinned shortcuts; the boot job
- [x] Plenty Connect, Sync with another device and through a folder; Your data; App lock
- Held (suggestions built, waiting for part B or Declan): FFmpeg's fallback decoders; HEIC and AVIF on Android 8 to 10; Text on photos and videos; Turning the screen (hidden); a live photo's clip playing as it opens.

### Left, and why

- Held items above.
- The first screen after Start fresh is Android's photo permission (finding 2) and "Allow limited access" isn't offered first (finding 5): Android's own question; the app's no-access page says why. For the phone round.
- The Kotlin `app/` stays while `tour.yml` opens 0.20.4's viewer and editors by activity (alignment 4): rewriting the tour for the Rust app comes first.
- Join with the camera denied (finding 1): Core 0.33.0's flow.

## Alignment round, first pass (18 Dec)

- The viewer's Turning the screen is hidden (⋮, Buttons under a photo, and the bar under a photo) until the shell can hold the turn; it said "That comes in the next part of the rewrite." A stored choice of it is kept, just not shown.
- The reply fallback says "Photos can't be handed back to that app from here." instead of words about the rewrite.
- Photos with nothing on the phone yet (or before access is allowed) has no search or chips over it (Standard §6.2).
- 5c615e8 and adbf636: Build 50075564277, Screens 50075564259, Household 50075564506 green.

## Version

- **Released:** **0.21.0 (beta), rewritten in Rust** (16 Dec 2026, `v0.21.0 at 2568fff`), on `main` and `rust`, VERSION_CODE 10 (APKs 101, 102, 103), on **Plenty Core 0.22.0** (67a15d2, Gallery's pieces released). Before it: 0.20.4 (beta), Kotlin.
- **Rust rewrite, 0.21.0 (beta), branch `rust`, part A (16 Dec):** engine (`crates/gallery`), logic (`crates/logic`), screens (`crates/app`), `android/`, Build and Release; Plenty Core on `gallery-core` (plenty-photo, `plenty_sync::parcels`, the shell's `media`). Outline: inbox `4-Apps/Gallery/20261216 Plenty Gallery Rust outline 1.0.0.md`.

## Where part A got to

- First pass (16 Dec): every setting with 0.20.4's keys; the takeover (Prefs, `gallery.db`, the bin with its days, the inbox key in place); Photos, Albums, Favourites, an album, picking, the viewer, the bin, Share (sealed parcels, QR phone to phone, Another app), Waiting for you, Shared with me, Receive photos, Your data, every Settings page, first open.
- Second pass (16 Dec), built and on `rust`; Plenty Core `gallery-core` e7d43d4:
  - **Photo editor** (screen 14): Crop (turn, mirror, flip, Start again, Straighten, the seven shapes, drag the corners or the frame), Adjust (Auto, the four groups, one slider, Reset light and colour), Filters (the strip with each filter drawn small, Strength), Draw (pen, marker, arrow, line, box, circle, blur, eraser; ten colours, Size); Undo, Redo, hold to compare; Save draws the full-size photo away from the screen and keeps the original's EXIF upright; "Save the edit?" on leaving.
  - **Video editor** (screen 15): Trim (film strip with two handles, also two sliders for TalkBack), Turn, Sound (Keep the sound / Mute), Frame (Save this frame as a photo, full size, beside the video); saved as a new video beside it (or Movies › Plenty Gallery › Edited) through the shell's `media::trim`.
  - **Slideshow** (screen 16) with 0.20.4's choices in a dialog (seconds, videos, GIFs, random, backwards, loop, None / Slide / Fade); a tap stops it on the photo it reached.
  - **Turn** (left, right, upside down: the JPEG's orientation entry only; others drawn again), **Resize** (10 to 90%, a copy beside it), **Print** (`plenty-pdf` page to Android's print screen), **Make a shortcut** (a photo or an album).
  - **Pinch** to change Photos across (2 to 6, spoken), **pinch zoom** and dragging in the viewer (Zooming settings: up to 4×, 8× with one-to-one).
  - **The older family share** (0.20.4's `PhotoShares`, unchanged on the wire) for people without an inbox key, in Send and in the background round (saved into Pictures › Shared with me).
  - **Other ways to sync**: Sync with another device and Sync through a folder on Core's runner, albums' favourites and settings as 0.20.4's `GalleryPhoneSync` (same ids).
  - **Folder widget** under 0.20.4's names (`.helpers.MyWidgetProvider`, `.activities.WidgetConfigureActivity`, placed widgets kept); set-up picks the folder; the newest photo, its name, Widget style; tap opens the album. Old pinned shortcuts (`directory`, `path`) still open.
  - **Locks on hidden and left-out folders**: their own PIN, pattern or fingerprint under 0.20.4's keys, asked before showing them for now, opening their Settings pages, or turning on Show hidden folders.
  - **Boot job** (`.receivers.BootCompletedReceiver`, through the shell's `PlentyAlarm`): looks again for new photos, empties the bin's old ones, draws the widgets, plans the next sync.
  - **Doors**: Pick and Get content (Use these), Edit (the editor, its result handed back), Crop (Crop tab alone), Set as wallpaper / Attach data, under 0.20.4's component names; files go back through the shell's `reply` (Files' `files-core` 6961c35 and de8ebd2, cherry-picked unchanged).
- Engine 54 tests, logic 20 tests (local, green). Build green on `rust` (0294da4, run 49656140803, after the last pass; earlier 05747e3, run 49651613255); Check green on `gallery-core` (e7d43d4, run 49633862346).
- Emulator checks on the Rust app (run 49638839830 Screens, 49638839762 Household; each takes 1.5 to 2.5 hours, as Recipes'): Screens sideways passed (first open, main screen, Settings, Plenty Connect: the first pass's "no Settings button" is fixed by giving the emulator photo access); the other five screens and Household (its test server now starts; joining) were still running at the end of part A. Part B: read `screens-rust*/report.md` and `household-rust/latest.md` on `ci-results` first.

## Part B: the Pixel 9a (16 Dec, debug build of 1a3eccb, limited photo access to made-up test pictures only)

- **Checked and working:** takeover from placed 0.20.4 files (settings, the bin with its days, no first open); Photos grid, Albums, Favourites (heart in the viewer), the viewer with a JPEG's orientation tag upright; Details; photo editor Crop, Adjust, Filters, Draw then Save (copy `-edited.jpg` upright, EXIF date and camera kept, in Pictures › Plenty Gallery › Edited because the original was in Download); video editor Trim (starts at the key frame before, as decided) and Mute then Save (a new video, no sound stream); slideshow (stops on the photo reached); Resize (a copy, 50%); delete with Undo (for a file the app made); the bin and its days; Pick door with Use these (the system picker catches a bare GET_CONTENT, so Gallery's own door was started by name); every Settings page tried, with Back; About; Hide from screenshots.
- **Fixed after the check (one push):** Turn, Delete and Bring it back on a file made by another app silently did nothing (Delete even said "Moved to the bin" with Undo): they now say "Your phone won't let Gallery change this one. Allow All files in Settings › Permissions."; Undo that can't put a file back now says so; "Moved to the bin. It keeps them 30 days…" had no full stop.
- **Not checked:** pinch on the grid and in the viewer (adb can't send two fingers without root); the folder widget (placing it means touching the home screen); the Edit and Crop doors from another app; Help and Send feedback (they leave the app); Turning an original, Move, and a real Delete under All files (limited access can't change other apps' files); Share, Waiting for you and Shared with me (no server on the phone); the 0.20.4 widget after the update.
- **To look at (done in the last pass, below):** a test file's EXIF date isn't used by the grid or Details when Android's index has none (shows "Today"); with Pick door on, the picking bar still shows Share, Heart and Bin; crop's top handles are clipped by the bar; Permissions says "Allowed" for limited photo access.
- Emulator runs finished green at 1a3eccb (Screens 49638839830: normal, dark, large text, sideways, small phone and tablet, no problems; Household 49638839762: joining and Sync now, no problems).

## Last laptop pass (16 Dec, before release)

- **Plenty Core:** `gallery-core` merged with main (Plenty Core 0.21.0, f316b3d); the one conflict (the shell's list of pieces) keeps media and reply beside audio and codec. The app's `plenty-core` points at 02f09ae (the merge, 019085f; the release note for Plenty Core 0.22.0; Check's native job built for any runner, after a cached whisper.cpp build stopped another runner with SIGILL). About shows Core's version from Core's own number, so it reads 0.21.0 now and 0.22.0 once Core is released with Gallery's pieces; the version wasn't bumped here.
- **Part B's four left-over items:**
  - Dates: the grid and Details already fall back to the file's modified date when Android's index has no date taken, exactly as 0.20.4 (`MediaFetcher`: `DATE_TAKEN`, else `DATE_MODIFIED`); the Pixel's test picture was made that day, so its modified date was Today. Details now also shows the photo's own EXIF date taken when the index has none.
  - Picking for another app: the bar shows only the count (with ✕), and Use these underneath; Share, Heart, Bin and ⋮ are gone there.
  - Crop: the photo sits 16px in from the editor's edges, so the frame's corner handles are never cut off by the bar.
  - Permissions: with limited access, Photos and videos says "Some photos only" ("You chose which photos and videos Gallery can see, so it shows only those. Tap to choose more, or to allow all of them."); the tap asks Android again with the chosen-photos permission, which brings back its choice (Android 14 and newer).
- Engine 55 tests, logic 21 tests (local, green).
- **Checks:** Build green on `rust` (0294da4, run 49656140803); Check green on `gallery-core` (02f09ae, run 49656110025). Emulator runs on 0294da4 (they replaced 05747e3's, which the push cancelled): Screens 49656141319 (normal, dark, large text, sideways, small phone, tablet) and Household 49656141243 (joining, Sync now) all green, "Problems: None" on `ci-results`; the same seven rows as before "did nothing on screen" (they open Android's own pickers, the camera or look for phones nearby, which the emulator check can't see).
- **Done:** `gallery-core` merged and released as Plenty Core 0.22.0, and Gallery 0.21.0 released on it.

## Decisions made for Declan

- 16 Dec (last pass): a photo with no date taken in Android's index sits under its modified day in the grid, as in 0.20.4 (reading every JPEG's EXIF to place it would slow the first listing); Details shows its EXIF date taken as well when it has one.
- 16 Dec (last pass): when picking for another app, picking shows only the count and Use these (no Share, Heart, Bin or ⋮), so nothing there can change or send a photo by mistake.

- 16 Dec: deleting goes straight to the bin with Undo (answer 36), not the handover's question; the first time explains the bin; with the bin off it asks once, in red.
- 16 Dec: pictures are decoded and videos played by the phone through Plenty Core's shell (answer 48), not the NDK from Rust: the same decoders, no `unsafe` of ours. Videos use Android's own player and controls for now.
- 16 Dec: videos sent to you go into Pictures › Shared with me with the photos (the handover's one folder), not Movies.
- 16 Dec: Hide from screenshots starts on (answer 23); "device" in pairing and Transfer (answer 34).
- 16 Dec: the location is taken out of JPEGs by blanking their GPS block in place (nothing else in the photo moves); PNG and WebP go as they are.
- 16 Dec: an edited photo is saved as a JPEG (a PNG or WebP's edit is a JPEG copy); the copy is named `<name>-edited.jpg` beside the original when that's under DCIM, Pictures or Movies, else in Pictures › Plenty Gallery › Edited; "Change the original" writes JPEGs in place only. The full-size edit is at most 4096 pixels on its long side (the shell's decoding limit).
- 16 Dec: Text on photos and videos (the editors' Text tabs) is held: it needs fonts drawn into the picture, which Rust can't do without a font library; suggested: Android draws the words through a small shell call, in part B or after.
- 16 Dec: a video is cut by copying its samples (no encoding), so a trim starts at the key frame before the chosen start; Turn sets the file's turn.
- 16 Dec: Turning the screen (the viewer's ⋮) is held: it needs a shell call to hold the screen's turn; until then "That comes in the next part".
- 16 Dec: the slideshow shows a video's first frame rather than playing it (playing would leave the slideshow for the full-screen player).
- 16 Dec: the folder locks keep their own PIN, pattern or fingerprint under 0.20.4's keys (`password_hash`, `excluded_password_hash`, …), so locks set in 0.20.4 carry over; turning a lock on sets it (typed twice).
- 16 Dec: the older share saves into Pictures › Shared with me (with sealed parcels), not 0.20.4's Pictures › Plenty Gallery › <who sent them>; its pull starts from the beginning once (nothing already ticked off comes twice).
- 16 Dec: Other ways to sync's settings record is `{"Prefs": {…}}` with this phone's own keys left out (0.20.4's settings file shape); only Gallery's own known keys are taken from it.
- 16 Dec: the boot job also runs after an update (MY_PACKAGE_REPLACED); 0.20.4's QUICKBOOT_POWERON is dropped (only some old phones sent it).
- 16 Dec: Set as wallpaper from the home screen's Wallpapers opens Photos, where Set as puts one on; from a photo (Attach data) it asks Home screen, Lock screen or Both.
- 17 Dec: the old Kotlin app/ stays on rust for now (Declan said to remove it; not yet): tour.yml (tools/tour.py) opens 0.20.4's Kotlin viewer and editors by their Android activities (ViewPager, PlentyEdit). The Rust app is one Android screen with none of these, so the check can't go through the same screens until it's rewritten for the Rust app; app/ goes then (and its model files with it), with the workflow moved to android/ as Budget's, Recipes' and To Do's were. Screens (already Plenty Core's check on the Rust app): before the first start, tools/screens-before.sh has the made-up person allow screenshots (shared_prefs/Prefs.xml, taken over at the first start); until that's answered the app hides itself, so every picture was black (Price Tracker's find, 17 Dec); a broken step fails the check.

## Held (suggested answers; the suggestion is built)

- FFmpeg's fallback decoders: add after part B shows which test videos the Pixel can't play; until then "This video can't be played here".
- HEIC and AVIF on Android 8 to 10 without a decoder: a plain tile, no C library.
- Text on photos and videos; Turning the screen (see Decisions).
- A live photo's clip plays in the full-screen player when Live is tapped; playing it over the photo as it opens is part B's (Settings › Videos and live photos keeps the switch).

## Click-test first (part B)

- The editor: open a photo › Edit; each tab; Undo; hold to compare; Save (a copy beside it, date kept); Crop door from another app.
- The video editor: trim, mute, turn, Save; Save this frame.
- Pinch on Photos (columns) and in the viewer (zoom, drag); Slideshow from the viewer and an album.
- Pick from another app (e.g. a messaging app's attach): Use these hands the photos back.
- The folder widget: place it, pick a folder, tap it; a 0.20.4 widget still showing after the update.

- Open after 0.20.4: favourites, bin items with days left, left-out folders and settings are there; no first open.
- Photos grid scrolls with thumbnails; open, swipe, Details, Live, a video.
- Delete then Undo; the bin's Bring it back.
- Send to family (sealed), and a parcel arriving with Save them straight away on and off.

## For the Plenty Connect chat

- Standard §9: Gallery has no Backups (Declan); §19.6: Gallery's new things in the rewrite release.
- Privacy policy, `apps.py`, README and website: photos sent to you are saved straight into Pictures › Shared with me unless turned off; drop "keeping your look and settings"; "Sync with another device".

## For the Plenty Core chat

- `gallery-core` already has main (0.21.0) merged in (019085f); it was merged and released as Plenty Core 0.22.0.
- Merge `gallery-core` (plenty-photo with Turn and EXIF copying, `plenty_sync::parcels` for Gallery and Files, the shell's `media` with `video_info`/`frame`/`trim`, a widget's `photo`; the `reply` piece cherry-picked from `files-core` unchanged, so merging both branches meets the same commits' content).
- Later: a shell call to hold the screen's turn (Turning the screen), and drawing words into a picture (Text tabs).
