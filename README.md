# f5h

A Unix TUI file manager inspired by FILMTN, a DOS-era file manager for PC-98 by K. Ishida (1996).

> 日本語版は [docs/README.ja.md](docs/README.ja.md) をご覧ください。

```
e:Edit  x:Run  ::Func  b:Git  Tab:Tree  s:Sort  /:Search  ~:Home  J:Jump  K:MkDir  c:Copy  m:Move  d:Del  a:Perm  q:Quit
╭─ Volume Info ───────────────── Path ─── 12:34:56 ─── f5h v0.2.0 ─╮
│ /dev/sda1 (ext4)            │ /home/user/src                         main ↑2↓1 │
 Free:          897Gi ├─ File Info ──────────────────────────────────────────────────┤
 Curr:  204800  12Fs │ File: main.rs                                                  │
 Total:         976Gi │ Type: Rust source text                                        │
 Used:          79Gi │ Size: 49152  Blk:96  Inode:1234567  Links:1   Mod: 2026-03-15 12:00:00 │
 Usage:           8 % │ Perm: -rw-r--r--  Own: user:user                                      │
├─────────────────────┴──────────────────────────────────────────────────────────────┤
│*M main.rs      49152  2026-03-15 12:00 │   Cargo.toml    512  2026-01-01 00:00   │
│ A lib.rs        8192  2026-03-10 09:30 │   README.md    2048  2026-03-15 11:00   │
│   tests/        <DIR> 2026-02-01 14:00 │                                         │
╰──── / mai█                                    F1:HELP [N▲]   1/  1 Page ╯
```

## Features

- Original FILMTN-style layout: volume info panel, file info panel, multi-column file list
- Vim-style `hjkl` navigation + page scrolling
- 1/2/3/5 column display modes (`!` `@` `#` `%`)
- File tagging with `Space` (tag + move) and `Home` (toggle all); tagged count shown in the status bar
- **File operations**: copy (`c`), move (`m`), delete (`d`), chmod (`a`), mkdir (`K`)
  - FILMTN-style conflict dialog with U:if-newer / O:overwrite / C:rename / N:skip + Shift+ batch mode
  - All option dialogs support `j`/`k`/`↑`/`↓` + `Enter` for keyboard-only navigation
- **Sort** (`s`): by name, extension, size, or date; toggle ascending/descending with repeated press
- **Directory jump** (`J`): type any path to navigate directly; `~` expands to `$HOME`; `Tab` completes subdirectory names (cycles multiple matches); `Up`/`Down` recall previously-jumped-to directories (persisted across restarts)
- **Git integration** (`b` key): add, commit, fetch, push, pull (rebase), merge, switch branch, stash
  - Branch name with ahead/behind count (e.g. `main ↑2↓1`) in the path row
  - Per-file git status in the file list prefix column (M / A / ? / D)
- **Incremental filename search** (`/`): partial match with regex support; `n`/`N` for next/prev; highlights persist after `Enter`; cleared automatically on directory change
- **Func dialog** (`:`): command palette with filtered list, Tab completion — `:mv`, `:mkdir`, `:proc`, `:q`
- **Process viewer** (`:proc`): top/ps-like process list with signal sending, FD inspection, and thread listing in a right-side panel (see below)
- **F1 help overlay**: full key reference
- File coloring from `LS_COLORS` (Linux) or `LSCOLORS` (macOS)
- Symlink-aware navigation
- Extension-to-program associations (open PDFs with Evince, images with feh, etc.)
- Fully configurable UI colors and keybindings via TOML
- Terminal tab title set to `🍥 f5h` on launch
- Root user indicator: red/black blinking stripe in bottom border when running as root

## Requirements

- Rust (edition 2024)
- Linux / macOS
- A [Nerd Fonts](https://www.nerdfonts.com/) compatible terminal (for the git branch icon)

## Installation

```bash
git clone https://github.com/mskako/f5h
cd f5h
cargo build --release
cp target/release/f5h ~/.local/bin/
```

## Key Bindings

All bindings (except arrow keys) are remappable in `config.toml`.

### Navigation

| Key | Action |
|---|---|
| `j` / `↓` | Move down |
| `k` / `↑` | Move up |
| `h` / `←` | Move left (column) |
| `l` / `→` | Move right (column) |
| `g` / `G` | First / last entry |
| `PageUp` / `PageDown` | Previous / next page |
| `Enter` | Enter directory / open file |
| `Backspace` | Parent directory |
| `~` | Home directory |
| `Space` | Tag current entry + move down |
| `Home` | Toggle tag on all entries |
| `!` `@` `#` `%` | 1 / 2 / 3 / 5 column mode |
| `Tab` | Directory tree pane (toggle) |
| `q` | Quit (shell stays in the directory it was launched from) |
| `Q` | Quit and print the current directory to stdout, e.g. for a shell wrapper that `cd`s there — see [Quit and cd](#quit-and-cd) below |

### Quit and cd

f5h is a subprocess, so it cannot change your shell's working directory by itself. `Q` prints the directory shown when you quit to stdout (nothing is printed for a plain `q`); wrap the binary in a shell function to `cd` into it:

```sh
# ~/.bashrc or ~/.zshrc
f5h() {
    local dir
    dir=$(command f5h "$@")
    [ -n "$dir" ] && cd -- "$dir"
}
```

### File Operations

| Key | Action |
|---|---|
| `c` | Copy (tagged files or cursor entry) |
| `m` | Move |
| `d` | Delete |
| `a` | Change permissions (octal chmod) |
| `e` | Open in editor |
| `K` | Make directory |
| `J` | Directory jump |
| `s` | Sort dialog |

### Search

| Key | Action |
|---|---|
| `/` | Open incremental search bar |
| `n` | Jump to next match |
| `N` | Jump to previous match |

Type to search (partial match, case-insensitive, regex supported). `Enter` confirms and keeps highlights active. `Esc` cancels and returns to the original position. After confirming, `n`/`N` continue navigating matches, and the status bar shows the active pattern and match position (e.g. ` /main 2/5`). `Esc` in normal mode clears the highlights. Navigating to a different directory clears the search automatically. Matched rows are highlighted with yellow text on a blue background (no reversed video, so they stay distinguishable from the cursor row's ls-color reversed-video highlight); the colors can be changed with `search_match_fg` / `search_match_bg` under `[colors]`.

### Sort Dialog (`s`)

| Key | Action |
|---|---|
| `N` | Sort by name |
| `X` | Sort by extension |
| `S` | Sort by size |
| `T` | Sort by date |
| `U` | No sort (filesystem order) |
| `j`/`k`/`↑`/`↓` | Move cursor |
| `Enter` | Apply selected sort |

Pressing the same sort key again toggles ascending/descending order. The current sort is shown in the status bar as `[N▲]` / `[X▼]` etc.

### Func Dialog (`:`)

Press `:` to open the Func dialog — a command palette with a filtered list and Tab completion.

| Command | Action |
|---|---|
| `:mv <name>` | Rename cursor file |
| `:mkdir <name>` | Create directory |
| `:proc` | Open process viewer |
| `:q` / `:quit` | Quit |
| `:help` | Show all commands |

Type to filter commands. `Tab` completes the first match. `↑`/`↓` moves selection. `Enter` executes. `Esc` closes.

### Git Submenu (`b`)

Press `b` to open the git submenu. Use `j`/`k`/`↑`/`↓` to move the cursor and `Enter` to execute, or press the key letter directly.

| Key | Action |
|---|---|
| `a` | `git add` cursor / tagged files |
| `A` | `git add .` |
| `c` | Commit (prompts for message) |
| `f` | `git fetch origin` |
| `p` | `git push` |
| `P` | `git pull --rebase` |
| `m` | `git merge --no-ff @{u}` |
| `s` | Switch branch |
| `t` | Stash push (optional message) |
| `T` | Stash pop |

Remote operations (fetch / push / pull) prompt for an SSH passphrase. Leave blank to use the SSH agent.

### Process Viewer (`:proc`)

Open with `:proc` in the func dialog. Shows a top/ps-like process list with a 7-row system-info header. The FD, Threads, and cgroup views are right-side panels (not full-screen) — they open next to the process list when the terminal is at least 100 columns wide.

```
t:Tree  T:Threads  c:Cgroup  p:Parent  f:FD  Tab:Panel  x:Kill  r:Refresh  s:Sort  q:Close
╭─ Process ─── 123 ──────────────────────────── 12:34:56 ─── f5h v0.2.0 ─╮
│ Load 0.12 0.08 0.05       │ PID:  1234  PPID:   1  TTY:pts/0            │
│ CPU  8 cores              │  User:alice       State:Sleeping High-prio   │
│ Mem  4.2Gi/15.5Gi  27%   │ %CPU: 2.3  %MEM: 1.1  VSZ:  45Mi  RSS: 12Mi │
│ Swap 0B/2.0Gi     0%     │ CMD: cargo                                    │
│ Up   2d 03:12:45          │ args: cargo run --release                    │
│                           │ Started: 2026-04-18 09:12  Elapsed: 00:05:21 │
│                           │ CWD: /home/user/project  Threads:4  FDs:12   │
├───────────────────────────┴─────────────────────────────┬──────────────┤
│   PID   PPID USER      %CPU  %MEM     VSZ    RSS│  FD  TYPE [PID:1234]│
│  1234      1 alice      2.3   1.1   45Mi   12Mi │  3  socket TCP...   │
╰── T:Threads  f:FD  Tab:Panel  x:Kill  r:Refresh ─┴──────────────────╯
```

**Header panels:**

| Left panel | Right panel |
|---|---|
| Load averages (1/5/15 min) | PID, PPID, TTY, User |
| CPU core count | State (human-readable: e.g. "Sleeping High-prio") |
| Memory used/total/% | %CPU, %MEM, VSZ, RSS |
| Swap used/total | Command name |
| Uptime | Full cmdline (args) |
| | Start time, elapsed time |
| | CWD, thread count, open FDs |

**Process list columns:** PID / PPID / USER / %CPU / %MEM / VSZ / RSS / STAT / COMMAND

`STAT` shows the full ps-style string: `S` (sleeping), `R` (running), `D` (disk sleep), `Z` (zombie), `T` (stopped) plus modifiers: `<` high-priority, `N` low-priority, `s` session leader, `l` multi-threaded, `+` foreground.

**Process list keys:**

| Key | Action |
|---|---|
| `j` / `k` / `↑` / `↓` | Move cursor (list) / scroll (focused panel) |
| `g` / `G` | First / last entry (list) / top / bottom (focused panel) |
| `PageUp` / `PageDown` | Scroll page (list or focused panel) |
| `t` | Toggle process tree view |
| `T` | Toggle Threads panel (right side) |
| `c` | Toggle cgroup panel (right side) |
| `p` | Jump to the parent process (repeat to climb ancestors) |
| `Backspace` | Go back to where you were before `p` |
| `s` | Cycle sort mode (CPU → MEM → PID → USER → CMD); same key toggles asc/desc. Threads panel focused: toggle thread sort TID ⇔ CPU time |
| `x` | Open signal menu for selected process |
| `f` / `Enter` | Toggle FD panel (right side) for selected process |
| `Tab` | Move focus between process list and open panel |
| `r` | Refresh — process list (list focus) or reload panel (panel focus) |
| `F1` | Help overlay |
| `q` / `Esc` | Panel focused → back to list; list focused with panel open → close panel; else → return to file manager |

**Row colors** (CPU ≥ 50% overrides state color):

| STAT | Color |
|---|---|
| `R` (running) | Yellow |
| `T` / `t` (stopped / traced) | Cyan |
| `D` (disk sleep) | Green |
| `Z` (zombie) | Magenta |
| `S`, `I`, others | White |
| CPU ≥ 50% | Red |

The cursor row applies the same color with reversed video, so the state remains visible.

**Process tree view** (`t`): toggles between the flat sorted list and a PPID-based process tree. Processes are displayed with `├─` / `└─` / `│  ` branch characters. The cursor tracks the selected process by PID across refreshes and mode switches.

**Signal menu** (`x`): use `j`/`k`/`Enter` or press the letter key directly.

| Key | Signal |
|---|---|
| `h` | SIGHUP (1) — reload / restart |
| `i` | SIGINT (2) — interrupt (Ctrl+C) |
| `k` | SIGKILL (9) — force kill |
| `t` | SIGTERM (15) — terminate |
| `c` | SIGCONT (18) — continue |
| `s` | SIGSTOP (20) — stop |

**FD panel** (`f` / `Enter`): right-side scrollable list of open file descriptors for the selected process. Columns: fd number, type tag (stdin / stdout / stderr / file / socket / pipe / anon), target info; the pinned PID is shown as `[PID:nnnn]` at the right edge of the panel header. Socket fds are resolved against `/proc/{pid}/net/{tcp,tcp6,udp,udp6,unix}` to show `PROTO local→remote STATE` (e.g. `TCP 127.0.0.1:8080→10.0.0.2:443 EST`). Manual refresh only (`r`); pinned to the PID it was opened for. If `/proc/{pid}/fd` is not readable (permission denied), an error message is shown in red.

**Threads panel** (`T`): right-side scrollable list of `TID / state / TIME / name` for the process under the list cursor, where `TIME` is cumulative CPU time in ps/top format (`m:ss.cc` under one hour, `h:mm:ss` above). Unlike the FD panel, it auto-refreshes every tick and follows the list cursor as you move it.

While the Threads panel is focused (`Tab`), the right side of the 7-row header switches to detail for the selected thread: TID, PID, position (n/m), thread name, state description, cumulative CPU time, priority, nice, and last-run CPU. Pressing `s` toggles the sort order between TID ascending and CPU-time descending — the active order is shown as `[TID▲]` / `[TIME▼]` in the panel header, and the selected thread is kept selected across sorts and refreshes.

**cgroup panel** (`c`, read-only): shows the cgroup v2 hierarchy of the process under the list cursor, from the root down to its own cgroup (e.g. `/ → user.slice → user-1000.slice → session-1.scope`), with CPU % (sampled between refreshes), `memory.current`, and `pids.current` for each level. Below the chain, the selected level's detail is shown: memory current / `memory.max` / `memory.high`, `cpu.max` quota, `pids.max`, PSI pressure (`some avg10` for cpu / memory / io; yellow ≥ 10, red ≥ 50), and enabled controllers. Focus the panel (`Tab`) and use `j`/`k` to pick an ancestor and see its limits. Data is read directly from `/sys/fs/cgroup`; auto-refreshes every tick and follows the list cursor.

All panels require a terminal at least 100 columns wide to display; below that, the panel stays open but hidden, and a `[FD]` / `[THR]` / `[CG]` tag appears in the column header as a reminder. Press `Tab` to move focus into an open panel (`j`/`k`/`g`/`G`/PageUp/PageDown scroll it) and `Tab`/`Esc`/`q` to move focus back.

The process list auto-refreshes every 500 ms. All process data is read directly from `/proc` — no `ps` subprocess is spawned. TTY is decoded from the kernel tty_nr field (`pts/N`, `ttyN`, `ttySN`).

### Copy / Move Conflict Dialog

When a destination file already exists. Use `j`/`k`/`↑`/`↓` + `Enter`, or press the key letter directly.

| Key | Action |
|---|---|
| `u` | Copy/move if source is newer |
| `o` | Overwrite |
| `c` | Rename, then copy/move |
| `n` | Skip |
| `U` `O` `N` (uppercase) | Same, but apply to **all remaining** conflicts |
| `Esc` | Abort entire operation |

## File List Prefix

```
*M main.rs      49152  2026-03-15 12:00
^^
||
|+-- git status: M=modified  A=added  ?=untracked  D=deleted
+--- tag marker: * = tagged (shown in yellow)
```

The cursor row is highlighted with reverse-video. The 3-character prefix is intentionally not reversed so tags and git status remain readable.

## Configuration

Config file: `~/.config/f5h/config.toml`

All sections and keys are optional.

### [programs]

```toml
[programs]
editor = "vim"   # fallback: $EDITOR → nano
pager  = "less"  # fallback: $PAGER  → less
pdf    = "evince"
jpg    = "feh"
png    = "feh"
mp4    = "mpv"
```

### [display]

```toml
[display]
show_hidden = false   # show dotfiles
```

### [colors]

```toml
[colors]
border = "cyan"    # box-drawing characters
title  = "yellow"  # section headers and version string
label  = "cyan"    # field labels
unit   = "cyan"    # measurement units (Gi / Ki / B / %)
date   = "white"   # file timestamps
clock  = "white"   # live clock
search_match_fg = "yellow"  # search match text color
search_match_bg = "blue"    # search match background color
ls_colors = ""     # empty = use $LS_COLORS / $LSCOLORS
```

Available color names: `black` `darkgray` `red` `lightred` `green` `lightgreen` `yellow` `lightyellow` `blue` `lightblue` `magenta` `lightmagenta` `cyan` `lightcyan` `white` `lightgray`

### [keys]

Default bindings (all remappable):

```toml
[keys]
move_up      = "k"
move_down    = "j"
move_left    = "h"
move_right   = "l"
first_entry  = "g"
last_entry   = "G"
page_up      = "PageUp"
page_down    = "PageDown"
enter        = "Enter"
parent_dir   = "Backspace"
home_dir     = "~"
tag_move     = "Space"
tag_all      = "Home"
quit         = "q"
quit_cd      = "Q"
col_mode_1   = "!"
col_mode_2   = "@"
col_mode_3   = "#"
col_mode_5   = "%"
copy         = "c"
move         = "m"
delete       = "d"
attr         = "a"
edit         = "e"
mkdir        = "K"
dir_jump     = "J"
sort         = "s"
tree_toggle  = "Tab"
run          = "x"
func         = ":"
git          = "b"
search       = "/"
search_next  = "n"
search_prev  = "N"
```

Key string format: `"a"` `"Enter"` `"Backspace"` `"Tab"` `"Space"` `"Esc"` `"PageUp"` `"PageDown"` `"Home"` `"End"` `"F1"`–`"F12"` `"Ctrl+a"` `"Shift+x"` `"Alt+x"`

Arrow keys are hardcoded aliases for `hjkl` and cannot be rebound.

## License

MIT

## Disclaimer

THIS SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND. **Use of file operation commands (copy, move, delete, chmod) is entirely at your own risk. Always keep backups of important data. The authors accept no responsibility for any data loss.**

## Acknowledgements

Inspired by FILMTN for PC-98 DOS by K. Ishida (1996). This project aims to bring a similar compact, keyboard-driven feel to modern Unix terminals.
