<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Gallery icon">
</p>

<h1 align="center">Plenty Gallery</h1>

<p align="center">
  <strong>Plenty of memories, all yours.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-gallery/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-gallery?include_prereleases&label=beta&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-gallery/releases/latest"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://apps.plentysoftware.org/gallery/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-gallery"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://apps.plentysoftware.org/gallery/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="https://apps.plentysoftware.org/gallery/shots/1.webp" width="200" alt="Plenty Gallery: main screen">
  <img src="https://apps.plentysoftware.org/gallery/shots/2.webp" width="200" alt="Plenty Gallery: Albums, tab 2 of 3">
  <img src="https://apps.plentysoftware.org/gallery/shots/3.webp" width="200" alt="Plenty Gallery: Favourites, tab 3 of 3">
  <img src="https://apps.plentysoftware.org/gallery/shots/4.webp" width="200" alt="Plenty Gallery: Settings">
</p>

Plenty Gallery shows every photo and video on your phone, newest first, with memories from this day in earlier years. It plays nearly anything (GIFs, live photos from Pixel, Samsung and iPhone, and videos in almost every format), edits photos and videos, and shares at full quality with your family through your own Plenty Connect server, or phone to phone with a QR code. Nothing is ever uploaded by itself.

> **Beta.** Plenty Gallery is in beta (versions 0.x; the badge above shows the newest). It works, but expect rough edges, and back up anything important. Releases marked "(beta)" may not have been tried on a phone yet.

## What it does

- **Photos**: Everything by day, newest first, with memories at the top. Photos or videos only, search, and pick several to share, favourite or delete.
- **Albums and Favourites**: Every folder as an album, Favourites, and a recycle bin that keeps deleted photos for 30 days.
- **Plays nearly anything**: JPEG, PNG, HEIC, WebP, AVIF, JPEG XL, SVG and camera RAW; GIFs and animated WebP and PNG; MP4, MOV, MKV, WebM, AVI, camcorder MTS, FLV and Ogg videos with H.264, HEVC, VP8, VP9, AV1 and MPEG-4 and nearly any sound (AC-3, E-AC-3, DTS, Opus, FLAC and more). When the phone can't decode something, FFmpeg's decoders do. (Old MPEG-2 videos play only where the phone can decode them.)
- **GIFs and live photos**: short videos with no sound (most "GIFs") play by themselves and loop. Live photos from Pixel, Samsung and iPhone play when they open; tap Live to play one again with sound.
- **A proper photo editor**: Crop (turn, flip, straighten, any shape), Adjust (Auto, then light, colour, detail and effects: brightness, exposure, contrast, highlights, shadows, saturation, vibrance, warmth, tint, sharpen, clarity, fade, vignette, grain), Filters with a strength, Draw (pen, highlighter, arrow, line, box, circle, blur for faces and number plates, and an eraser you rub over), and Text (fonts, colours, shadow, outline or a box behind it; drag to move, pinch to size). Saves a copy unless you say otherwise.
- **Video editing**: Trim, turn, mute, put text on it, and save any moment as a photo. Saved as a new video; the original is never changed.
- **Share with family**: Full quality through your own Plenty Connect server, to everyone or just some people. They're taken off the server once everyone has them.
- **Phone to phone**: A QR code, and the photos go straight to a phone next to you over Wi-Fi. No server, no internet.
- **Your location stays private**: Take out where photos were taken before you send them (on unless you turn it off).
- **Everything Fossify Gallery does**: The viewer, videos, slideshows, hidden and left-out folders, wallpapers and widgets.
- **Plenty Connect**: your household's own server, for two things only: sending photos and videos to your family, and keeping your look and settings so a new phone gets the same Plenty Gallery. It never backs up your photos. Scan its QR code once and every Plenty app on the phone can join; an app installed later says Welcome back and joins with a tap.
- **Your other phone**: Settings › Plenty Connect › Other ways to sync keeps your favourites and settings the same on your other phone (paired with a QR code, encrypted, over your Wi-Fi) or through a folder, without a server. Never the photos themselves.
- **Your data**: favourites, hidden folders and settings to a folder you pick, or to another phone by QR code over Wi-Fi. Your settings as a readable file are there too.
- **Make it yours** and **Accessibility**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, date format, light, dark or true black, text size, contrast and more.
- **Privacy and security**: App lock (fingerprint, PIN or pattern) and Hide from screenshots.
- **Help in the app**, and **Send feedback** by email or on GitHub, whichever you prefer.
- **For tinkerers**: save your settings as a readable JSON file, bring them into another phone, and see exactly what the app stores.


> Plenty Gallery never backs your photos up anywhere. Only the photos you choose to send go to your Plenty Connect server, and only until everyone you sent them to has them.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://apps.plentysoftware.org/gallery/](https://apps.plentysoftware.org/gallery/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Gallery. |
| **Obtainium** | [Add Plenty Gallery to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-gallery), or add `https://github.com/plentysoftware/plenty-gallery`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-gallery/releases/latest). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Help

### Plenty Gallery

- **Editing**: open a photo or video and tap Edit. Photos have Crop, Adjust, Filters, Draw and Text; videos have Trim, Turn, Sound, Text and Frame. Hold the compare button in the photo editor to see the original.
- **Live photos**: they play once when opened. Tap Live to play one again with sound. An iPhone's live photo (IMG_1234.HEIC with IMG_1234.MOV beside it) shows as one, and deleting it deletes both (Settings › Videos and live photos).
- **The recycle bin**: deleted things wait 30 days (Albums › Recycle bin), then go for good. Tap one to see it, hold to pick several, then Put back or Delete for good.
- **A photo is missing**: check Settings › Folders and albums (left-out and hidden folders), or More › Look again for new photos.
- **Plenty Connect** never backs up your photos. To keep copies, copy your phone's DCIM and Pictures folders somewhere safe.
- **Something wrong, or an idea?** Settings (the cog at the top) › Send feedback: email support@plentysoftware.org, or [open an issue](https://github.com/plentysoftware/plenty-gallery/issues/new).

### Every Plenty app

The same in every app, so you only learn it once. Also on [the help page](https://apps.plentysoftware.org/help/).

**Getting started**

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

There isn't one. Every Plenty app is free and open source (GPL-3.0): no ads, no account, no analytics, no tracking and nothing to pay for. The code is all on GitHub for anyone to read and check.

</details>

<details>
<summary><b>Do I need a server or an account?</b></summary>

No. Every app works fully on its own phone, offline. **Plenty Connect** is an optional server you can run at home so your phones and your household stay in step and backed up. Nobody needs an account anywhere.

</details>

<details>
<summary><b>Which Android do I need?</b></summary>

Android 8 or newer, on any phone or tablet. No Google Play services needed, so they run on GrapheneOS, CalyxOS, /e/OS and LineageOS too.

</details>

<details>
<summary><b>How do I get updates?</b></summary>

If you installed from the [Plenty F-Droid repo](https://apps.plentysoftware.org/), F-Droid (or Droid-ify, Neo Store) updates them for you. With Obtainium, use the **Add to Obtainium** button on each app's page. From GitHub, download the newest APK from the app's releases and open it: it installs over the old one and keeps everything.

</details>

<details>
<summary><b>Why is it called "beta"?</b></summary>

Versions starting with 0 (like 0.9.0) are beta releases: they work, and people use them every day, but expect the odd rough edge and keep a backup of anything important. Version 1.0 means the app is finished and checked on real phones.

</details>

<details>
<summary><b>Android says the app is from an unknown source, or blocks a setting</b></summary>

That's normal for apps not from the Play Store. Allow your app store (or browser) to install apps when Android asks. On Android 13 and newer, some settings (like being the default phone app, or reading notifications) are blocked for side-loaded apps until you allow them: open **Settings › Apps ›** the app, tap the three dots at the top right, then **Allow restricted settings**, and confirm with your screen lock.

</details>

<details>
<summary><b>I had the apps before December 2026, and now there are two of each</b></summary>

The apps moved to Plenty Software, so each one has a new app ID (`org.plentysoftware.…`; it was `family.plenty.…`) and Android treats it as a new app. Install the new one, bring your things across (join Plenty Connect again, or **Move your data** in the old app and bring it in on the new one), check everything is there, then uninstall the old one. If you used the F-Droid repo, remove the old repo and add the new one: the fingerprint is the same.

</details>

**Your data**

<details>
<summary><b>Where is my data kept? Is any of it sent anywhere?</b></summary>

On your phone. It only leaves when you send it: to your own Plenty Connect server, an account you added (like Nextcloud or Jellyfin), or a person you share with. There is no analytics, crash reporting or advertising ID in any Plenty app.

</details>

<details>
<summary><b>How do I back up?</b></summary>

Open **Settings › Backups and moving**. **Export everything** saves one file with all your data, settings and look, locked with a password if you like: keep it somewhere safe, like a USB stick or a cloud folder. Some apps (Notes, To Do and others) also make automatic backups to a folder you pick. With Plenty Connect, your things are on your server too, and the server backs itself up every night.

</details>

<details>
<summary><b>How do I move to a new phone?</b></summary>

**With Plenty Connect:** install the apps on the new phone and join (scan the QR code in the Plenty Connect app and tap **Join all my apps**, or answer **Use Plenty Connect?** when an app starts for the first time). Everything of yours comes straight down.

**Without a server:** on the old phone, open **Settings › Backups and moving › Move your data › Send to a phone nearby**. On the new phone, open the same app, then **Move your data › Scan another phone's code**. Both phones need the same Wi-Fi (or one phone's hotspot). It's encrypted and goes straight from phone to phone. Or save a file on the old phone and bring it in on the new one.

</details>

<details>
<summary><b>Does bringing something in replace what I have?</b></summary>

No. Bringing things in always adds: anything with the same name is kept twice rather than written over, and nothing you have is removed. With **Export everything**, you tick exactly what comes back.

</details>

<details>
<summary><b>I deleted something by mistake</b></summary>

Look in the app's **Recycle bin** (in Settings, or the app's menu): deleted things wait there for 30 days. With Plenty Connect, an admin can also put back anything deleted in the last 30 days from **Recently deleted** on the server's web page or in the Plenty Connect app, and it comes back on every phone it was on.

</details>

<details>
<summary><b>What does the backup password do? I forgot it.</b></summary>

It locks every automatic backup, so a copied backup is no use to anyone else. It's kept sealed by your phone's secure hardware. If you forget it, backups made with it can't be opened: nobody (us included) can get it back. Set a new one and make a fresh backup straight away.

</details>

**Plenty Connect (optional)**

<details>
<summary><b>How do I join my household's server?</b></summary>

Easiest: install the **Plenty Connect** app, scan the QR code from the server's web page (**Add a device**), then tap **Join all my apps**. Every Plenty app on the phone joins as you. Apps installed later ask **Use Plenty Connect?** when they start, or say **Welcome back**: one tap and they're in. You can also join one app on its own from its **Settings › Plenty Connect › Scan the QR code**.

</details>

<details>
<summary><b>How do I share something with my family?</b></summary>

Join Plenty Connect first. Then open the list, calendar, note, card or recipe and tap **Share** (**Who sees it**), and choose **Shared with family**: **Everyone in the household** or the people you pick, each able to edit or view only. (**On your account** keeps it to yourself on all your phones; **This phone only** keeps it off the server altogether.) You stay the owner: only you can change who it's shared with, or delete it. Taking a share away takes it off their phones. Without a server, you can still send one thing to a phone nearby with a QR code.

</details>

<details>
<summary><b>Something shared with me says "View only"</b></summary>

Whoever shared it chose view only. Ask them to change you to **Can edit**.

</details>

<details>
<summary><b>How do I stop syncing, or leave the server?</b></summary>

In the app's **Settings › Plenty Connect**: **Disconnect this app** stops only that app (your data stays on the server). **Leave the server** takes you off on every phone: choose to keep your data on the server, or have it deleted in 30 days. What's on your phones stays on your phones either way.

</details>

<details>
<summary><b>Is it safe? Who can see my things on the server?</b></summary>

Only you, and the people you share with. The link between phone and server is encrypted (even at home), the data is encrypted on the server's disk, and each app signs every request with its own key. Admins run the server, but each person has their own space.

</details>

<details>
<summary><b>Where do I find the full guide?</b></summary>

The [Plenty Connect guide](https://github.com/plentysoftware/plenty-connect/blob/main/docs/guide.md) covers setting the server up, people and admins, passphrases, phones, sharing, backups, updates, Home Assistant and getting to it away from home.

</details>

**Settings and privacy**

<details>
<summary><b>How do I lock the app?</b></summary>

Open **Settings › Privacy and security › App lock** and choose fingerprint or face, a PIN or a pattern, and how long it stays unlocked after you leave it. The PIN and pattern are kept on the phone as a salted hash. Turn on **Hide from screenshots** there too: it also blanks the app's preview in your recent apps.

</details>

<details>
<summary><b>Every app's settings are in the same order</b></summary>

On purpose: **Search settings**, then the app's own settings, **Make it yours** (colours, dark mode, text size), **Notifications**, **Plenty Connect**, **Backups and moving**, **Privacy and security**, and **Help and About**.

</details>

<details>
<summary><b>Can I copy my look and settings to another app or phone?</b></summary>

Yes: **Settings › Backups and moving › Save my settings to a file**, then bring the file in on the other phone. It holds settings only (colours, layout, accessibility), never your data or anything secret. **Reset settings** puts every setting back without touching your data or app lock.

</details>

<details>
<summary><b>Reminders or notifications come late, or not at all</b></summary>

Some phones close apps in the background to save battery. In the app's settings, allow **Alarms and reminders** if it asks, turn notifications on, and set the app's battery use to **Unrestricted** (**Settings › Apps ›** the app **› Battery**). [dontkillmyapp.com](https://dontkillmyapp.com/) has steps for each phone brand.

</details>

**Problems and ideas**

<details>
<summary><b>The app closed unexpectedly</b></summary>

Sorry about that. The next time you open it, it says so and offers **Copy details**. Those details stay on your phone: nothing is sent anywhere. Paste them into a GitHub issue (or **Settings › Help and About › Send feedback**) and we'll fix it.

</details>

<details>
<summary><b>How do I report a problem or suggest something?</b></summary>

Open an issue on the app's GitHub page (**Issues › New issue**): say what you did, what you expected and what happened, with your app and Android versions. Or email [support@plentysoftware.org](mailto:support@plentysoftware.org). Security problems: please follow the app's **SECURITY.md** instead of a public issue.

</details>

<details>
<summary><b>Can I help?</b></summary>

Yes: report bugs, suggest ideas, or send a pull request. Every app builds with Android Studio from its GitHub repo (see **Build** on its page).

</details>

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-gallery/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Credits

Built on [Fossify Gallery](https://github.com/FossifyOrg/Gallery), [Fossify Commons](https://github.com/FossifyOrg/Commons), [Android Image Cropper](https://github.com/CanHub/Android-Image-Cropper) and [Image Toolbox (the editor's ideas, written again)](https://github.com/T8RIN/ImageToolbox) (GPL-3.0). Thank you to the Fossify team and everyone who worked on Simple Mobile Tools before them.

| Also uses | Licence |
|---|---|
| [Glide](https://github.com/bumptech/glide) | BSD, MIT and Apache-2.0 |
| [Media3 ExoPlayer, Transformer and Effect](https://github.com/androidx/media) | Apache-2.0 |
| [NextLib](https://github.com/anilbeesetti/nextlib) (FFmpeg's decoders for Media3) | GPL-3.0 |
| [FFmpeg](https://ffmpeg.org) and [dav1d](https://code.videolan.org/videolan/dav1d) (in NextLib) | LGPL-2.1+ and BSD-2-Clause |
| [Android Image Cropper](https://github.com/CanHub/Android-Image-Cropper) | Apache-2.0 |
| [AndroidPhotoFilters](https://github.com/Zomato/AndroidPhotoFilters) | Apache-2.0 |
| [Subsampling Scale Image View](https://github.com/davemorrissey/subsampling-scale-image-view) | Apache-2.0 |
| [Room](https://developer.android.com/jetpack/androidx/releases/room) | Apache-2.0 |

And the libraries in every Plenty app (Android Jetpack, Material Components, Glide, ZXing and more): [every one, with its licence](https://apps.plentysoftware.org/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Your data stays on your phone, and on your own Plenty Connect server if you join one.

## Part of Plenty Apps

<p align="center"><a href="https://apps.plentysoftware.org/"><img src="https://apps.plentysoftware.org/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://apps.plentysoftware.org/talk/"><img src="https://apps.plentysoftware.org/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://apps.plentysoftware.org/phone/"><img src="https://apps.plentysoftware.org/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://apps.plentysoftware.org/messages/"><img src="https://apps.plentysoftware.org/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://apps.plentysoftware.org/contacts/"><img src="https://apps.plentysoftware.org/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://apps.plentysoftware.org/calendar/"><img src="https://apps.plentysoftware.org/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://apps.plentysoftware.org/notes/"><img src="https://apps.plentysoftware.org/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://apps.plentysoftware.org/to-do/"><img src="https://apps.plentysoftware.org/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://apps.plentysoftware.org/clock/"><img src="https://apps.plentysoftware.org/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://apps.plentysoftware.org/calculator/"><img src="https://apps.plentysoftware.org/brand/icons/calculator.svg" width="52" alt="Plenty Calculator" title="Plenty Calculator"></a> <a href="https://apps.plentysoftware.org/voice-recorder/"><img src="https://apps.plentysoftware.org/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://apps.plentysoftware.org/wallet/"><img src="https://apps.plentysoftware.org/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://apps.plentysoftware.org/music/"><img src="https://apps.plentysoftware.org/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://apps.plentysoftware.org/recipes/"><img src="https://apps.plentysoftware.org/brand/icons/recipes.svg" width="52" alt="Plenty Recipes" title="Plenty Recipes"></a> <a href="https://apps.plentysoftware.org/files/"><img src="https://apps.plentysoftware.org/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://apps.plentysoftware.org/weather/"><img src="https://apps.plentysoftware.org/brand/icons/weather.svg" width="52" alt="Plenty Weather" title="Plenty Weather"></a> <a href="https://apps.plentysoftware.org/warranty/"><img src="https://apps.plentysoftware.org/brand/icons/warranty.svg" width="52" alt="Plenty Warranty" title="Plenty Warranty"></a> <a href="https://apps.plentysoftware.org/mail/"><img src="https://apps.plentysoftware.org/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://apps.plentysoftware.org/maps/"><img src="https://apps.plentysoftware.org/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://apps.plentysoftware.org/plants/"><img src="https://apps.plentysoftware.org/brand/icons/plants.svg" width="52" alt="Plenty Plants" title="Plenty Plants"></a> <a href="https://apps.plentysoftware.org/connect/"><img src="https://apps.plentysoftware.org/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://apps.plentysoftware.org/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
