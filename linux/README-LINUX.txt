Cardify for Linux, portable

Run it from here:      ./cardify
Install it for you:    ./install.sh          (adds it to your applications menu)
Remove it again:       ./install.sh --remove

It needs the ALSA sound library, GTK 3 and xkbcommon, which most desktops already have.
Music videos are played by the ffmpeg in the ffmpeg folder beside it (LGPL-2.1-or-later);
its licence and build details are in that folder.

The .deb (Debian, Ubuntu, Mint, Pop!_OS) and the .AppImage (most other distributions)
on the same release install it the usual way.

Playlists, likes and play counts are kept on the card itself, so they travel with it.
