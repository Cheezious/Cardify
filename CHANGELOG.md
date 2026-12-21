# Changelog

## 0.2.0

### New
- A new look: the Studio theme (black, violet and green, green accent) is the default for a new install, with Aurora, Ember and Mono (black and white) beside the classic themes. A theme you saved before still opens as saved.
- Liquid glass panels over a blurred background: the theme's gradient, the playing song's album art, one colour from a swatch, or pictures you upload. Uploads are copied into a gallery of thumbnails (right-click one to remove it), and a Black and white switch applies to every background. Glass, blur and dim each have a slider.
- Appearance (the gear, or File > Appearance): theme, accent colour (nine swatches, white included, or any colour; text on a light accent turns dark), background, glass, Row or Carousel for the albums on Home, and on Linux the desktop's title bar.
- Home opens with your card's name, Play all and Shuffle, and the recently played albums as a row or a carousel.
- Visualizer: 26 visualizers driven by the song that is playing.
- Menus: on macOS in the system menu bar; on Windows and Linux in Cardify's own title bar with minimise, maximise and close. Keyboard shortcuts for the menu items.
- The app icon on every system: the window, the Dock, the taskbar, the .exe and the Linux menu.
- Installers: a .dmg for Mac, an NSIS setup .exe, an .msi and a portable zip for Windows, and a .deb, an AppImage and a portable archive for Linux, each with Cardify's own LGPL FFmpeg.
- Root scripts: `cardify_oc_install`, `cardify` and `build_app`, with a `.bat` of each for Windows.

### Improved
- Music videos play at their own size, frame rate and orientation, with sharper pictures, and a video without sound plays to the end. Before, every video was squeezed to 640 by 360 at 24 frames a second.
- Album and playlist pages have a large cover with Play and Shuffle; song rows have a play button on the left and their actions on the right.
- Media keys work on Windows.

### Fixed
- Linux: playing a song no longer crashes Cardify on a desktop without a session D-Bus.
- The forward 5 seconds button in the video window no longer runs past the end.

## 0.1.0

The first release: the card or any folder as the library, playlists and likes kept on the card, music videos, Made For You, Wrapped, Spotify links and themes.
