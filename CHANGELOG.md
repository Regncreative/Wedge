# Changelog

All notable changes to Wedge (called Stash before 2.0) are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [2.1.5] - 2026-12-16

### Added
- "Paste" in a shelf's menu, for those who'd rather use the mouse than Ctrl+V: right-click a tab, or the empty part of an open shelf ([#60](https://github.com/Regncreative/Wedge/issues/60)).
- Esc puts away tabs that came out because the mouse touched the edge, even while another app has the keyboard; the key still reaches that app ([#61](https://github.com/Regncreative/Wedge/issues/61)). For two seconds after, touching the edge leaves them in.

### Fixed
- An image dragged from a web page or a chat app (Edge, Discord) didn't land on a shelf: it comes as a file that exists only in the drag, and Wedge waited for a path that never came ([#59](https://github.com/Regncreative/Wedge/issues/59)). Wedge now saves such a file itself, and if it can't be read, keeps the drag's link or text instead.
- Files dropped from a temporary folder, like a file dragged out of a ZIP in File Explorer, vanished from their shelf once the app that made them tidied up. Wedge keeps a copy of them in its own folder.
- On the page that sends files from a phone, a long file name squeezed the status next to it, which broke in the middle of the word.
- Two Italian messages read wrong with a single file or shelf, like "1 file importati in 1 scaffali".

### Changed
- Right after tabs that came out on a hover tuck back in, they come out again only if the cursor stays at the edge for half a second, so moving to a scroll bar there doesn't bring them back out.
- Wedge's log notes what each drop carried, which helps when a drop from some app does nothing.
- Italian wording, by [@TyKolt](https://github.com/TyKolt): the welcome screen, the Pocket, shared shelves and Settings read more naturally, for example "Non fissare più" instead of "Sblocca" and "Automazioni" for the third tab of Settings ([#46](https://github.com/Regncreative/Wedge/issues/46)).
- Libraries brought up to date, among them Tauri and the one that reads the database.

## [2.1.4] - 2026-10-24

### Added
- "Remove all files…" in a shelf's menu (right-click its tab) clears the shelf in one go, after asking; the files stay on disk ([#51](https://github.com/Regncreative/Wedge/issues/51)). Shared shelves don't have it, since there removing a file deletes it from the folder for everyone.

### Fixed
- A rule for the clipboard never caught files pasted with Ctrl+V, only pasted images, links and text, because pasted files counted as added by hand ([#47](https://github.com/Regncreative/Wedge/issues/47)). Pasted files now follow it too.

### Changed
- In rules, the clipboard source is called "Pasted (Ctrl+V)": it means what you paste into Wedge, not everything you copy.

## [2.1.3] - 2026-10-20

### Fixed
- With two displays side by side, moving the cursor from one to the other brushed the tabs sitting on the border between them, and they popped out, with "The display with the mouse" even on the other display ([#44](https://github.com/Regncreative/Wedge/issues/44)). On an edge that borders another display, the tabs now come out only when the cursor stays there for a moment, and always where it touched them.

### Changed
- With "The display with the mouse", the tabs move to the display the cursor goes to within a quarter of a second, instead of up to a second and a half, so they're there by the time it reaches the edge.

## [2.1.2] - 2026-10-19

### Added
- A switch in Settings → Appearance hides the line under the shelf names on every tab.
- Cards of LibreOffice files (.odt, .ods, .odp, .odg) show a thumbnail, as Word, Excel and PowerPoint files do. Windows makes it with the File Explorer extension LibreOffice installs; without it the card keeps the icon.

### Changed
- A plain shelf's tab shows just its name. The line under it stays only where it tells you something: how long a temporary shelf keeps files, and on the pocket, shared and automatic shelves.

## [2.1.1] - 2026-10-18

### Changed
- Russian wording, by [@alkidnn](https://github.com/alkidnn): tabs say "ЛЕЖИТ" and "ХРАНИТСЯ 7 ДНЕЙ", new installs get the shelves Рабочее, Личное and Временное, and Settings calls the drawer "панель".
- The Pocket shelf has an icon of its own, a jeans pocket; the old one was another app's logo.
- Libraries brought up to date, among them React 19, the Tauri plugins (the updater too) and the ones that read SQLite, ZIP and PDF files.

## [2.1.0] - 2026-10-18

### Added
- Choose the display the shelves live on (the main one, the one with the mouse, or a given display) and their position on the edge (top, middle or bottom), in Settings. If the chosen display is unplugged, the shelves wait on the main one until it's back.
- The tabs can hide away completely when not in use, so no colored sliver stays on the edge (kinder to OLED screens). They still come out when the mouse touches the edge or a file is dragged. In Settings → Appearance.
- Drag a link or some selected text from a browser or another app onto a tab: it's kept as a shortcut or a note, the way Ctrl+V keeps it. Links are named after their title.
- Quit Wedge from Settings → More, for when the tray icon is hidden under the taskbar's ^ arrow.
- Russian, by [@alkidnn](https://github.com/alkidnn): Wedge speaks Russian on Russian Windows, including the tray menu, notifications, the phone page and File Explorer's entry.
- French, Spanish, German, Portuguese (Brazil), Italian, Polish and Japanese, picked the same way from Windows' language. Corrections from native speakers are welcome.

### Changed
- Settings are split into four tabs (Appearance, Behavior, Automation, More), each fitting on one screen. Where the shelves sit is picked on a small picture of the screen, the rule form opens only when you add a rule, and every button says what it does. Shared shelves are managed from the shelf's own menu, as before.

### Fixed
- On some Windows 10 PCs the tabs never showed and dragging a file did nothing, because Windows reported a full-screen app that wasn't there. Wedge now checks for a full-screen window itself, only on the monitor with the tabs, and writes to its log when the tabs step aside.
- On a short screen (a small one at a large scale, or with many shelves) the top and bottom tabs were cut off and couldn't be reached. The tab column now shrinks to fit the screen.
- Steam's chat (and other apps that only take a drop they may move) refused files dragged from Wedge. Wedge now offers copy or move, as File Explorer does, and asks for a copy, so File Explorer still copies.
- Dragging files from the pocket onto a place that refused them took them off the pocket anyway.
- In the Microsoft Store version, Settings no longer says the File Explorer entry is under "Show more options" on Windows 11; there it's in the first menu.
- The knob of the switches in Settings stuck out past their track.
- The drawer's title and the tab labels cut off the dot of "İ" and the bottom of letters like ş, g and y.

## [2.0.1] - 2026-10-16

### Added
- A Microsoft Store package (MSIX): the Store installs its updates, starting with Windows uses the package's startup task, and "Add to Wedge" sits in Windows 11's first right-click menu. The installer on GitHub works as before.

### Fixed
- "Add to Wedge" in File Explorer no longer puts files on the Downloads, Screenshots or phone shelf when that was the last one opened; they go to the default shelf instead.
- A temporary shelf's tab says how long it keeps files ("Keeps 1 day", "1 gün kalır") instead of a label cut off at the edge.

## [2.0.0] - 2026-10-15

Stash is now **Wedge**: the same app with a new name and logo, rebuilt on Tauri with a new design. Your shelves and settings carry over, and the app is much smaller and safer.

### Added in 2.0
- **Shelves on the screen edge:** colored index tabs tucked into the edge slide out the moment a file drag starts anywhere in Windows; drop on a shelf. Clicking a tab pulls its shelf out as a drawer (cards with real previews, search, menus). The tray icon and hotkey open the drawer; it closes when you click elsewhere unless pinned. Tabs step aside during full-screen apps.
- **Pocket:** a shelf at the top of the edge that collects files for later; drag them all out together and it empties itself.
- **Shelf colors and icons** from the shelf menu.
- **Shared shelves:** link a Google Drive, OneDrive or Dropbox folder as a shelf; files you drop are copied into it and files others add show up for you.
- **Drag a card onto another shelf's tab** to move it there.
- **Automatic shelves** for new downloads and screenshots, and **rules** that route files to shelves by type and source.
- **Search inside files** (PDF, Word, Excel, PowerPoint, OpenDocument, text and code) across every shelf, diacritic-insensitive.
- **Quick Look** preview with Space; Ctrl+Space toggles selection. Desktop widgets preview on hover and with Space.
- **Quick actions:** ZIP, convert images, **reduce size**, copy into a folder, open all, drag a shelf as one ZIP. Conversions report the size before and after.
- **Notes, tags and reminders** on files; **temporary shelves** that clear themselves.
- **Explorer "Add to Stash"** context menu, **Ctrl+V** for files/images/links/text, and **phone to PC** via QR code.
- **Desktop widgets:** pin a shelf to the desktop.

### Changed
- **New name and logo: Wedge.** On the first start, shelves and settings move from `%APPDATA%\Stash` to `%APPDATA%\Wedge`, and File Explorer's entry becomes "Add to Wedge".
- Starting with Windows and the File Explorer entry are offered on the welcome screen instead of being turned on without asking.
- Rebuilt on Tauri 2 with a Rust backend. The installer is under 5 MB instead of 90 MB and the app uses far less memory.
- The panel is drawn by WebView2, which Windows keeps up to date, instead of a bundled Chromium that no longer received security fixes (Electron 34).
- 1.x installs upgrade automatically; the old app is removed and its data is reused.
- Image previews are rendered by Windows (thumbnails) instead of loading files into the panel.
- WebP conversion is lossy (quality 80) and JPG uses quality 82, so converted photos no longer grow; PNG uses maximum compression.
- Dropping files works the same in every Wedge window (tabs, drawer, widgets), using WebView2's own drop handling.
- The tray panel is replaced by the edge drawer; the idle-fade setting is gone.
- Nothing runs while Wedge sits idle: desktop widgets hear about changes instead of checking every 5 seconds, files of one type share one icon, and the edge window never resizes while you use it.

### Security
- Every update is verified against Wedge's signing key before it installs.

### Added
- Multi-select with Ctrl/Shift+click or the keyboard; drag, pin or remove several files at once.
- Full keyboard navigation of the file list (see the FAQ for shortcuts).
- Welcome screen on first launch.
- Export and import of shelves and settings.
- Opt-in beta update channel.
- Logs in `%APPDATA%\Wedge\logs` and an "Open logs folder" button.
- The uninstaller asks whether to delete shelves and settings.

### Changed (since 1.0.4)
- The database schema is versioned and backed up before upgrades.
- Releases are built and published by GitHub Actions, as drafts reviewed before going out, with optional staged rollout.

### Fixed
- Launching Wedge while it is already running no longer starts a second copy against the same database; it just opens the panel.
- Recording a hotkey with the Windows key no longer saves it as Ctrl.
- Unreachable network paths no longer freeze the app; file checks run asynchronously with a timeout.
- Choosing a hotkey that is already taken keeps the previous one and shows a message.
- Dropping files shows a single confirmation instead of two toasts plus a Windows notification.
- Image previews work for file names containing `#` or `%`.

### Security
- Renderer runs sandboxed.
- Every IPC call is validated and only accepted from the app's own window.

## [1.0.4] - 2026-07-28
### Changed
- UI language follows the Windows display language.
- Windows branding (name, icon, publisher) on the executable.

## [1.0.3] - 2026-07-26
### Fixed
- Auto-update installs on unsigned builds.
### Added
- App version shown in Settings.

## [1.0.2] - 2026-07-25
### Added
- The last selected shelf is restored on launch.
- Panel UI resets when it is reopened.

## [1.0.1] - 2026-07-25
### Added
- Turkish and English localization.
- Idle fade for the panel.
- Auto-update from GitHub Releases.

## [1.0.0] - 2026-07-24
- Initial release: tray file shelf with shelves, drag and drop, search, and global hotkey.

[Unreleased]: https://github.com/Regncreative/Wedge/compare/v2.1.5...HEAD
[2.1.5]: https://github.com/Regncreative/Wedge/compare/v2.1.4...v2.1.5
[2.1.4]: https://github.com/Regncreative/Wedge/compare/v2.1.3...v2.1.4
[2.1.3]: https://github.com/Regncreative/Wedge/compare/v2.1.2...v2.1.3
[2.1.2]: https://github.com/Regncreative/Wedge/compare/v2.1.1...v2.1.2
[2.1.1]: https://github.com/Regncreative/Wedge/compare/v2.1.0...v2.1.1
[2.1.0]: https://github.com/Regncreative/Wedge/compare/v2.0.1...v2.1.0
[2.0.1]: https://github.com/Regncreative/Wedge/compare/v2.0.0...v2.0.1
[2.0.0]: https://github.com/Regncreative/Wedge/compare/v1.0.4...v2.0.0
[1.0.4]: https://github.com/Regncreative/Wedge/compare/v1.0.3...v1.0.4
[1.0.3]: https://github.com/Regncreative/Wedge/compare/v1.0.2...v1.0.3
[1.0.2]: https://github.com/Regncreative/Wedge/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/Regncreative/Wedge/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/Regncreative/Wedge/releases/tag/v1.0.0
