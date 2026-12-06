# Plenty Gallery: status

## Version

0.20.1 (beta), December 2026. Shared code: plenty-apps 807f0c0.

## What it does now

Fossify Gallery with the Plenty look: folders and albums, editor (photos and video), recycle bin, motion photos; photos shared with family through Plenty Connect; settings sync (never the photos).

## In 0.20.1

- The hidden-folder lock (protection, hash, type), temporary and path keys are `phoneOnly` in the shared Prefs file (before, only GallerySync's own filter kept them off the server; Move and phone sync carried them).
- A refused settings record gives the server's reason.
- Shared code 807f0c0; Screens (now all six variants, not only normal and large text) and Household run on p3-* branches.

## Held (waiting for Declan's go)

- Photo shares as Files-style parcels (streamed, so big videos work): to outline for Declan before any work.

## Known issues

- None known. See the latest screens report for checker noise.

## Click-test first

- Empty the bin, then check Gallery is still joined to Plenty Connect.
- Lock hidden folders, Move to a new phone: the new phone isn't locked.

## For the Plenty Connect chat

- Parcels for photo shares would need the server's parcel API from Gallery (it exists for Files).
