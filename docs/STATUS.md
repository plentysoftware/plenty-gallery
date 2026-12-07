# Plenty Gallery: status

## Version

0.20.2 (beta), December 2026, on branch `p3-gallery-parcels` (not yet released). Shared code: plenty-apps 807f0c0.

## What it does now

Fossify Gallery with the Plenty look: folders and albums, editor (photos and video), recycle bin, motion photos; photos and videos sent to family through Plenty Connect as sealed parcels; settings sync (never the photos).

## In 0.20.2

- Sending to family seals the photos and videos on this phone (the same sealing as Plenty Files), streamed, up to 2 GB a send: one zip, sealed once, one parcel for each person. The server never sees the photos or their names.
- Waiting parcels: a notice when someone sends photos, then **Waiting for you** (⋮ menu, or the notice) to Save or Turn down. Nothing downloads without a tap. Saved in Pictures › Plenty Gallery › sender; the parcel is taken off the server after saving.
- Phones without the new Gallery (no inbox key on the server) get the older family share; the share screen says who.
- Gallery's inbox key is its own (`app: "gallery"`), private half in the Android Keystore; never synced or exported.

## Held (waiting for Declan's go)

- Nothing.

## Known issues

- None known. See the latest screens report for checker noise.
- Sealing needs free room in the cache for one sealed copy of the send (checked first, with a plain message).
- Big sends go only at home or over https (the shared client's rule for streams).

## Click-test first

- Send a big video (and a few photos) to another phone with the new Gallery: notice, Waiting for you, Save, then the photos are in Pictures › Plenty Gallery › your name.
- Send to someone on 0.20.1: they still get the photos (older way), and the share screen names them.
- Turn down a waiting parcel; check the server's waiting count drops.
- Settings › Plenty Connect › leave and rejoin, then send again.

## For the Plenty Connect chat

- plenty-apps (optional): one shared copy of `Parcel`/`ParcelClient` and a Keystore secret store for Files and Gallery to use.
- plenty-fdroid: Gallery's `apps.py` text ("sealed so your server can't see them"; "Waiting for you"; 2 GB) and a new share-screen screenshot; README regenerated from there.
- plenty-connect: nothing needed.
