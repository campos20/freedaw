# Installing FreeDAW

The **web edition** needs no installation: open [FreeDAW in your browser](https://campos20.github.io/freedaw/)
(Chrome, Edge, Brave or another Chromium-based browser). The rest of this page is about the
**desktop edition**. See [Web or desktop?](getting-started.md#web-or-desktop) to choose.

These links always download the latest version. Every file, including older versions, is on the
[releases page](https://github.com/campos20/freedaw/releases).

## macOS

Requires macOS 10.13 or newer. One download works on both Apple Silicon (M1 and newer) and Intel
Macs.

**[Download for Mac](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-mac.dmg)**

1. Open the downloaded `FreeDAW-mac.dmg`.
2. Drag **FreeDAW** into **Applications**.
3. Open FreeDAW from Applications.

If macOS says FreeDAW **is damaged** or **can't be opened**, open Terminal (Applications →
Utilities) and paste:

```sh
xattr -cr /Applications/FreeDAW.app
```

Then open FreeDAW again. If it's still blocked, go to **System Settings → Privacy & Security**,
scroll down and click **Open Anyway**.

The first time FreeDAW opens your audio input, macOS asks whether FreeDAW may use the microphone: click **Allow**.
If you clicked **Don't Allow**, turn FreeDAW on in **System Settings → Privacy & Security →
Microphone**.

## Windows

Requires 64-bit Windows 10 or 11.

**[Download for Windows](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-windows.exe)**

1. Run the downloaded `FreeDAW-windows.exe` and follow the installer.
2. Open FreeDAW from the Start menu.

If **Windows protected your PC** appears, click **More info**, then **Run anyway**.

An [.msi package](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-windows.msi)
is also available, for installing on managed computers.

## Linux

Requires 64-bit (x86-64) Linux, for example Ubuntu 22.04, Debian 12, Fedora 38 or newer.

**[Download for Linux (AppImage)](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-linux.AppImage)**

The AppImage runs on most distributions without installing:

1. Make the downloaded file executable: in your file manager, open its **Properties** and allow
   running it as a program, or run `chmod +x FreeDAW-linux.AppImage` in a terminal.
2. Double-click it to open FreeDAW.

If it doesn't start, your system may need FUSE 2 (on Ubuntu: `sudo apt install libfuse2`).

Or install a package, which adds FreeDAW to your applications menu:

- **Debian, Ubuntu and derivatives:**
  [FreeDAW-linux.deb](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-linux.deb),
  then `sudo apt install ./FreeDAW-linux.deb`
- **Fedora, openSUSE and derivatives:**
  [FreeDAW-linux.rpm](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-linux.rpm),
  then `sudo dnf install ./FreeDAW-linux.rpm` (on openSUSE, `sudo zypper install`)

## Why the warnings?

macOS and Windows warn about apps that aren't signed with a paid Apple or Microsoft certificate,
and FreeDAW's aren't yet. Its source code is public on
[GitHub](https://github.com/campos20/freedaw), and every installer is built from it by GitHub's
servers.

## Verifying a download

Each installer comes with a signed record (an _attestation_) of the GitHub build that made it,
from which version of the source code. To check that a file you downloaded is that installer,
unchanged, install the [GitHub CLI](https://cli.github.com/) and run, in the folder you downloaded
it to:

```sh
gh attestation verify FreeDAW-mac.dmg --repo campos20/freedaw
```

Use the name of the file you downloaded. **Verification succeeded** means the file is exactly what
GitHub built. Installers from versions up to 0.4.0 have no attestation.

## Updating

Click ⓘ in the toolbar to see your version. When a new one is out, click **Download** and install
it over the old one. Your projects and settings are kept.

## Uninstalling

- **macOS:** drag FreeDAW from Applications to the Trash.
- **Windows:** **Settings → Apps → Installed apps**, then FreeDAW → **Uninstall**.
- **Linux:** delete the AppImage, or remove the FreeDAW package with your package manager.

Uninstalling keeps your projects, which stay in the app's data folder (unless you choose to delete
the app data in the Windows uninstaller). Before you uninstall for
good, [export](projects.md#backing-up-and-sharing) the projects you want to keep.
