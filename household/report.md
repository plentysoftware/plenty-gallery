# Household check: org.plentysoftware.gallery.debug

## Problems

None found.
Screen: normal, 1080x2400


## Plenty Connect app first


![Plenty Connect app: joined](shots/001-plenty-connect-app-joined.png)  
Plenty Connect app: joined

- the Plenty Connect app joined the test household


## light


![light: first open 1](shots/002-light-first-open-1.png)  
light: first open 1

![light: first open 2](shots/003-light-first-open-2.png)  
light: first open 2

![light: first open 3](shots/004-light-first-open-3.png)  
light: first open 3

![light: main screen](shots/005-light-main-screen.png)  
light: main screen

![light: tab Photos, tab 1 of 4](shots/006-light-tab-photos-tab-1-of-4.png)  
light: tab Photos, tab 1 of 4

![light: tab Albums, tab 2 of 4](shots/007-light-tab-albums-tab-2-of-4.png)  
light: tab Albums, tab 2 of 4

![light: tab Favourites, tab 3 of 4](shots/008-light-tab-favourites-tab-3-of-4.png)  
light: tab Favourites, tab 3 of 4

![light: tab Settings, tab 4 of 4](shots/009-light-tab-settings-tab-4-of-4.png)  
light: tab Settings, tab 4 of 4

![light: top bar More](shots/010-light-top-bar-more.png)  
light: top bar More

![light: settings](shots/011-light-settings.png)  
light: settings

![Settings > Viewing photos, 4 across](shots/012-settings-viewing-photos-4-across.png)  
Settings > Viewing photos, 4 across

- Settings > Viewing photos, 4 across: opened a new screen or dialog

![Settings > Videos and live photos, Live photos play](shots/013-settings-videos-and-live-photos-live-photos-play.png)  
Settings > Videos and live photos, Live photos play

- Settings > Videos and live photos, Live photos play: opened a new screen or dialog

![Settings > Editing, Save a copy](shots/014-settings-editing-save-a-copy.png)  
Settings > Editing, Save a copy

- Settings > Editing, Save a copy: opened a new screen or dialog

![Settings > Folders and albums](shots/015-settings-folders-and-albums.png)  
Settings > Folders and albums

- Settings > Folders and albums: opened a new screen or dialog

![Settings > Hidden folders](shots/016-settings-hidden-folders.png)  
Settings > Hidden folders

- Settings > Hidden folders: opened a new screen or dialog

![Settings > Hidden folders > Add folder](shots/017-settings-hidden-folders-add-folder.png)  
Settings > Hidden folders > Add folder

- Settings > Hidden folders > Add folder: opened a new screen or dialog

![Settings > About Hidden folders](shots/018-settings-about-hidden-folders.png)  
Settings > About Hidden folders

- Settings > About Hidden folders: opened a new screen or dialog

![Settings > Make it yours](shots/019-settings-make-it-yours.png)  
Settings > Make it yours

- Settings > Make it yours: opened a new screen or dialog

![Settings > Accessibility](shots/020-settings-accessibility.png)  
Settings > Accessibility

- Settings > Accessibility: opened a new screen or dialog

![Settings > Language and region](shots/021-settings-language-and-region.png)  
Settings > Language and region

- Settings > Language and region: opened a new screen or dialog

![Settings > Notification settings](shots/022-settings-notification-settings.png)  
Settings > Notification settings

- Settings > Notification settings: opened a new screen or dialog

![Settings > Plenty Connect](shots/023-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen or dialog

![Settings > Your data](shots/024-settings-your-data.png)  
Settings > Your data

- Settings > Your data: opened a new screen or dialog

![Settings > Recycle bin](shots/025-settings-recycle-bin.png)  
Settings > Recycle bin

- Settings > Recycle bin: opened a new screen or dialog

![Settings > Recycle bin > More](shots/026-settings-recycle-bin-more.png)  
Settings > Recycle bin > More

- Settings > Recycle bin > More: opened a new screen or dialog

![Settings > About Recycle bin](shots/027-settings-about-recycle-bin.png)  
Settings > About Recycle bin

- Settings > About Recycle bin: opened a new screen or dialog

![Settings > Privacy and security](shots/028-settings-privacy-and-security.png)  
Settings > Privacy and security

- Settings > Privacy and security: opened a new screen or dialog

![Settings > Help](shots/029-settings-help.png)  
Settings > Help

- Settings > Help: opened a new screen or dialog

![Settings > About](shots/030-settings-about.png)  
Settings > About

- Settings > About: opened a new screen or dialog


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["Google sdk_gphone64_x86_64", "dev_yVlFoLcd.", "on", null]], "records": {}}

![reinstalled: first open 1](shots/031-reinstalled-first-open-1.png)  
reinstalled: first open 1

![reinstalled: first open 2](shots/032-reinstalled-first-open-2.png)  
reinstalled: first open 2

![reinstalled: first open 3](shots/033-reinstalled-first-open-3.png)  
reinstalled: first open 3

![reinstalled: after Use Plenty Connect](shots/034-reinstalled-after-use-plenty-connect.png)  
reinstalled: after Use Plenty Connect

- uninstalled and installed again: {"devices": [["Google sdk_gphone64_x86_64", "dev_yVlFoLcd.", "removed", "dev_Vm17q7bhx0a-"], ["Google sdk_gphone64_x86_64", "dev_Vm17q7bh.", "on", null]], "records": {}}

![reinstalled: main screen](shots/035-reinstalled-main-screen.png)  
reinstalled: main screen

![Plenty Connect page](shots/036-plenty-connect-page.png)  
Plenty Connect page

![left Plenty Connect](shots/037-left-plenty-connect.png)  
left Plenty Connect

- left and joined again: {"devices": [["Google sdk_gphone64_x86_64", "dev_yVlFoLcd.", "removed", "dev_Vm17q7bhx0a-"], ["Google sdk_gphone64_x86_64", "dev_Vm17q7bh.", "on", null]], "records": {}}
# The test household

- Declan (admin): the app on the emulator joins as him.
- Sam: shares a calendar (Sam's footy), a note (Holiday ideas) and a list (Camping gear) with Declan, can edit;
  keeps a diary note and a text to himself (Declan must not see them).
- The household: Family calendar (with Dinner at Nan's), School terms (a calendar link, from the server),
  Groceries list, a Wi-Fi note (view only), Aunty May (a family contact), a library card in Wallet.
- Declan's old phone (removed from the server): one of each thing for every app, "From your old phone (…)". They must come back.
- Declan's work phone (still on the server): one of each, "From your other phone (…)". They stay that phone's.
- Recordings (with their audio): one from the old phone, one from the work phone, and "Sam's voice memo" shared with Declan, view only.
- Recipes: a meal on the plan with each recipe. Warranty: a warranty. Plants: a home with a plant in it. Files: Declan's settings with two clouds, from the old phone.
- Talk: a contact, a call and a text from each phone (and the same for Contacts, Phone and Messages on their own).

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: TEST-HOUS-EHLD
Plenty Connect 0.16.0 on port 8787, data in /tmp/household-LI5Oi0
```
