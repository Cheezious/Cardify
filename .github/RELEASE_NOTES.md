Cardify plays the music on a music card (the kind with a microSD card in it), or any music folder.

**What's new in 0.2.19**

- **Scrolling the speed popup stays where you scroll.** The list kept jumping back to the speed that is selected while you tried to scroll it; it now scrolls to the current speed only on the first frame it opens, and leaves your scrolling alone after that.

**What was in 0.2.18**

- **Cardify opens again on macOS.** Since 0.2.14 the window never appeared and macOS said Cardify was not responding: the speed popup in the player bar read its own state inside the lock it was taking, and the app waited on that lock forever before showing the window. It is fixed, and the window opens at once again. The background card reading from 0.2.17 (the Reading page and the card checked on its own thread) is still there.

**What was in 0.2.17**

- **No more "not responding" on macOS.** Opening a card, and anything that checked on the card while Cardify was open, read it from the window's own thread; a slow card, one with thousands of songs, or one going to sleep could freeze the window until macOS called it "Not responding". Reading the card, checking for it and watching for new songs now happen in the background, with a **Reading** page while a big card loads, the Wrapped counts are kept instead of reread every frame, and the Spotify cover for a linked playlist is downloaded off the window's thread. Windows, Linux and Android get the same smoother loading.

**What was in 0.2.16**

- **The web version also installs on Android.** Open https://cheezious.github.io/Cardify/ in Chrome, tap the menu and choose **Add to home screen** or **Install app** (when Chrome offers it, the gear menu also has **Install Cardify on this device**), then open Cardify from the home screen and pick your card as on the iPhone. The home screen icon now comes in every size Android asks for. The Android APK below still has the full player with videos, Spotify and the visualizers; the web version is for a phone where you would rather not install anything.

**What was in 0.2.15**

- **Cardify on iPhone and iPad, in the browser.** Open https://cheezious.github.io/Cardify/ in Safari, tap Share and choose **Add to Home Screen**, then open Cardify from your home screen and pick your card folder (or your music files). Like the data file in Sonic 3 A.I.R.'s web port, your songs are copied into the app's storage on the device once, so you do not pick them again. It plays the songs, albums, playlists, likes and recently played from your card, with search, shuffle, repeat and the speed slider from 0.25x to 5x (with the popup list), remembers the last song and where it was, and the gear's **Save cardify.txt** writes your likes and playlists back in the card's own file to put on the card again. Nothing is uploaded. Music videos, Spotify, the visualizers and DJ mode are not part of the web version; the packages below are unchanged. `Cardify-web-0.2.15.zip` is the same page to host yourself.

**What was in 0.2.14**

- **The speed popup is back.** The speed shown beside the slider is a menu again, now listing every speed the slider can set: 0.25x to 5x in 0.025 steps (1x, 1.025x, 1.05x, 1.075x, 1.1x and so on). It opens at the speed you are on, and clicking one sets it straight away; the slider still works as before.
- **The progress bar trusts the real length.** On files whose tags and decoder disagree about how long they are, dragging near the end (or holding Forward) could end the song and jump to the next one. The bar, the 5-second skip and the DJ timeline now use the shorter length the number keys already used, and show it as the total.
- **Smaller fixes.** Full screen on the Visualizer page now fullscreens its popped-out or picture-in-picture window too; removing the last card stops a video playing from it; crossing into a new year keeps the finished year's play counts in Most played; suggestions are only worked out when the Made For You page is open, so a big card no longer pauses at each track change.

**What was in 0.2.13**

- **Finer speed steps.** The speed slider now steps in 0.025, so speeds like 1.025x, 1.05x and 1.075x can be picked, and the number beside it shows three decimals when they matter. The speed saved on the card keeps three decimals too.
- **Covers picked from another song stay put.** A cover picked from another song used to go back to the song's own cover after Cardify restarted, and Save cover saved the song's own picture instead of the borrowed one. Picks now resolve to the file that carries the picture, and songs borrowing a cover follow it when the song it came from gets a new one.
- **Spotify linking stays on its card.** If you linked a playlist and opened another card before Spotify answered, the playlist, its cover and its link were written onto the new card; the answer now belongs to the card it was asked for, and a playlist deleted while Spotify was being asked is not brought back.
- **Smaller fixes.** Add all to playlist on the Made For You page saves straight away; Remove icon deletes the copied icon from the card again; closing a full-screen music video leaves full screen properly; switching cards stops a video from the old card; the Spotify sign-in gives up after five minutes instead of leaving Sign in disabled; the player bar shows the right status after dropped songs and when a card opens with a remembered song.

**What was in 0.2.12**

- **Speed is a slider.** Beside the volume, the playback speed is now a slider from 0.25x to 5x in 0.05 steps, with the current speed shown next to it; any speed in that range can be dragged to, not only the ten values the list had.
- **The volume is remembered.** Cardify opens at the volume level you left it at, saved in `.card-player-style` with the other settings.

**What was in 0.2.11**

- **Save a cover as a picture.** On an album page, press Save cover... beside Play and Shuffle; on a song, open `•••` > Cover and choose Save this cover as a picture.... Cardify writes the picture it shows to wherever you pick on your computer, in its own format (png, jpg and so on), named after the album or song.
- **Enter in New playlist works.** Typing a name in the sidebar's New playlist box and pressing Enter did nothing; it now makes the playlist.
- **Closing with the card out no longer loses data.** Quitting while the card was unplugged wrote a stray copy of just the last song, which, once the card was back, replaced the card's playlists, likes and counts. Nothing is saved while the card is out; a locked card still writes its spare copy.
- **Deleting a playlist removes its copied picture from the card again.**

**What was in 0.2.10**

- **Edit details, written into your files.** In any song's `•••` menu, Edit details... opens a window with its title, artist and album, and a picture to choose as its cover. Save writes them into the song's own file on the card, so Cardify and every other player show the same; an empty box removes that tag, and the cover replaces the art the file carried.
- **Edit album.** On an album page, `•••` > Edit album... changes the album's name and cover in the files of every song on it, leaving each song's own title and artist alone.
- **The speed comes back too.** Cardify now remembers the playback speed with the last song: the card opens at the speed you were playing at, and picking a speed saves it straight away.

**What was in 0.2.9**

- **Picks up where you left off.** The song that was in the player bar when you closed Cardify is back there the next time the card opens, paused at the same place in the progress bar: press Play and it carries on from there. The song and the place are kept on the card, in `last.txt` inside `cardify.txt`, so each card remembers its own and they travel with it. Pausing saves the place too, and a song that had already finished starts over.
- **The Visualizer page no longer crashes on Previous.** With a visualizer of your own in the list, clicking the left arrow from the first built-in closed the app; Next from the last built-in did the same. Both now switch as they should.

**What was in 0.2.8**

- **Removing the open card takes it off the list.** Right-click the card that is open under Cards and choose Remove from the list. Before, Cardify opened the next card but left the removed one listed.
- **Typing no longer sets the player off.** In the song search of Add a music video, the Spotify Client ID box in Settings and the visualizer editor, a space paused the song, a digit jumped in it, and the arrow keys could not move the cursor in the editor. Those keys now stay with the box you are typing in, and Cmd or Ctrl with the arrow keys moves the cursor in any text box instead of changing the song or the volume.
- **Switching cards starts clean.** The progress bar no longer shows the last song's total time with nothing playing, the media controls show the new song's title, and a song on the next card with the same file name no longer inherits the DJ marks A and B.
- **Listening time counts in fullscreen.** Plays and minutes in Wrapped are counted while the visualizer or a video is full screen.
- **Spotify sign-in keeps working** when Spotify hands back a new refresh token while a playlist is linked.

**What was in 0.2.7**

- **Android updates install over the last version.** Every Android APK used to be signed with a key made for that build only, so Android would not install one over another. Every build now uses the same Cardify release key, and from this version on each new APK updates the one before it. If 0.2.6 or earlier is on the phone, uninstall it once before installing this one.

**What was in 0.2.6**

- **Cards in the sidebar.** Any number of memory cards and music folders are listed under Cards. Click one to open it, right-click it for Open or Remove from the list (the music stays where it is), and Add a card or folder... adds another. The list is saved in `.card-player-card` in your home folder.
- **Headset Next and Previous change the song** instead of skipping 5 seconds. Rewind and fast forward still skip 5 seconds, and a position sent by the system (MPRIS on Linux, the Windows media controls) jumps there.
- **Pulling out a card clears its data.** Plugging in a different card no longer shows the first card's likes, plays and labels against the new card's songs.

**What was in 0.2.5**

- **DJ mode.** A page of its own, in the sidebar under Discover (or View > DJ Mode, Cmd or Ctrl+Shift+D): a timeline of the song you are playing. Type a time like `1:24.5` and press Add, or press Now to take where the song is, and every timestamp is drawn on the timeline and listed below, one click to jump to it. Mark A and Mark B where a part starts and ends, and Repeat plays that part again and again; parts are saved per song in `loops.txt`, timestamps in `cues.txt`, both inside the card's `cardify.txt`, so a chorus or a beat is still there next time the card is opened.

**What was in 0.2.4**

- **Podcasts in the sidebar.** Library has a Podcasts row with its own violet mark, and a page listing every episode. Mark a song as an episode from its `•••` menu; the page has Play all and Shuffle.
- **The `•••` menu no longer gets in your way.** Genre, Move to another album and Cover used to open the moment the pointer crossed them, so going down the menu to the video items or Podcast was blocked by them. They now open only when you click their arrow, right under the row, and close again on a second click.
- **Podcast label (0.2.1).** A song can be marked as a podcast: the letter P joins its label, beside any rating letters.

**What was in 0.2.0**

- **A new look.** Studio (black, violet and green, with a green accent) is the default for a new install, beside Aurora, Ember, Mono (black and white) and the classic themes. Panels are liquid glass over a blurred background: the theme's gradient, the playing song's album art, one colour, or pictures you upload to Cardify's own gallery, each in colour or black and white. Settings (the gear) sets the theme, the accent colour, the background, glass, blur and dim, and has tabs for Spotify, music videos and tags.
- **Visualizer.** 31 visualizers driven by the song that is playing, on their page, full screen, in their own window or as picture in picture. Particle sphere is the glowing sphere of dots from music channels.
- **Your own visualizers.** Press + on the Visualizer page to make one from your logo, your picture and your colours, or to add a shader, including code pasted from Shadertoy.
- **Music videos play properly.** Inside the app, at their own size, frame rate and orientation, in step with their sound, through Cardify's own LGPL FFmpeg, which every package now carries. Send one to its own window, picture in picture or full screen, or play just its sound.
- **Drag and drop, mini player, one file.** Drop songs, a folder or a video onto the window. The mini player is just the player bar, on top of other windows. Everything Cardify saves on a card is in one `cardify.txt`.
- **Every script.** Korean, Japanese, Chinese and other scripts show in their own letters.
- **Android.** An APK for Android 8 and newer. Allow it to read your music, then Open card lists the phone's storage and memory cards. Songs, playlists, the visualizer and every theme work; music videos are desktop only for now.
- **Real installers and menus.** A .dmg, a Windows setup and .msi, a .deb and an AppImage, plus portable builds for Windows and Linux. The menus are in the macOS menu bar, and in Cardify's own title bar on Windows and Linux.
- **Liquid Glass**, by the original author: a theme that puts Apple's own glass behind the window on macOS 26 and later, with see-through panes floating on it. Elsewhere it falls back to Cardify's painted glass.
- Linux no longer crashes when playing a song on a desktop without a session D-Bus. Media keys work on Windows.

**Which file is for my computer?**

| Your computer | File |
| --- | --- |
| Mac with Apple silicon (M1 or newer) | `Cardify-0.2.19-macos-arm64.dmg` |
| Windows PC | `Cardify_0.2.19_x64-setup.exe` (or the `.msi`) |
| Windows PC, nothing installed | `Cardify-0.2.19-windows-x64-portable.zip` |
| Linux PC (Debian, Ubuntu, Mint, Pop!_OS) | `cardify_0.2.19_amd64.deb` |
| Linux PC (most others) | `cardify_0.2.19_x86_64.AppImage` |
| Linux PC, nothing installed | `Cardify-0.2.19-linux-x64.tar.gz` |
| Android phone or tablet (Android 8 or newer) | `Cardify-0.2.19-android.apk` (or the web version in Chrome) |
| iPhone or iPad | https://cheezious.github.io/Cardify/ (web version, nothing to install) |

**The first time on a Mac.** Cardify is signed ad hoc, not by Apple, so macOS may say it "can't be opened" or "is damaged". After dragging it to Applications, paste this into Terminal once:

```sh
xattr -dr com.apple.quarantine /Applications/Cardify.app
```

Or right-click the app, choose **Open**, then **Open** again (macOS 15 and later: System Settings > Privacy & Security > **Open Anyway**). Click **Allow** when it asks to read files on a removable volume.

**The first time on Windows.** SmartScreen may say "Windows protected your PC": choose **More info**, then **Run anyway**.

**The first time on Android.** Open the APK on the phone; Android asks to allow installing from your browser or Files app, then installs it. Allow Cardify to read music and audio when it asks. If Cardify 0.2.6 or earlier is already installed, uninstall it once before installing this version; after this version, new APKs install over the old one.

**On an iPhone or iPad (web version).** Open https://cheezious.github.io/Cardify/ in Safari. Tap Share, choose **Add to Home Screen**, then open Cardify from the home screen; the home screen app keeps its own storage, so set it up from there. Tap **Open card folder...** and pick your card (or **Open music files...** and pick your songs; `cardify.txt` and any `cover.jpg` in the picked folder come along). Everything is copied into the app on the device and kept there. To put your likes, playlists and last song back on the card, tap the gear, choose **Save cardify.txt**, and replace the `cardify.txt` on the card with the saved one. The speed range depends on the browser (iPhone Safari may stop at 2x); the volume buttons on the device set the volume.

**On an Android phone (web version).** The same page works in Chrome: open https://cheezious.github.io/Cardify/, tap the menu and choose **Add to home screen** or **Install app** (or, when Chrome offers it, **Install Cardify on this device** in the gear menu), then open Cardify from the home screen and tap **Open card folder...** or **Open music files...**. The Android APK above is the full player with videos, Spotify and the visualizers; the web version is for a phone where you would rather not install an APK.

**FFmpeg.** Music videos are played by FFmpeg, built LGPL-2.1-or-later from the source attached here (`ffmpeg-<version>.tar.xz`), with its licence in `FFmpeg-LGPL-2.1.txt` and beside the programs in every package. `SHA256SUMS.txt` lists every file's checksum.

**Building it yourself:** `./cardify_oc_install`, then `./build_app` (on Windows `cardify_oc_install.bat` and `build_app.bat`). See the README.
