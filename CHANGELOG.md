# Changelog

The section for a version becomes its release notes on GitHub and in the update window (`U`).

## 0.1.20

### Fixed

- Security fix for media keys and song notifications (D-Bus library zbus 6.9, RUSTSEC-2026-0724): one specially made message from another program could stop Musinator's media keys and notifications until a restart. Playback was never affected.

### Changed

- Musinator is on the AUR: `yay -S musinator-bin`, kept up to date by Rafael Dominiquini.

## 0.1.19

### Fixed

- With `NO_COLOR` set, album covers in Kitty and Ghostty were blank. Musinator still draws its screen without colours then, but the covers now show.

### Changed

- Picture library updated (ratatui-image 12). Covers look the same in Kitty, Ghostty and other terminals, also inside tmux; asking the terminal about pictures at start no longer risks swallowing the first key press.

## 0.1.18

### Changed

- The built-in database (SQLite) updated to 3.55.0, with many fixes. Your library carries over as it is.
- Scanning the music folders now uses a new version of the folder walker that copes better with folders being renamed or moved during a scan.
- Small library updates (podcast feed reader and others).

## 0.1.17

### Fixed

- Opening the equalizer (or another window like Settings or the tag editor) in a low terminal window, like a small split, crashed Musinator. It now shows "Make the window taller" at the bottom until there is room. Thanks to @Funkinmofo for the report (#14).

### Changed

- Tag reading and writing library updated (lofty 0.26) with many fixes for unusual files.

## 0.1.16

### New

- **Plex** music libraries: add your Plex server in Settings → Library → Music servers. Sign in with your plex.tv account (with two-factor login, put the 6-digit code right after the password), or with an X-Plex-Token. Artists, albums, playlists, search, covers, original-quality streaming with seeking, and plays reported to Plex. Thanks to @unionjones (#3).

## 0.1.15

### Safer

- Updated the JSON reader for two security fixes (RUSTSEC-2026-0649, RUSTSEC-2026-0650). A broken or hostile reply from a music server, radio directory or podcast service could make Musinator crash.
- Other libraries updated, including the audio buffer and a fix in a system library (RUSTSEC-2026-0486).

## 0.1.14

### Safer

- Updates are unpacked in Musinator's own data folder, which only you can open, instead of the shared temp folder. On a shared computer, another user could otherwise swap the new program during the update. Updates now also work where `/tmp` doesn't allow running programs. Suggested by Bryan Everly.
- The built-in SQLite is updated (3.54.1) for a security fix (RUSTSEC-2026-0459).
- Without `XDG_RUNTIME_DIR`, the control socket goes in a folder only you can open, instead of the shared temp folder.
- The Last.fm login file can only be read by you (like the server logins already were).
- Song names with control characters can't change your terminal through `musinator status`.
- Musinator's build checks pin the tools they use to exact versions and check dependencies for security advisories every week. Suggested by Bryan Everly.

### Changed

- Waybar: use `musinator --waybar`. It escapes `&`, `<` and `>`, so songs like "Tom & Jerry" show correctly. The Omarchy bar keeps `--bar`.
- Song notifications show `&`, `<` and `>` in names correctly.

## 0.1.13

### New

- Two new key actions, **Next item** and **Previous item**: in the album grid they move one cover at a time, also from the end of a row to the next. Elsewhere they work like Down / Up. They have no key at first; set them in Settings → Keys, or put `next_item = ["j"]` and `prev_item = ["k"]` under `[keys]` in config.toml. Thanks to @atownsend1987 (#5).
- `install.sh` builds from a source checkout on any CPU, for example ARM. Thanks to @unionjones (#4).

## 0.1.12

### New

- Open songs and folders: `musinator song.flac` or `musinator ~/Music/Album`. If Musinator is already running, they play there.
- File managers can open audio files with Musinator ("Open with", or as the default app). Files outside your music folders show their tags too.

## 0.1.11

### New

- Tag editor: `ctrl+c` copies the album tags (Album, Album artist, Year, Genre) and the cover; `ctrl+v` pastes them into another song or album. Check, then `enter` saves.
- The album grid stretches its covers to fill the whole width.

### Fixed

- A changed Year is really saved in MP3s that also carry a recording date (players showed the old year before).

## 0.1.10

### Fixed

- Tag editor: the cursor no longer pushes the text apart (it showed as a gap). The letter under the cursor is highlighted instead.

## 0.1.9

### Fixed

- Tag editor (`e`): fields have a real cursor now. `←`/`→`, `home`/`end` move it; typing, `backspace` and `delete` work where it is. Before, you could only add or remove at the end.

## 0.1.8

### New

- Konsole 26.08 and newer get real album covers by themselves. Older Konsole: choose Settings → Appearance → Album art → Kitty images.

## 0.1.7

### Fixed

- **Kitty images** (Settings → Appearance → Album art) now also works inside tmux, whatever terminal tmux runs in, for example Konsole. Restart Musinator after choosing it.

## 0.1.6

### Fixed

- Real album covers inside tmux, when tmux runs in Kitty or Ghostty. Before, tmux always got half-blocks.

## 0.1.5

### Fixed

- The first music folder is the one your system names (`~/Musik` on a German system, from `~/.config/user-dirs.dirs`), not always `~/Music`. Already set up? Add the folder in Settings → Library → Music folders.
- Settings → Appearance → Album art → **Kitty images** now really uses pictures, even when the terminal does not report Kitty support.
- Exported playlists are suggested in your first music folder.

## 0.1.4

### Fixed

- The update window shows its last line again ("then your queue comes back") and keeps the same size while it installs.
- Windows opened over album covers no longer leave striped lines next to them in Ghostty and Kitty.

## 0.1.3

### Fixed

- Song notifications really show the album cover now, also in the Omarchy shell. It is sent as the notification's picture, not as its icon.

## 0.1.2

### New

- Updates from inside Musinator. When a new version is out, the bottom line says so; press `U` to see what's new and install it, then restart with `r`. Your queue comes back.
- At the first start Musinator asks once whether it may check GitHub for updates once a day. Change it in Settings → Updates, or use Check now there.
- `musinator update` does the same from the command line.
- The install script checks the download's SHA-256 checksum.

### Fixed

- Song notifications show the album cover instead of the Musinator logo when the cover was not loaded yet.

## 0.1.1

- New logo and app icon.
- New demo recording.

## 0.1.0

- First release.
