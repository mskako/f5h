# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.3.1] - 2026-12-01

### Fixed

- File dialogs (copy `c`, move `m`, delete `d`, permissions `a`, mkdir `K`) ignored every key, including `Esc` and `Enter`, so the app appeared frozen once a dialog opened — a leftover empty branch from the 0.2.1 code split swallowed the keys before they reached the dialog handler (present since 0.2.1)

## [0.3.0] - 2026-12-01

### Added

- **Proc mode right panel**: FD (lsof-style) and Threads panels replace the old full-screen FD view
  - `f` / `Enter` toggles the FD panel; `T` toggles the Threads panel; panel occupies the right ~40% of the proc list area when the terminal is at least 100 columns wide
  - `Tab` moves focus between the process list and the open panel; cursor on the unfocused side is shown in DarkGray instead of reversed video
  - FD panel resolves `socket:[inode]` targets against `/proc/{pid}/net/{tcp,tcp6,udp,udp6,unix}` to show protocol, local/remote address, and connection state (e.g. `TCP 127.0.0.1:8080→10.0.0.2:443 EST`); manual refresh only (`r`)
  - Threads panel lists TID / state / cumulative CPU time / thread name; auto-refreshes every tick, following the process list cursor
  - Below 100 columns the panel is hidden but a `[FD]`/`[THR]` tag appears in the column header so it's clear a panel is open
- **Tagged file count in the status bar**: when one or more files are tagged with `Space`, the bottom border shows `タグ:N個` / `Tagged:N` next to `F1:ヘルプ` so multi-select state is always visible
- **Threads panel: TIME column** (ps/top style): raw CPU tick count replaced with formatted cumulative CPU time — `m:ss.cc` under one hour, `h:mm:ss` above (matches `top -H`)
- **Threads panel: thread sort toggle** (`s` while the panel is focused): switches between TID ascending and CPU-time descending; the active order is shown as `[TID▲]` / `[TIME▼]` at the right edge of the panel header, and the selected thread is preserved across sorts and auto-refreshes (tracked by TID)
- **Threads panel: selected-thread detail in header**: while the panel has focus, the right side of the 7-row header switches to detail for the selected thread — TID / PID / position (n/m), thread name, state description, cumulative CPU time, priority, nice, and last-run CPU
- **Directory jump (`J`) Tab completion and history**: `Tab` completes the path segment after the last `/` against matching subdirectories (single match completes + appends `/`; multiple matches cycle on repeated `Tab`, wrapping around); hidden directories only match when the typed prefix starts with `.`
  - `Up`/`Down` recall previously-jumped-to directories, most-recent-first, shell-history style — `Up` stashes the in-progress input as a draft and walks older entries, `Down` walks back and restores the draft past the newest entry
  - History persists to `~/.config/f5h/dir_jump_history` (newest first, capped at 200 entries)
- **Search status bar indicator**: after confirming a search (`Enter`), the bottom status bar shows the active pattern and match position, e.g. ` /main 2/5` (pattern truncated to 20 columns; position omitted when there are no matches)
- **Proc mode cgroup panel** (`c`, read-only): third right panel showing the selected process's cgroup v2 chain from root to leaf with per-level CPU % / memory / pids, plus the selected level's `memory.max` / `memory.high` / `cpu.max` / `pids.max`, PSI `some avg10` (cpu / memory / io), and controllers; `Tab` + `j`/`k` picks an ancestor; auto-refreshes and follows the list cursor; `[CG]` tag when too narrow. Reads `/sys/fs/cgroup` directly (new `src/cgroup.rs`)
- **Quit and print directory** (`Q`, action `quit_cd`): quits and prints the directory shown at exit to stdout, so a shell wrapper function can `cd` there; plain `q` prints nothing
- **Proc mode parent jump**: `p` moves the cursor to the selected process's parent (works in list and tree view; repeat to climb ancestors), `Backspace` steps back through the jump history; no-op when the parent isn't listed

### Changed

- **Threads panel header**: the truncated `PID:123` label is gone (the PID is already shown in the 7-row header above); the header is now a properly aligned column header `TID ST TIME NAME` matching the data rows
- **FD panel header**: the truncated `FD:1~` PID display replaced with an untruncated right-aligned `[PID:nnnn]` tag (the panel stays pinned to that PID)
- **Thread cursor tracking**: the Threads panel cursor now tracks the selected thread by TID across auto-refreshes (previously the cursor index was only clamped, so the selection could silently move to a different thread)
- **Search match highlight**: matched rows now use yellow text on a blue background instead of light-green underline — no reversed video, so matches stay distinguishable from the cursor row; configurable via `[colors]` `search_match_fg` / `search_match_bg`

### Fixed

- Proc mode header: a long process-state description (e.g. `スリープ マルチスレッド フォアグラウンド`) could overwrite the right border `│` on the first header row — the available-width calculation omitted the leading ` PID:` label width
- Proc mode borders: missing `┬` junctions where the header's left/right divider meets the top border and where the right panel divider meets the header separator

## [0.2.1] - 2026-06-27

### Added

- **Process tree view** (`t` key in proc mode): toggles between flat sorted list and PPID-based process tree with `├─` / `└─` / `│  ` branch characters; cursor tracks the selected process by PID across refreshes and mode switches
- **Process tree** `t:ツリー` / `t:Tree` entry added to proc mode menu bar
- **PPID column** in process list: shown between PID and USER (list mode: `PID PPID USER %CPU …`; tree mode: `S PID USER CMD`)
- **Full ps-style STAT string**: single-char state + modifiers `<` (high-prio) / `N` (low-prio) / `s` (session leader) / `l` (multi-threaded) / `+` (foreground), e.g. `Ss`, `R<`, `Rl+`
- **Japanese/English process state description** in right header panel: `状態` now shows human-readable text (e.g. `スリープ セッションリーダー` / `Sleeping Session-leader`) derived from the full STAT string

### Changed

- **Process cursor color**: cursor row retains the state-based color (R=yellow / T=cyan / D=green / Z=magenta / S=white / CPU≥50%=red) with reversed-video highlight instead of always appearing white
- **Code split**: large source files extracted into submodules per the 1500-line rule:
  - `src/ui.rs` → dialog render functions moved to `src/ui/dialogs.rs`
  - `src/app.rs` → file operation methods moved to `src/app/ops.rs`; test suite moved to `src/app/tests.rs`
  - `src/main.rs` → large key handlers (`handle_git_dialog_key`, `handle_file_dialog_key`) extracted to `src/keys.rs`

## [0.2.0] - 2026-04-19

### Added

- **Process viewer** (`:proc` in func dialog): top/ps-like process list
  - 7-row FILMTN-style header with two panels:
    - Left: load averages, CPU core count, memory used/total/%, swap, uptime
    - Right: PID, PPID, TTY, user, stat, %CPU, %MEM, VSZ, RSS, command name, full cmdline, start time, elapsed time, CWD, thread count, open FD count
  - Scrollable process list: PID / ユーザ / %CPU / %MEM / VSZ / RSS / STAT / コマンド
  - Row color by STAT: R=yellow / T=cyan / D=green / Z=magenta / S and others=white; CPU ≥ 50% overrides to red
  - Sort (`s`): cycle CPU → MEM → PID → USER → CMD; same key toggles ascending/descending; indicator shown in column header
  - Signal menu (`x`): SIGHUP(1) / SIGINT(2) / SIGKILL(9) / SIGTERM(15) / SIGCONT(18) / SIGSTOP(20); `j`/`k`/`Enter` or direct key
  - FD list (`f`/`Enter`): fd number, type tag (stdin/stdout/stderr/file/socket/pipe/anon), target path; `r` refresh, `Esc`/`q` back
  - F1 help overlay specific to proc/FD mode
  - Mode-aware menu bar: switches to proc/FD-specific key hints when in proc mode
  - Auto-refresh every 500ms (paused while FD list is open)
  - Reads `/proc` filesystem directly — no `ps` subprocess; TTY decoded from tty_nr (pts/N, ttyN, ttySN)
  - Header labels in cyan, values in white; load averages in green; command name in yellow

### Fixed

- Func dialog: selecting a command with `↑`/`↓` (without typing) and pressing `Enter` incorrectly showed "不明なコマンド" — the Enter handler now resolves the selected candidate by index from the filtered list when the input field is empty
- Proc mode top border: trailing `─` of `f5h v0.1` was rendered in yellow instead of cyan
- Proc mode top border: clock is now right-aligned (consistent with file mode)
- Proc mode top border: gap in the border line between count label and fill `─` characters is fixed

## [0.1.3] - 2026-04-16

### Added

- **Sort dialog** (`s` key): sort by name (N), extension (X), size (S), date (T), or none (U); same key toggles ascending/descending; current sort shown as `[X▲]` in the status bar
- **Directory jump** (`J` key): dialog pre-filled with current path; `~` expands to `$HOME`; errors shown inline
- **F1 help overlay**: full key reference; dismissed by any key
- **Success overlay** for git operations: green-bordered dialog shown on completion of add, commit, merge, stash, switch
- **Terminal tab title**: set to `🍥 f5h` on launch, reset on exit (OSC 0 escape sequence)
- **Git submenu** (`b` key) with the following operations:
  - `a` / `A` — `git add` (cursor/tagged files) / `git add .`
  - `c` — commit with message input
  - `f` — `git fetch origin`
  - `p` / `P` — push / pull (fetch + rebase)
  - `m` — `git merge --no-ff @{u}`
  - `s` — switch branch
  - `t` / `T` — stash push (optional message) / stash pop
- SSH passphrase input dialog for remote operations; empty input uses SSH agent
- Ahead/behind commit count next to branch name in the path row (e.g. `main ↑2↓1`)
- Dialog cursor navigation: `j`/`k`/`↑`/`↓` and `Enter` work in the sort dialog, delete confirm dialog, copy/move conflict dialog, and git menu

### Changed

- **Search confirm**: `Enter` now confirms search and keeps match highlights active; `n`/`N` continue navigating matches; `Esc` clears the highlight
- **Menu bar**: added ソート/Sort and 検索/Search entries; renamed HOME → ホーム/Home; removed 名前/Name entry; added ジャンプ/Jump entry
- **Tree pane width**: proportional to terminal width (~20%, clamped 10–40 columns) instead of a fixed 22 columns
- Pull (`P`) changed from `--ff-only` to `--rebase`
- Error dialog now displays full multi-line git output (up to 10 lines)
- Replaced libgit2 dependency with subprocess `git` calls for remote operations

### Fixed

- Sort dialog border no longer has a blank row before the bottom border
- Sort dialog cursor now correctly highlights the selected row (was tracking applied mode instead of cursor position)
- Delete confirm Y/N highlight now follows `h`/`l`/`←`/`→` correctly (was reversed)

## [0.1.2] - 2026-04-08

### Added

- `lookup_action` key dispatch with fallback for Shift+symbol keys (e.g. `!` sent as `Shift+1` by some terminals)
- `first_list_entry_index` / `last_list_entry_index` methods extracted for reuse and testability
- Tests for `lookup_action` fallback behavior and list entry index helpers
- Macro command dialog (`:`) — vi-style command input; `:q` / `:quit` quits the application
- Menu bar now shows `g:先頭` and `G:末尾` entries for first/last navigation

### Changed

- Run dialog key changed from `:` to `x`; `:` is now assigned to the macro command dialog
- Run dialog now shows "--- Press any key to continue ---" after command execution
- `fmt_datetime` now uses `chrono::Local` for correct local-timezone formatting
- `g` / `G` now skip `..` — cursor lands on the first real entry
- Removed unused `is_leap` helper

### Fixed

- Run dialog now uses the currently displayed directory as working directory
- Git status M/A/? marks now appear correctly on files in subdirectories
- Replace `let_chains` with stable equivalents (Rust 1.85/1.86 compatibility)

## [0.1.1] - 2026-03-21

### Added

- macOS `LSCOLORS` support as a fallback when `LS_COLORS` is not set
- Tests covering macOS/Linux color parsing, symlink directory navigation, and quoted program arguments

### Changed

- Clock display color changed from white to yellow (default)
- Replaced `df`-based volume detection with `statvfs` / `statfs` / `/proc/self/mountinfo`
- Symlinks to directories treated as enterable while keeping symlink-specific file info
- Ignored `..` in tag toggling and tag-all operations
- Improved external program launching to respect quoted arguments and backslash escapes

### Fixed

- Symlink file info no longer depends on platform-specific `file` output
- `if-newer` tests no longer rely on sub-second filesystem timestamp resolution
- Fixed statvfs field type mismatch on macOS

## [0.1.0] - 2026-03-20

### Added

- FILMTN-style layout: volume info panel, file info panel, multi-column file list
- Vim-style `hjkl` navigation, page scrolling, jump to first/last
- 1 / 2 / 3 / 5 column display modes (`!` `@` `#` `%`)
- File tagging: `Space` (tag + move down), `Home` (toggle all)
- File operations: copy (`c`), move (`m`), delete (`d`), rename (`n`), chmod (`a`), mkdir (`K`)
- FILMTN-style conflict dialog: U/O/C/N + Shift for batch + Esc to abort
- Same-directory copy → new name sub-dialog
- Open file in editor (`e`) or associated program (`Enter`)
- Directory tree pane (`Tab` to toggle)
- Git integration: branch display, per-file status prefix (M / A / ? / D)
- `LS_COLORS`-based file coloring with cursor reverse-video highlight
- Configurable keybindings, editor, pager, per-extension programs, and UI colors via `~/.config/f5h/config.toml`
- Permission error handling: error overlay on failed navigation or file reload
