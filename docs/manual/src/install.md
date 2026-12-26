# Installing

You need OxiGuitar first: [its manual](https://mateusrdp.github.io/oxiguitar/) says how to get it. This page is about the MusicXML plugin.

## From a release

Each release on the [releases page](https://github.com/mateusrdp/oxiguitar-musicxml/releases) has a zip for each system (Linux, Windows and macOS; Linux and Windows for x86_64 and ARM64), a `.deb`, an `.rpm` and a Flatpak for Linux, a setup program for Windows that installs for you alone (no administrator password), a `.pkg` for macOS that does the same, and a `SHA256SUMS` file to check the downloads against. Take the file that matches your system.

## Copying the file yourself

A plugin is a single file ending in `.oxp`. Unzip the release for your system and put `musicxml.oxp` in your plugins folder:

| System | Your plugins folder |
| --- | --- |
| Linux | `~/.local/share/oxiguitar/plugins/` |
| macOS | `~/Library/Application Support/OxiGuitar/plugins/` |
| Windows | `%APPDATA%\OxiGuitar\plugins\` |

Start OxiGuitar again. **Tools → Plugins…** lists what it found. The same menu switches a plugin off, and deleting the file removes it.

On macOS, a plugin file you downloaded yourself may be refused as coming from an unverified developer. Clear the download mark and start OxiGuitar again:

```sh
xattr -d com.apple.quarantine ~/Library/Application\ Support/OxiGuitar/plugins/*.oxp
```

A plugin installed with the `.pkg` or with Homebrew is not marked this way.

## macOS, with Homebrew

With [Homebrew](https://brew.sh), the plugin is called `oxiguitar-musicxml`, in the same tap as OxiGuitar:

```sh
brew tap mateusrdp/oxiguitar
brew trust mateusrdp/oxiguitar
brew install --cask oxiguitar-musicxml
```

The first two lines are needed only once for OxiGuitar and all its plugins. `brew upgrade` keeps it current and `brew uninstall --cask oxiguitar-musicxml` takes it away. Homebrew no longer supports Intel Macs: on one of those, use the `.pkg` from the releases page.

## Linux package managers

The package is called `oxiguitar-musicxml`. It lives in a signed package repository on GitHub Pages that you add once.

Debian, Ubuntu and relatives:

```sh
sudo install -d -m 0755 /etc/apt/keyrings
sudo curl -fsSL https://mateusrdp.github.io/oxiguitar-packages/oxiguitar.gpg -o /etc/apt/keyrings/oxiguitar.gpg
sudo curl -fsSL https://mateusrdp.github.io/oxiguitar-packages/oxiguitar.sources -o /etc/apt/sources.list.d/oxiguitar.sources
sudo apt update
sudo apt install oxiguitar-musicxml
```

Fedora and relatives:

```sh
sudo curl -fsSL https://mateusrdp.github.io/oxiguitar-packages/oxiguitar.repo -o /etc/yum.repos.d/oxiguitar.repo
sudo dnf install oxiguitar-musicxml
```

Normal system updates keep the plugin current from then on.

OxiGuitar's Flatpak is a sandbox that cannot see the system's plugin folders, so it needs the plugin as a Flatpak extension. Flathub comes first because Flatpak takes its runtime from there:

```sh
flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak remote-add --if-not-exists oxiguitar https://mateusrdp.github.io/oxiguitar-packages/flatpak/oxiguitar.flatpakrepo
flatpak install oxiguitar io.github.mateusrdp.OxiGuitar.Plugin.musicxml
```

`flatpak update` keeps it current and `flatpak remove` takes it away.
