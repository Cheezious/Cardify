# Changelog

## 0.2.19

### Fixed
- Scrolling the speed popup no longer jumps back to the speed that is selected on every frame. The list now scrolls to the current speed only on the first frame it opens and then leaves your scrolling alone.

## 0.2.18

### Fixed
- On macOS the window never appeared and macOS said Cardify was not responding. Since 0.2.14 the player bar's speed popup read the popup state inside the same egui context lock it was about to take, and egui's lock cannot be taken twice on one thread, so the first frame waited forever before the window was shown. The popup's state is now read before the lock is taken, and the window opens at once again. The background card reading added in 0.2.17 stays.

## 0.2.17

### Fixed
- On macOS, Cardify no longer goes "not responding" (the spinning beachball and the spinning wait cursor) while opening a card or while sitting open. Reading a card, checking whether the card or another listed card is connected, watching for songs added or removed, and the Wrapped and Most played counts on the Wrapped page all touched the card from the window's own thread, so a slow or sleeping card froze the window. They now run on threads of their own, and the page says "Reading" with a spinner while a big card is read. The Spotify cover a linked playlist brings is downloaded off the window's thread too, and a cover fetched for a card that is no longer open is cleaned up rather than left behind.

## 0.2.16

### Improved
- The web version works on Android phones too: in Chrome, open https://cheezious.github.io/Cardify/ and choose Add to home screen or Install app from the menu, or Install Cardify on this device from the gear menu when Chrome offers it. The home screen icon now comes in 192, 256 and 512 pixel sizes, and the welcome screen and gear menu tell Android and iPhone users how to add it. The Android APK in the release is still the full player; the web version is for phones without it.

## 0.2.15

### New
- Cardify for the web, made for iPhone and iPad: https://cheezious.github.io/Cardify/ . Open it in Safari, add it to the home screen, and pick your card folder (or your music files). Its songs, covers and the card's cardify.txt are copied into the app's storage on the device, so they are only picked once. It plays the songs, albums, playlists, likes and recently played from the card, with search, shuffle, repeat and the speed slider and popup, remembers the last song and where it was, and the gear's Save cardify.txt writes your likes and playlists back in the card's own file. The web version is a small player of its own in `web/` (HTML and JavaScript, nothing to build), published by `.github/workflows/web.yml`; the release also carries `Cardify-web-0.2.15.zip` to host it yourself. Music videos, Spotify, the visualizers and DJ mode stay on the desktop and Android apps.

## 0.2.14

### Improved
- The speed popup is back beside the speed slider: the speed shown next to the slider is now a menu that lists every speed the slider can set, from 0.25x to 5x in 0.025 steps (1x, 1.025x, 1.05x, 1.075x, 1.1x and so on), opening at the speed you are on. Clicking one sets it straight away, and the slider still sets any speed too.

### Fixed
- The Full screen button on the Visualizer page now also fullscreens the visualizer's own window when it is popped out or in picture in picture; before, it only flipped the button to "Shrink" without resizing the window.
- Removing the only card from the list stops a music video playing from it instead of leaving it playing with no card open.
- Crossing into a new year with Cardify left open keeps the finished year's play counts in Most played and suggestions instead of dropping them to zero until the next launch.
- Dragging the progress bar near the end of a file whose tag and decoder disagree about its length no longer ends the song and moves to the next one. The bar, the 5-second skip and the DJ timeline now trust the shorter length the number keys already used, and show it as the total.
- Suggestions are only worked out when the Made For You page is open, instead of at the start of nearly every song, which could pause the app for a moment on a big card.

## 0.2.13

### Improved
- The speed slider steps in 0.025 instead of 0.05, so speeds like 1.025x, 1.05x and 1.075x can be picked, and the number beside it shows three decimals when they matter. The speed saved on the card keeps three decimals too.

### Fixed
- A cover picked from another song now stays that song's cover after Cardify restarts, and Save cover saves the borrowed picture rather than the song's own. A pick pointing at a song that itself borrows its cover, or at a song no longer on the card, resolves to the right picture too.
- Adding dropped songs says how many were added instead of the message being replaced by "Refreshed: ...", and a card that opens with a remembered song shows that song's name instead of "N songs found".
- A Spotify link answer that arrives after another card was opened no longer writes the playlist, its cover and its link onto the new card, and a playlist deleted while Spotify was being asked is not brought back. A rotated sign-in token is kept even when the playlist request fails.
- "Add all to playlist" on the Made For You page saves the playlist to the card straight away.
- "Remove icon" on a playlist deletes the copied icon file from the card again.
- Closing a full-screen music video leaves full screen properly, and switching to another card stops a video playing from the old one.
- The Spotify sign-in gives up after five minutes instead of waiting forever, so Sign in works again if the browser is closed without signing in.
- A music video still being copied when another card is opened is not recorded on the new card.

## 0.2.12

### Improved
- Playback speed is a slider beside the volume, from 0.25x to 5x in 0.05 steps, with the current speed shown next to it like the volume bar. Any speed in that range can be set, not only the ten fixed values the list had.
- The volume is remembered: Cardify opens at the level you left it, saved in `.card-player-style` with the other settings.

## 0.2.11

### New
- Save a cover as a picture. On an album page, press Save cover... beside Play and Shuffle; on a song, open ••• > Cover and choose Save this cover as a picture.... Cardify writes the picture it shows to wherever you pick on your computer, in its own format (png, jpg and so on), named after the album or song.

### Fixed
- Pressing Enter in the New playlist box creates the playlist; before, the key was lost and nothing happened.
- Closing Cardify while the card is out no longer writes a stray copy of just the last song that, once the card was back, replaced the card's playlists, likes and counts. Nothing is saved until the card is back; a locked card still writes its spare copy.
- Deleting a playlist removes its copied picture from the card again.

## 0.2.10

### New
- Edit details: in any song's `•••` menu, Edit details... opens a window with its title, artist and album, and a picture to choose as its cover. Save writes them into the song's own file on the card, so Cardify and every other player show the same, and an empty box removes that tag. The cover is written into the file too, replacing the art it carried.
- Edit album: on an album page, `•••` > Edit album... changes the album's name and cover in the files of every song on it, leaving each song's own title and artist alone.
- The playback speed is remembered with the last song: the card opens at the speed you were playing at, and picking a speed saves it straight away.

## 0.2.9

### New
- Picks up where you left off. The song that was in the player bar when you closed Cardify is back there the next time the card opens, paused at the same place in the progress bar; press Play and it carries on from there. The song and the place are kept on the card, in `last.txt` inside `cardify.txt`, so each card remembers its own and they travel with it. Pausing saves the place too, and a song that had already finished starts over.

### Fixed
- Clicking Previous on the Visualizer page no longer crashes Cardify when you have a visualizer of your own; Next from the last built-in had the same crash.

## 0.2.8

### Fixed
- Removing the open card from the list under Cards now takes it off the list; before, it opened the next card but stayed listed.
- Space, the number keys and the arrow keys stay with the text box you are typing in. The song search in the Add a music video window, the Client ID box in Settings and the visualizer editor were not counted as typing, so a space paused the song, a digit jumped in it and the arrow keys could not move the cursor in the editor. Cmd or Ctrl with the arrow keys now moves the cursor in any text box instead of changing the song or the volume.
- Switching cards no longer keeps the last song's total time, DJ marks or media title, so the progress bar shows 0:00 with nothing playing and a song with the same file name on the next card does not inherit A and B.
- Listening time and play counts are counted while the visualizer or a video is fullscreen.
- Linking a Spotify playlist keeps the new refresh token when Spotify sends one, so the sign-in keeps working.

## 0.2.7

### Fixed
- Android updates install over the last version. Every APK used to be signed with a new key made for that build, so Android refused to install one over another; every build now uses the same release key, kept in `android/cardify-release.keystore`. Cardify 0.2.6 and earlier have to be uninstalled once, because the key they were signed with is gone.

## 0.2.6

### New
- Cards in the sidebar: any number of memory cards and music folders, listed under Cards. Click one to open it, right-click to open or remove it from the list (the music stays where it is), and Add a card or folder... adds another. The list is kept in `.card-player-card` in your home folder, one path per line.

### Fixed
- The Previous and Next buttons on a headset or keyboard now change the song instead of skipping 5 seconds. Rewind and fast forward still skip 5 seconds, and a position sent by the system (MPRIS, Windows) now jumps there.
- Pulling out a card now clears the old card's likes, plays, labels and the other per-card data, so plugging in a different card no longer shows the first card's numbers against its songs.

## 0.2.5

### New
- DJ mode, on its own page in Discover (Cmd or Ctrl+Shift+D, or View > DJ Mode): a timeline of the song you are playing, with timestamps on it. Type a time like `1:24.5` and press Add, or press Now to take where the song is; click a timestamp to jump there. The timestamps are kept on the card, in `cues.txt` inside `cardify.txt`.
- Repeating parts: mark A and B where a part starts and ends (Mark A here and Mark B here, or type the two times), and Repeat plays that part again and again. Parts are kept per song in `loops.txt`, so a chorus or a beat can be found again next time; each one plays from its own row.

## 0.2.4

### New
- Podcasts in the sidebar: a row in Library with its own mark (a violet tile with the arcs and the microphone) and a page listing every episode, with Play all and Shuffle. A song becomes an episode through Podcast in its `•••` menu; the P stays in `labels.txt`, so a card keeps working with every version.

### Fixed
- A song's `•••` menu no longer gets blocked on the way down. Genre, Move to another album and Cover used to open as submenus the moment the pointer crossed them, covering the video items and Podcast below. Each now opens under its own row when its arrow is clicked, and closes on a second click.

## 0.2.0

### New
- A new look: the Studio theme (black, violet and green, green accent) is the default for a new install, with Aurora, Ember and Mono (black and white) beside the classic themes. A theme you saved before still opens as saved.
- Liquid glass panels in every theme, over a blurred background: the theme's gradient, the playing song's album art, one colour from a swatch, or pictures you upload. Uploads are copied into a gallery of thumbnails (right-click one to remove it), and a Black and white switch applies to every background. Glass, blur and dim each have a slider; a light theme gets a light veil, so text stays readable.
- Settings (the gear, Cmd or Ctrl+comma, or File > Settings) with four tabs: Appearance (theme, accent colour with nine swatches or any colour, background, glass, Carousel or Row on Home, and on Linux the desktop's title bar), Spotify (sign in and link playlists), Music videos (how to add them, and which FFmpeg plays them) and Tags.
- Home opens with your card's name, Play all and Shuffle, and the recently played albums in a cover-flow carousel that loops, steps with the arrows, a swipe, a sideways scroll or a click on a side cover.
- Visualizer: 31 visualizers driven by the song that is playing, on their page, full screen, in their own window or as picture in picture. Particle sphere, a folding sphere of dots, is the one a new install opens with.
- Your own visualizers: make one from eight styles with your logo, picture, colours and movement, or add a shader file or pasted Shadertoy code, with a live preview. They can also be dropped onto the window.
- Music videos play inside the app, and their bar sends them to their own window, picture in picture, full screen or sound only.
- Drag and drop: drop songs to copy them onto the card (into any of its folders) or open the folder they came from; drop a folder to open it; drop a video to give a song its music video.
- Mini player: just the player bar, on top of other windows (Cmd or Ctrl+Shift+M, or the button at the end of the bar).
- Korean, Japanese, Chinese and other scripts draw with the computer's own fonts, and names written in decomposed form (as macOS writes file names) are shown composed.
- A card keeps everything Cardify saves in one `cardify.txt`; a card from 0.1.0 is folded into it the first time it opens. A card that can't be written to (a locked card, or Android's music folders) has its `cardify.txt` kept by Cardify on the device instead.
- Android: an APK for Android 8 and newer, phones and tablets, with the storage permission asked for on first open and a folder list for the phone's storage and memory cards. Music videos, picture pickers and media keys are not on Android yet.
- CI: every push and pull request builds the macOS, Windows, Linux and Android packages and opens the APK in an Android emulator; the packages are kept as downloads on each run, and a tag publishes them all.
- Menus: on macOS in the system menu bar; on Windows and Linux in Cardify's own title bar with minimise, maximise and close. Keyboard shortcuts for the menu items.
- The app icon on every system: the window, the Dock, the taskbar, the .exe and the Linux menu.
- Installers: a .dmg for Mac, an NSIS setup .exe, an .msi and a portable zip for Windows, and a .deb, an AppImage and a portable archive for Linux, each with Cardify's own LGPL FFmpeg.
- Root scripts: `cardify_oc_install`, `cardify` and `build_app`, with a `.bat` of each for Windows.

### Improved
- Music videos play at their own size, frame rate and orientation, with sharper pictures, and a video without sound plays to the end. Before, every video was squeezed to 640 by 360 at 24 frames a second.
- Album and playlist pages have a large cover with Play and Shuffle; song rows have a play button on the left and their actions on the right.
- Media keys work on Windows.
- Songs missing tags are listed calmly under Tags to check instead of a yellow alert in the title bar.
- The window keeps to a minimum of 980 by 640, and narrower windows fold the menus, hide the sidebar and stack the player bar rather than overlap.
- The pop-up windows share one style: a title, a close button and Esc.

### Fixed
- Linux: playing a song no longer crashes Cardify on a desktop without a session D-Bus.
- The forward 5 seconds button in the video window no longer runs past the end.
- The Linux AppImage builds again: its launcher is installed with permissions every user can run.
- The macOS build runs on GitHub's current Apple silicon machines.
- Cardify opens when no speakers or headphones are found, and says so in the player bar instead of closing.
- Android: the app opens. The APK now carries the C++ runtime its sound library needs; without it Android refused to load Cardify at all.
- Android: a refused permission request no longer stops the app, and the reason for any stop is written to the Android log under the tag Cardify.

## 0.1.1

- Liquid Glass, a theme by the original author: Apple's own glass behind a see-through window on macOS 26 and later. In 0.2.0 it sits with the other themes in Settings; on older systems, Windows, Linux and Android it uses Cardify's painted glass.
- `build.sh` installs what a Mac is missing, builds Cardify and opens it.

## 0.1.0

The first release: the card or any folder as the library, playlists and likes kept on the card, music videos, Made For You, Wrapped, Spotify links and themes.
