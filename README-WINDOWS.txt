Cardify plays the music on a music card (the kind with a microSD card in it).

TO RUN IT

1. Unzip this folder anywhere, for example C:\Cardify.
2. Double-click cardify.exe.
3. Click "Open music card" and pick your card's drive (for example D:\), or any music folder.

Windows will probably warn you the first time it sees the app, because it is not
signed: click "More info", then "Run anyway". If you want to avoid that for good,
right-click cardify.exe, choose Properties, tick "Unblock" and click OK.

MUSIC VIDEOS

Videos are played with ffmpeg. Put ffmpeg.exe in this same folder, or install it
with "winget install Gyan.FFmpeg". Songs play without it.

USEFUL TO KNOW

- Refresh is Ctrl + R.
- The keyboard's play, rewind and fast-forward media keys are not supported on
  Windows yet; use the buttons in the app, or Space to pause.
- Your theme, colours, play button icons and remembered card are kept in
  C:\Users\<you>\.card-player-* files.
- Playlists, play counts, tags you set and the order you put things in are saved
  on the card itself, so they travel with it.
