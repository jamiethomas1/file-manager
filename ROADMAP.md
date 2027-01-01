# Roadmap

What we're building, in build order, and where we are. Version one is milestones 1 to 5.

Transferred on 2027-01-01 from the Claude Doc "File manager feature requirements". This file is the working copy.

## Keeping this current

- Status: `[ ]` not started, `[~]` in progress, `[x]` done. A ticket is done only when its "done when" condition is met and checked.
- Update the ticket's status and "Where we are" in the same change as the work itself.
- Under a ticket, note only what the next session can't see from the code: what's left, decisions and why, blockers.
- Branches are named `FM-<ticket>/<topic>`, so `FM-3/core` is ticket 03.
- Later tickets are context, not a request to build them now. Don't change scope or order without asking.

## Where we are

**Current ticket: 03, Filesystem core**, on branch `FM-3/core`. No filesystem code exists yet. The app is an empty themed window.

**Next step:** confirm the new `cargo test` CI step passes on all three systems, then start the filesystem core.

## Rules that shape the order

- Every user action is a named command, so menus, shortcuts, the palette and plugins share one path.
- Every file change goes through one operation engine, so progress, conflicts and undo work the same everywhere.
- The first official plugin is built before the API is declared stable.
- Tickets 03 and 13 must not assume every file is on a local disk. That keeps remote storage possible later without building it now.

## 1. Foundations

- [x] **01 Project skeleton and CI.** Done when: an empty GPUI window builds on all three operating systems in CI.
- [x] **02 UI design and design tokens.** Done when: main window, palette and dialogs are mocked up; colours, spacing and type are defined.
  - Colours are in `src/theme.rs`. Jamie has a mockup, kept outside the repo: ask for it before building UI.
  - Spacing and type were deliberately deferred, and the ticket closed without them (2027-01-01). They still need defining.
- [~] **03 Filesystem core, separate from the UI.** Done when: listing, metadata and Unicode or long paths pass tests on all three systems.
  - `cargo test` was added to the CI job for all three systems (2027-01-01). It hasn't run in CI yet.
- [ ] **04 Command registry.** Done when: each action has an ID, arguments and availability rules, and can be run by ID.
- [ ] **05 Keymap system.** Done when: shortcuts bind to commands, per-platform defaults load, and a user file overrides them.

## 2. Browsing

- [ ] **06 Virtualised file list.** Done when: a folder of 100,000 files loads without freezing the window.
- [ ] **07 Navigation.** Done when: back, forward, up, breadcrumbs and a typed path with completion all work.
- [ ] **08 Keyboard selection.** Done when: single, range, toggle, select all and invert work without a mouse.
- [ ] **09 Sorting and columns.** Done when: columns can be chosen, resized and sorted, and settings persist per folder.
- [ ] **10 Live refresh.** Done when: external changes appear without losing selection or scroll position.
- [ ] **11 Sidebar.** Done when: home, drives, mounted volumes and pinned folders are listed.
- [ ] **12 Open files.** Done when: files open in the default app, with an "Open with" choice.

## 3. Safe file operations

- [ ] **13 Operation engine.** Done when: operations are planned before running, run in the background and can be cancelled.
- [ ] **14 Create and rename.** Done when: new file, new folder and inline rename work, with invalid names rejected.
- [ ] **15 Copy, cut, paste and move.** Done when: files move between folders and to or from the system file manager.
- [ ] **16 Conflicts and errors.** Done when: skip, replace and keep both work; partial failures are reported per file.
- [ ] **17 Trash and delete.** Done when: trash is the default; permanent delete asks first.
- [ ] **18 Progress and queue.** Done when: running and finished operations are visible with their status.
- [ ] **19 Undo and redo.** Done when: rename, move, copy, create and trash can be reversed where the files still allow it.

## 4. Power-user features

- [ ] **20 Command palette.** Done when: every command is fuzzy-searchable and shows its shortcut.
- [ ] **21 Tabs and split panes.** Done when: panes navigate independently; copy and move to the other pane are commands.
- [ ] **22 Filter and search.** Done when: typing filters the folder; recursive search streams results and can be cancelled.
- [ ] **23 Quick preview.** Done when: text, code and images preview from the keyboard.
- [ ] **24 Quick actions.** Done when: copy path, show hidden files and open terminal here work on all systems.
- [ ] **25 Settings and themes.** Done when: a readable config file and a settings screen stay in sync.
- [ ] **26 Session restore.** Done when: windows, tabs, panes and folders return after a restart.

## 5. Plugins and release

- [ ] **27 Plugin runtime spike.** Done when: Lua, JavaScript and WebAssembly are compared with a small prototype, and one is chosen.
- [ ] **28 Plugin loading and lifecycle.** Done when: plugins install, enable, disable and reload; a crash or hang leaves the app usable.
- [ ] **29 Plugin API: commands and context.** Done when: plugins register commands and read the selection and the list in its current sort order.
- [ ] **30 Plugin API: file changes.** Done when: plugins submit plans to the operation engine, so preview and undo come free.
- [ ] **31 Plugin API: interface.** Done when: plugins can ask for input, show a preview table, send notifications and add menu items.
- [ ] **32 Plugin permissions.** Done when: each plugin declares what it needs, such as writing files or network, and the user approves it.
- [ ] **33 Official bulk actions plugin.** Done when: a script renames files by their position in the sorted view, with a preview first.
- [ ] **34 API docs and versioning.** Done when: an example plugin can be written from the docs alone; incompatible plugins are refused clearly.
- [ ] **35 Packaging and updates.** Done when: installers exist for all three systems, with a documented update route.
- [ ] **36 Portfolio page.** Done when: a short demo clip, screenshots and an architecture write-up are published.

## Left for plugins or later

- **Likely official plugins:** archives, Git status, advanced previews, image tools
- **Later:** SFTP and cloud storage, content indexing, a plugin directory
