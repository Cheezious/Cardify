[README.md](https://github.com/user-attachments/files/36617280/README.md)
# Card Player

Install steps for [Mac](#install-on-a-mac) and [Windows](#install-on-windows) are below.

A music player for a memory card full of songs. It plays the music on your card or in any folder, keeps your playlists with the music, and can play music videos.

## Install on a Mac

You build the app yourself, once. It takes about 10 minutes, and most of that is waiting. Everything below is typed into **Terminal** (press `Cmd + Space`, type `Terminal`, press Enter).

### 1. Install Apple's developer tools

```bash
xcode-select --install
```

A window opens. Click **Install** and wait for it to finish. Skip this step if Terminal says the tools are already installed.

### 2. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

When it asks, press `1` then Enter for the default install. Then **close Terminal and open it again**, and check that it worked:

```bash
cargo --version
```

You should see a version number. If it says `command not found`, Rust isn't set up in that window yet: close Terminal, open it again, and retry.

### 3. Install ffmpeg (for music videos)

Music videos are played with a free tool called ffmpeg. Songs work without it, but videos won't.

The easy way to get it is Homebrew. If you don't have Homebrew yet, install it first:

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
```

Follow the steps it prints at the end (it may ask you to copy two more lines into Terminal). Then:

```bash
brew install ffmpeg
```

Check that it worked:

```bash
ffmpeg -version
```

### 4. Get the code and build the app

```bash
git clone https://github.com/Cheezious/Music-Card-Player-Vibe-Coded-app.git
cd Music-Card-Player-Vibe-Coded-app
bash make-app.sh
```

The first build downloads and compiles everything, so it takes a few minutes. When it finishes you'll have **Card Player.app** in that folder. Open the folder in Finder with:

```bash
open .
```

Drag **Card Player.app** into your **Applications** folder.

### 5. Open it the first time

The app is built on your own Mac and isn't signed by Apple, so macOS may block it the first time.

- **Right-click** the app, choose **Open**, then click **Open** again, or
- go to **System Settings, Privacy & Security**, scroll down, and click **Open Anyway**.

macOS will also ask if the app can read files on a removable drive. Click **Allow**, so it can see your card.

Then click **Open music card** and pick your card.

### A custom app icon (Mac)

Put a square picture named `icon.png` in the project folder before you run `bash make-app.sh`, and the app uses it as its icon.

## Install on Windows

You build the app yourself, once. It takes about 15 minutes, and most of that is downloading and waiting. Type the commands into **PowerShell** (press the Start button, type `PowerShell`, press Enter).

### 1. Install the C++ build tools

Rust on Windows needs Microsoft's C++ build tools to finish building.

1. Download **Build Tools for Visual Studio** from https://visualstudio.microsoft.com/visual-cpp-build-tools/
2. Run it and tick **Desktop development with C++**.
3. Click **Install** and wait. It is a big download.

### 2. Install Rust

1. Download and run `rustup-init.exe` from https://rustup.rs
2. When it asks, press `1` then Enter for the default install.
3. **Close PowerShell and open it again**, then check that it worked:

```powershell
cargo --version
```

You should see a version number.

### 3. Install ffmpeg (for music videos)

Music videos are played with a free tool called ffmpeg. Songs work without it, but videos won't.

```powershell
winget install Gyan.FFmpeg
```

Close PowerShell, open it again, and check:

```powershell
ffmpeg -version
```

No `winget`? Download **ffmpeg-release-essentials.zip** from https://www.gyan.dev/ffmpeg/builds/, open the zip, and copy `ffmpeg.exe` from its `bin` folder into the same folder as `card-player.exe` (step 5). The app looks there first.

### 4. Get the code and build the app

Install Git from https://git-scm.com if you don't have it, then:

```powershell
git clone https://github.com/Cheezious/Music-Card-Player-Vibe-Coded-app.git
cd Music-Card-Player-Vibe-Coded-app
cargo build --release
```

No Git? On the GitHub page click **Code, Download ZIP**, extract it, open PowerShell inside the extracted folder, and run only the `cargo build --release` line.

The first build downloads and compiles everything, so it takes a few minutes.

### 5. Run it

Your app is the file `target\release\card-player.exe`. Open its folder with:

```powershell
explorer target\release
```

Double-click **card-player.exe** to start it. To keep it handy:

- Copy `card-player.exe` (and `ffmpeg.exe`, if you used the zip) into a folder such as `C:\Card Player`.
- Right-click `card-player.exe`, choose **Show more options, Send to, Desktop (create shortcut)**.

Then click **Open music card** and pick your card's drive (for example `D:\`) or any music folder.

If Windows SmartScreen warns about an unknown app, click **More info, Run anyway**. The app was built on your own PC and isn't signed.

### Windows notes

- **Refresh** is `Ctrl + R` (`Cmd + R` on a Mac).
- The keyboard's play, rewind and fast-forward media keys don't work on Windows yet. Use the buttons in the app.
- `make-app.sh` and the `icon.png` trick are Mac only. On Windows the app uses the default icon.

## Updating

Run this in the project folder, then build again:

```
git pull
```

On a Mac finish with `bash make-app.sh`. On Windows finish with `cargo build --release`.

## If something goes wrong

| What you see | What to do |
| --- | --- |
| `cargo: command not found` or `cargo is not recognized` | Close the Terminal or PowerShell window, open it again, and retry. If it still fails, redo the Rust step. |
| `xcrun: error: invalid active developer path` (Mac) | Run `xcode-select --install`. |
| `linker link.exe not found` (Windows) | Install the C++ build tools (Windows step 1), including **Desktop development with C++**. |
| `Couldn't play this. Is ffmpeg installed?` | Install ffmpeg, then quit and reopen the app. |
| The build stops with an `error` line | Copy the first line that starts with `error` and open an issue on GitHub. |
| macOS says the app "can't be opened" | See Mac step 5. |
