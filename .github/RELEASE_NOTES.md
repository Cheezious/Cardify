Cardify plays the music on a music card (the kind with a microSD card in it).

**What's new in 0.1.1**

- **Liquid Glass.** A new theme that puts Apple's glass behind the window, with see-through panes in front and the sidebar, menu bar and player floating on it. Needs macOS 26 or later for the real thing; older systems get the translucent panels.
- **Playlists you can rearrange.** Each playlist in the sidebar has a ☰ handle: drag it up or down, or pick the playlist and press ↑ / ↓. Right-click one to open, rename, move or delete it, and names are edited right there in the list. The order is saved on the card as `playlist-order.txt`, so it comes back with the same card.
- **Renamed to Cardify.** The app, its bundle and its window title are Cardify now. Your theme, remembered card and Spotify sign-in carry over.
- Percent-escapes in Spotify playlist links are decoded byte by byte, so a title with an accent no longer breaks.
- Jumping with the number keys, or by dragging the progress bar, lands where you asked at any playback speed. It used to run past the end of the song and bounce back at 1.25x and faster.

**Downloads**

- `Cardify-0.1.1-macos-arm64.zip` — macOS on Apple silicon. Unzip, then drag `Cardify.app` into Applications.
- `Cardify-0.1.1-windows-x64.zip` — Windows 10 or 11 on a 64-bit PC. Unzip and run `cardify.exe`.

The macOS app is signed ad-hoc, not notarised, so the first time macOS will say it can't be checked: right-click the app, choose **Open**, then **Open** again. If you prefer the command line, `xattr -dr com.apple.quarantine /Applications/Cardify.app`.

The Windows build is unsigned too, so SmartScreen may say "Windows protected your PC": choose **More info**, then **Run anyway**.

**You need a card.** Plug the music card in, then open the card from the app (it remembers the last one). Songs are read from the card's files, tags and covers included. Music videos are played by `ffmpeg`: put `ffmpeg` (or `ffmpeg.exe` on Windows) beside the app, or install it.

**Building it yourself**

```sh
cargo run --release      # straight from the source
bash make-app.sh         # macOS: builds Cardify.app next to the script
cargo build --release    # Windows: target/release/cardify.exe
```
