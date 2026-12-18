# Terminal UAT

Manual tests of mddog in each terminal, alone and inside a multiplexer. The results feed the [Compatibility](https://mddog.dev/docs/compatibility) page of the docs.

Tested on a Retina Mac with macOS 27.2: the matrix on 2026-11-07 with build `7699b95`, and the Herdr app on 2026-12-07 with this branch. mddog ran as `target/release/mdd` from a worktree, first on `PATH`. Agents drove the terminals with AppleScript keys and CoreGraphics mouse events, and checked screenshots. The matrix is for macOS. Linux results are under [Linux](#linux).

## Matrix

Status: ✅ works, ⚠️ works with a limitation, ❌ broken, 🚫 mddog refuses with a clear message and exits cleanly, ➖ skipped.

| Terminal | Version | Alone | Herdr TUI 0.9.5 | tmux 3.8 | zellij 0.45.1 |
| --- | --- | --- | --- | --- | --- |
| Ghostty | 1.3.2-main+22391ed64 | ✅ | ✅ | 🚫 | 🚫 |
| kitty | 0.49.2 | ✅ | ✅ | 🚫 | 🚫 |
| WezTerm | 20240203-110809-5046fc22 | ⚠️ | ⚠️ | 🚫 | 🚫 |
| iTerm2 | 3.7.20261106-nightly | ⚠️ | ⚠️ | 🚫 | 🚫 |
| Warp | 0.2026.11.04.08.17.01 | 🚫 | ❌ | 🚫 | 🚫 |
| Rex | Beta 0.1.0 (1853) | ✅ | ➖ | ➖ | ➖ |
| Herdr app | 0.1.20, herdr-core 0.1.23 | ✅ | ➖ | ➖ | ➖ |

tmux 3.8 can't pass images through, so mddog refuses it (🚫). tmux 3.9 built with images is supported.

## Checks

Run these in each cell, from the repo root. Note anything odd, even if the check passes.

1. **File list.** `mdd`. The list draws, typing filters it, Enter opens a file.
2. **First paint.** `mdd README.md`. Fonts, tables, and code colors look right. The page paints in under a second.
3. **Rich content.** `mdd fixtures/gfm.md`. Math, Mermaid, alerts, and the relative image `diagram.svg` draw.
4. **Scroll.** `j` `k`, `Space` `b`, `g` `G`, and the mouse wheel, many times down and then many times up, paced and in a fast burst. No blank or stale tiles, no tearing, no lag.
5. **Overlays.** `?` help, `t` table of contents (also `t` twice fast), `/` search with `n` `N`. Each opens and closes cleanly.
6. **Mouse.** Click a heading link. Drag to select, then `Cmd-c`. Check the clipboard with `pbpaste`. With `copy_on_select = true`, the drag alone copies.
7. **Local links.** In `README.md`, click the `docs/themes.md` link. The doc opens, and `Backspace` returns to the same place. In a page in this repo, a link written `[main](src/main.rs#L10)` opens `src/main.rs` as code at line 10, and `Backspace` returns.
8. **Zoom.** `Cmd-+` twice, then `Cmd--` twice. The page lays out again at each font size, with no stale tiles.
9. **Resize.** Resize the window (and the pane, in a multiplexer). The page lays out again at the new width, with no leftover TOC or status bar.
10. **Edit and reload.** `e`, change a line, save, quit the editor. The viewer shows the change. Append to the file from another shell too, to check live reload.
11. **Standard input.** `cat README.md | mdd` paints the page. `mdd -` says it waits for typed input. `Ctrl-D` on empty input exits 2 with usage, and `Ctrl-C` exits 130.
12. **Quit.** `q`. The shell comes back clean, with no leftover images.
13. **Panes and tabs** (multiplexer only). Split the pane, switch tabs, and zoom. Images stay in mddog's pane and come back when you return.

In a 🚫 cell, run `mdd README.md`, `mdd`, and `cat README.md | mdd`. Each must print the refusal and exit 1, and leave the shell clean. In tmux, also try `set -g allow-passthrough on`.

The refusal messages:

- tmux without images: "mdd: this tmux can't pass images through. Requires more recent, unreleased tmux changes. Install it with `brew install --HEAD tmux` or build from source with `./configure --enable-images`. Run it in Ghostty, Herdr, iTerm2, Kitty, Konsole, WezTerm, or Rex."
- zellij: "mdd: mddog doesn't support zellij yet because zellij 0.45 garbles scrolled images (zellij-org/zellij#5573 and #5648). Run mdd outside zellij."
- Warp: "mdd: Warp doesn't support image cropping, which mddog requires for scrolling. Use Ghostty, Herdr, iTerm2, Kitty, Konsole, WezTerm, or Rex."

In tmux, also check that `tmux display -p '#{pane_title}'` doesn't show `Gi=`.

## Results

### Ghostty

- Alone: all 12 checks pass. README paints in about 0.3 s, and `G` settles in about 0.5 s.
- Herdr TUI: all 13 checks pass. README paints in steps: the large image is cut off at 0.5 s and complete by 1.2 s. A tab switch repaints in under 0.4 s.
- tmux and zellij: refuse as expected. `allow-passthrough` doesn't change anything.

### kitty

- Alone: all 12 checks pass. README paints in about 0.4 s, and `G` settles in about 0.4 s. `Backspace` after a local link returns a frame identical to the one before the click.
- Herdr TUI: all 13 checks pass. README is complete by 1 s, and `G` settles in about 0.2 s.
- tmux and zellij: refuse as expected.

### WezTerm

- Alone: ⚠️ `Cmd-c` empties the clipboard. WezTerm's default `Cmd-c` binding takes the key and copies its own empty selection, so it overwrites what mddog copied on release. The README's fix (`enable_kitty_keyboard = true`, and remove the `Cmd-c` binding) wasn't tested. Everything else passes, and `G` settles in about 1 s.
- Herdr TUI: ⚠️ the same `Cmd-c` problem. Scrolling is clean, `G` settles in about 0.5 s, and one wheel step fills within 0.2 s.
- tmux and zellij: refuse as expected. WezTerm no longer crashes, because mddog refuses zellij before it draws.

### iTerm2

- Alone: ⚠️ `Cmd-c` doesn't reach mddog, as the README says, so it copies nothing. Drag with `copy_on_select = true` works. The rest passes, `G` settles in under 0.5 s, and `t` then Esc, `t` twice, and a resize don't leave anything behind. Synthetic wheel events reach iTerm2, and scrolling with them is clean.
- Herdr TUI: ⚠️ slow, and `Cmd-c` shows iTerm2's "mouse reporting has prevented making a selection" banner, which stays up. README takes about 3.5 s to paint, `G` takes 1.5 to 2 s, and returning from a local link takes 3.5 to 5.5 s. This is the Herdr TUI sending iTerm2 every image as inline base64 ([herdr#5512](https://github.com/herdrdev/herdr/issues/5512)). Panes, tabs, and zoom work.
- tmux and zellij: refuse as expected.

### Warp

- Alone: refuses as expected. No onboarding or sign-in was needed.
- Herdr TUI: ❌ the Herdr TUI hides Warp's name, so mddog runs, and scrolling is broken. `j`, `Space`, and the wheel change the percent but not the picture. `G` draws the end of the file squashed into the top third, with "The fixture ends here." three times. The page is also stretched sideways from the first paint, and a pane split lays it out squashed. The file list, overlays, `q`, and pane zoom work. The other checks weren't run after scrolling failed.
- tmux and zellij: refuse as expected.

### Rex

Rex reports `TERM_PROGRAM=rex` and speaks the kitty graphics protocol. Rex has its own panes and session persistence, so the Herdr TUI, tmux and zellij were skipped there.

- Alone: all 12 checks pass, including `Cmd-c`. `G` settles in under 1 s.
- Rex's own panes and tabs: a split lays mddog out again at the narrower width, with the image inside its pane. A new tab doesn't show any image from mddog's tab. Zoom Pane couldn't be tested. Rex's pane focus moved to the other pane after a tab closed, which is a Rex quirk.
- Light and dark, on a Linux Rex server with an iPad client: a pane answers OSC 11 with `rgb:ffff/ffff/ffff` and `CSI ? 997 ; 2 n` under a light client theme, and `rgb:0e0e/1111/1717` and `CSI ? 997 ; 1 n` under a dark one. With mode 2031 on, a switch of the client's theme sends `CSI ? 997 n` unprompted, and OSC 11 then answers the new background. A new pane answers `CSI ? 997 ; 1 n` and ignores OSC 11 for about its first 0.6 s.

### Herdr app

Herdr 0.1.20 with herdr-core 0.1.23. Panes answer as Ghostty (`TERM_PROGRAM=ghostty`, XTVERSION `ghostty 1.3.2-dev`) and set `HC_TERMINAL_ID`.

- Alone: all 13 checks pass, including `Cmd-c`. README paints in 0.23 s, and `G` settles in 0.25 s. mddog survives `herdr-app do app.restart`.
- Herdr shows images in sRGB, so mddog uses Display P3 only when `GHOSTTY_RESOURCES_DIR` is set.
- Linux, over SSH and in a space on a remote machine: the page draws, scrolls and copies. Over SSH, copies over 1 MiB don't reach the clipboard.
- ⚠️ A new tab that starts `mdd` directly gets its real size 4 to 54 s late, after a 120x40 stand-in.
- ⚠️ After `herdr-app do app.zoom_in`, the pty size sometimes lags one zoom step behind. A plain shell shows it too.
- Seen twice, not reproduced: an empty pane where the page should be, after a link and after the editor.

## Linux

Build under test: `ca3f475`, a release build run in Debian 12 on aarch64 (Docker), in each terminal under Xvfb with software OpenGL. Agents drove the terminals with `xdotool` keys and checked screenshots. Fonts: Noto, Noto CJK, Noto Color Emoji, DejaVu and STIX from Debian packages.

| Terminal | Version | Alone | Notes |
| --- | --- | --- | --- |
| kitty | 0.26.5 | ✅ | Shared memory and direct transfer. Answers OSC 11, not `CSI ? 996 n`, so live scheme changes need a newer kitty |
| Konsole | 22.12.3 | ✅ | Direct transfer only (shared memory and temp files answer `ENOTSUPPORTED`). Answers OSC 11 |
| kitty | 0.51.0 | ✅ | Ubuntu 24.04 on x86_64 (a Google Cloud VM). Answers `CSI ? 996 n` and sends mode 2031 reports: `kitty @ set-colors background=#ffffff` turned the page light. A drag with `copy_on_select` reached the X clipboard through OSC 52 |
| Ghostty | 1.4.0 | ✅ | Same VM, from the snap. Answers `CSI ? 996 n` with the desktop's scheme (light), not its dark background, so mddog takes OSC 11 over it. A drag with `copy_on_select` reached the X clipboard |
| WezTerm | 20240203-110809 | ✅ | Same VM, from the release `.deb`, software renderer. Open, page down, and search work. Answers `CSI 16 t` with an 8x16 cell while its window holds 10x22 cells, and mddog takes the window's |
| kitty on Wayland | 0.51.0 | ✅ | Same VM, under a headless sway. The page draws as on X11 |
| Alacritty, xterm, GNOME Terminal, foot | Ubuntu 24.04 packages (Alacritty 0.13.2, foot 1.16.2 under sway) | 🚫 | mddog says the terminal can't show images and exits with code 1 |
| tmux | Ubuntu 24.04 package | 🚫 | mddog refuses with the tmux message |

Checks: open a file, page down, search, the theme list with Follow terminal, the file list with a filter and its preview, opening a file from the list, light and dark from the terminal's background, and a page that scales with a bigger terminal font. The Ubuntu VM round also ran the full test suite natively, built the static x86_64 release binary, and installed it with `install.sh`. In kitty, a click on a link ran `xdg-open` with its URL, and with no `xdg-open` the status row said links can't open. Pages rendered in Japanese, German, and C locales.

Distros, each in a container on that VM, with the static x86_64 binary and one font package: Alpine, Fedora, Arch, Ubuntu, Debian, and a NixOS-style setup (fonts in `/nix/store`, a generated `/etc/fonts/fonts.conf`, no `fc-match`). All drew the page. Remote https images loaded on all but Debian slim, which ships no CA certificates. With no fonts at all, mddog names the package to install.

Not checked on Linux: a physical HiDPI screen with fractional scaling (Xvfb can't fake one for kitty), and the Herdr TUI.

## Bugs

1. **Warp inside the Herdr TUI isn't refused.** Inside the Herdr TUI, `TERM_PROGRAM` is `herdr`, so the Warp check misses it, and the page garbles as described under Warp. Repro: in Warp, run `herdr`, then `mdd fixtures/gfm.md` and `G`. Not fixable from the environment: a Herdr TUI session keeps the `WARP_*` variables of the terminal it first started in, even in panes opened later from another terminal.

## Known causes

- zellij 0.45 re-encodes kitty images itself. It caches crops by cell size only, so different crops collide ([zellij#5573](https://github.com/zellij-org/zellij/issues/5573), fixed on main by [#5623](https://github.com/zellij-org/zellij/pull/5623), unreleased), and it leaves the old copy on screen when it replaces one ([#5648](https://github.com/zellij-org/zellij/pull/5648), open). Before mddog refused zellij, this garbled every terminal and crashed WezTerm ("Failed to allocate ~11M quads").
- Warp ignores the source rectangle on a kitty `a=p` placement, so it draws the whole tile and never moves it. mddog scrolls by cropping tiles, so the page can't scroll there.
- The Herdr TUI sends images to the outer terminal as temp files only for Ghostty. Every other terminal gets inline base64, about 11 MB per tile, which iTerm2 takes about 700 ms to decode ([herdr#5512](https://github.com/herdrdev/herdr/issues/5512)).

## Needs a manual check

1. Trackpad inertia scrolling in the Herdr TUI + iTerm2. It felt odd there and fine in iTerm2 alone.
2. Lag by feel in the Herdr TUI + iTerm2.
3. WezTerm with `enable_kitty_keyboard = true` and its `Cmd-c` binding removed, to confirm the README's fix.
4. Trackpad scrolling by feel in the Herdr app.
