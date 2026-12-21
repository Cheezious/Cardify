Cardify is not signed by Apple, so the first time macOS may say it "can't be opened"
or "is damaged". It is neither. Do this once:

1. Drag Cardify into Applications.
2. Open Terminal (Cmd + Space, type Terminal, press Enter) and paste:

   xattr -dr com.apple.quarantine /Applications/Cardify.app

3. Press Enter, then open Cardify as usual.

Or: right-click Cardify in Applications, choose Open, then Open again.
On macOS 15 and later, if that offers no Open button: System Settings, Privacy & Security,
scroll down, Open Anyway.

When macOS asks if Cardify can read files on a removable volume, click Allow, so it can
see your music card.

Music videos are played by the ffmpeg inside the app (LGPL-2.1-or-later). Its licence and
source details are in Cardify.app/Contents/Resources/ffmpeg.
