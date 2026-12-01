use anyhow::Result;

// ── Data types ─────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct ProcEntry {
    pub pid: u32,
    pub ppid: u32,
    pub user: String,
    pub cpu: f32,
    pub mem: f32,
    pub vsz: u64, // KB
    pub rss: u64, // KB
    pub stat: String, // e.g. "S<s", "Rl+", "Z"
    pub command: String,
}

/// プロセスツリー表示用の1行
pub struct ProcTreeRow {
    pub idx: usize,      // proc_entries へのインデックス
    pub prefix: String,  // "  ├─ " / "  └─ " など
}

/// stat 文字列を日本語で説明する
pub fn stat_to_ja(stat: &str) -> String {
    let mut parts = Vec::new();
    match stat.chars().next().unwrap_or(' ') {
        'R' => parts.push("実行中"),
        'S' => parts.push("スリープ"),
        'D' => parts.push("I/O待ち"),
        'Z' => parts.push("ゾンビ"),
        'T' => parts.push("停止"),
        't' => parts.push("トレース"),
        'I' => parts.push("アイドル"),
        _   => parts.push("?"),
    }
    for ch in stat.chars().skip(1) {
        match ch {
            '<' => parts.push("高優先"),
            'N' => parts.push("低優先"),
            'L' => parts.push("ページLock"),
            's' => parts.push("セッションL"),
            'l' => parts.push("マルチスレッド"),
            '+' => parts.push("フォアグラウンド"),
            _   => {}
        }
    }
    parts.join(" ")
}

/// stat 文字列を英語で説明する
pub fn stat_to_en(stat: &str) -> String {
    let mut parts = Vec::new();
    match stat.chars().next().unwrap_or(' ') {
        'R' => parts.push("Running"),
        'S' => parts.push("Sleeping"),
        'D' => parts.push("I/O wait"),
        'Z' => parts.push("Zombie"),
        'T' => parts.push("Stopped"),
        't' => parts.push("Traced"),
        'I' => parts.push("Idle"),
        _   => parts.push("?"),
    }
    for ch in stat.chars().skip(1) {
        match ch {
            '<' => parts.push("High-prio"),
            'N' => parts.push("Low-prio"),
            'L' => parts.push("PageLocked"),
            's' => parts.push("Session-leader"),
            'l' => parts.push("Multi-threaded"),
            '+' => parts.push("Foreground"),
            _   => {}
        }
    }
    parts.join(" ")
}

/// 親→子マップを DFS してツリー行リストを生成する
fn proc_tree_dfs(
    idx: usize,
    prefix: &str,
    is_last: bool,
    is_root: bool,
    entries: &[ProcEntry],
    children: &std::collections::HashMap<u32, Vec<usize>>,
    rows: &mut Vec<ProcTreeRow>,
) {
    let (my_prefix, child_prefix) = if is_root {
        (String::new(), "  ".to_string())
    } else {
        let conn = if is_last { "└─ " } else { "├─ " };
        let cont = if is_last { "   " } else { "│  " };
        (format!("{}{}", prefix, conn), format!("{}{}", prefix, cont))
    };
    rows.push(ProcTreeRow { idx, prefix: my_prefix });
    let pid = entries[idx].pid;
    if let Some(kids) = children.get(&pid) {
        let mut sorted = kids.clone();
        sorted.sort_by_key(|&i| entries[i].pid);
        let n = sorted.len();
        for (j, &ki) in sorted.iter().enumerate() {
            proc_tree_dfs(ki, &child_prefix, j + 1 == n, false, entries, children, rows);
        }
    }
}

/// プロセスエントリからツリー表示行リストを生成する
pub fn build_proc_tree(entries: &[ProcEntry]) -> Vec<ProcTreeRow> {
    use std::collections::HashMap;
    let pid_to_idx: HashMap<u32, usize> = entries.iter().enumerate().map(|(i, e)| (e.pid, i)).collect();
    let mut children: HashMap<u32, Vec<usize>> = HashMap::new();
    for (i, e) in entries.iter().enumerate() {
        let parent = if pid_to_idx.contains_key(&e.ppid) { e.ppid } else { 0 };
        children.entry(parent).or_default().push(i);
    }
    let mut roots = children.get(&0).cloned().unwrap_or_default();
    roots.sort_by_key(|&i| entries[i].pid);
    let mut rows = Vec::new();
    let n = roots.len();
    for (i, &ri) in roots.iter().enumerate() {
        proc_tree_dfs(ri, "", i + 1 == n, true, entries, &children, &mut rows);
    }
    rows
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RightPanel {
    #[default]
    None,
    Fd,
    Threads,
    Cgroup,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProcSortMode {
    Cpu,
    Mem,
    Pid,
    User,
    Command,
}

impl ProcSortMode {
    /// デフォルトの昇順フラグ（false = 降順 = 大きい値が上）
    pub fn default_asc(self) -> bool {
        match self {
            ProcSortMode::Cpu | ProcSortMode::Mem => false,
            _ => true,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ProcSortMode::Cpu => "CPU",
            ProcSortMode::Mem => "MEM",
            ProcSortMode::Pid => "PID",
            ProcSortMode::User => "USER",
            ProcSortMode::Command => "CMD",
        }
    }
}

/// システム全体の情報
pub struct SysInfo {
    pub load_1: f32,
    pub load_5: f32,
    pub load_15: f32,
    pub mem_used: u64,   // bytes
    pub mem_total: u64,  // bytes
    pub swap_used: u64,  // bytes
    pub swap_total: u64, // bytes
    pub cpu_online: u32,
    pub uptime_secs: u64,
}

/// 選択中プロセスの詳細情報
#[derive(Clone, Debug, Default)]
pub struct ProcDetail {
    pub pid: u32,
    pub ppid: u32,
    pub tty: String,
    pub user: String,
    pub stat: String,
    pub command: String,
    pub cpu: f32,
    pub mem: f32,
    pub vsz: u64, // KB
    pub rss: u64, // KB
    pub cmdline: String,
    pub cwd: String,
    pub started_str: String,
    pub elapsed_str: String,
    pub fd_count: usize,
    pub threads: u32,
}

pub struct ProcSignalMenu {
    pub cursor: usize,
    pub pid: u32,
    pub proc_name: String,
}

/// スレッドエントリ（/proc/{pid}/task/{tid} から収集）
#[derive(Clone, Debug)]
pub struct ThreadEntry {
    pub tid: u32,
    pub name: String,
    pub state: char,
    pub cpu_ticks: u64, // utime + stime
    pub priority: i64,
    pub nice: i32,
    pub processor: i32, // 最後に実行された CPU 番号
}

/// シグナル一覧: (signal番号, 直接入力キー, 名前表示, 説明)
pub const SIGNAL_ITEMS: &[(i32, char, &str, &str)] = &[
    (1,  'h', "SIGHUP  ( 1)", "reload / restart"),
    (2,  'i', "SIGINT  ( 2)", "interrupt (Ctrl+C)"),
    (9,  'k', "SIGKILL ( 9)", "force kill"),
    (15, 't', "SIGTERM (15)", "terminate"),
    (18, 'c', "SIGCONT (18)", "continue"),
    (20, 's', "SIGSTOP (20)", "stop"),
];

// ── FD 一覧 ────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FdType {
    Stdin,
    Stdout,
    Stderr,
    File,
    Socket,
    Pipe,
    Anon,
    Other,
}

impl FdType {
    pub fn tag(&self) -> &'static str {
        match self {
            FdType::Stdin  => "stdin ",
            FdType::Stdout => "stdout",
            FdType::Stderr => "stderr",
            FdType::File   => "file  ",
            FdType::Socket => "socket",
            FdType::Pipe   => "pipe  ",
            FdType::Anon   => "anon  ",
            FdType::Other  => "other ",
        }
    }
}

#[derive(Clone, Debug)]
pub struct FdEntry {
    pub fd: u32,
    pub fd_type: FdType,
    pub target: String,
    pub proto: String,        // "TCP" / "TCP6" / "UDP" / "UDP6" / "UNIX" or ""
    pub local_addr: String,   // "127.0.0.1:80" or ""
    pub remote_addr: String,  // "10.0.0.1:443" or ""
    pub sock_state: String,   // "ESTABLISHED" / "LISTEN" / ... or ""
}

pub fn get_fd_list(pid: u32) -> Result<Vec<FdEntry>, String> {
    let fd_dir = format!("/proc/{}/fd", pid);
    let dir = std::fs::read_dir(&fd_dir).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            format!("Permission denied: cannot read /proc/{}/fd (try running as root)", pid)
        } else {
            format!("Cannot read /proc/{}/fd: {}", pid, e)
        }
    })?;
    let sock_map = build_socket_map(pid);
    let mut entries = Vec::new();
    for entry in dir.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let fd: u32 = match name.parse() {
            Ok(v) => v,
            Err(_) => continue,
        };
        let target = std::fs::read_link(entry.path())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "?".to_string());
        let fd_type = classify_fd(fd, &target);
        let (proto, local_addr, remote_addr, sock_state) =
            if fd_type == FdType::Socket {
                // "socket:[12345]" → extract inode number
                let inode = target
                    .trim_start_matches("socket:[")
                    .trim_end_matches(']')
                    .parse::<u64>()
                    .unwrap_or(0);
                if let Some(r) = sock_map.get(&inode) {
                    (r.proto.to_string(), r.local.clone(), r.remote.clone(), r.state.clone())
                } else {
                    (String::new(), String::new(), String::new(), String::new())
                }
            } else {
                (String::new(), String::new(), String::new(), String::new())
            };
        entries.push(FdEntry { fd, fd_type, target, proto, local_addr, remote_addr, sock_state });
    }
    entries.sort_by_key(|e| e.fd);
    Ok(entries)
}

struct SocketRow {
    proto: &'static str,
    local: String,
    remote: String,
    state: String,
}

fn build_socket_map(pid: u32) -> std::collections::HashMap<u64, SocketRow> {
    let mut map = std::collections::HashMap::new();
    // Try /proc/{pid}/net/ first (correct network namespace), fall back to /proc/net/
    let net_prefix = if std::path::Path::new(&format!("/proc/{}/net", pid)).exists() {
        format!("/proc/{}/net", pid)
    } else {
        "/proc/net".to_string()
    };
    for (file, proto, is_v6) in &[
        ("tcp",  "TCP",  false),
        ("tcp6", "TCP6", true),
        ("udp",  "UDP",  false),
        ("udp6", "UDP6", true),
    ] {
        let path = format!("{}/{}", net_prefix, file);
        if let Ok(content) = std::fs::read_to_string(&path) {
            for line in content.lines().skip(1) {
                if let Some(row) = parse_net_tcp_line(line, proto, *is_v6) {
                    map.insert(row.0, row.1);
                }
            }
        }
    }
    let unix_path = format!("{}/unix", net_prefix);
    if let Ok(content) = std::fs::read_to_string(&unix_path) {
        for line in content.lines().skip(1) {
            if let Some(row) = parse_net_unix_line(line) {
                map.insert(row.0, row.1);
            }
        }
    }
    map
}

fn parse_net_tcp_line(line: &str, proto: &'static str, is_v6: bool) -> Option<(u64, SocketRow)> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    // fields: sl local_addr rem_addr state tx:rx tr:when retrnsmt uid timeout inode
    if fields.len() < 10 { return None; }
    let local = fields[1];
    let remote = fields[2];
    let state_hex = fields[3];
    let inode: u64 = fields[9].parse().ok()?;

    let (local_ip, local_port) = split_addr(local, is_v6)?;
    let (remote_ip, remote_port) = split_addr(remote, is_v6)?;
    let state = tcp_state_str(state_hex);

    let local_s = format!("{}:{}", local_ip, local_port);
    let remote_s = if remote_ip == "0.0.0.0" || remote_ip == "::" {
        String::new()
    } else {
        format!("{}:{}", remote_ip, remote_port)
    };

    Some((inode, SocketRow { proto, local: local_s, remote: remote_s, state: state.to_string() }))
}

fn split_addr(addr: &str, is_v6: bool) -> Option<(String, u16)> {
    let (ip_hex, port_hex) = addr.split_once(':')?;
    let port = u16::from_str_radix(port_hex, 16).ok()?;
    let ip = if is_v6 { decode_ipv6_hex(ip_hex) } else { decode_ipv4_hex(ip_hex) };
    Some((ip, port))
}

fn decode_ipv4_hex(hex: &str) -> String {
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    let b = v.to_le_bytes();
    format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3])
}

fn decode_ipv6_hex(hex: &str) -> String {
    if hex.len() < 32 { return "?".to_string(); }
    let mut bytes = [0u8; 16];
    for (i, chunk) in hex.as_bytes().chunks(8).take(4).enumerate() {
        if let Ok(s) = std::str::from_utf8(chunk) {
            if let Ok(v) = u32::from_str_radix(s, 16) {
                bytes[i*4..i*4+4].copy_from_slice(&v.to_le_bytes());
            }
        }
    }
    // Compress to standard IPv6 notation (simple, no :: compression)
    let groups: Vec<String> = bytes.chunks(2)
        .map(|b| format!("{:02x}{:02x}", b[0], b[1]))
        .collect();
    groups.join(":")
}

fn tcp_state_str(hex: &str) -> &'static str {
    match hex {
        "01" => "ESTABLISHED",
        "02" => "SYN_SENT",
        "03" => "SYN_RECV",
        "04" => "FIN_WAIT1",
        "05" => "FIN_WAIT2",
        "06" => "TIME_WAIT",
        "07" => "CLOSE",
        "08" => "CLOSE_WAIT",
        "09" => "LAST_ACK",
        "0A" => "LISTEN",
        "0B" => "CLOSING",
        _    => "?",
    }
}

fn parse_net_unix_line(line: &str) -> Option<(u64, SocketRow)> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    // fields: Num RefCount Protocol Flags Type St Inode [Path]
    if fields.len() < 7 { return None; }
    let inode: u64 = fields[6].parse().ok()?;
    let path = if fields.len() > 7 { fields[7].to_string() } else { String::new() };
    Some((inode, SocketRow { proto: "UNIX", local: path, remote: String::new(), state: String::new() }))
}

pub fn get_thread_list(pid: u32) -> Result<Vec<ThreadEntry>, String> {
    let task_dir = format!("/proc/{}/task", pid);
    let dir = std::fs::read_dir(&task_dir)
        .map_err(|e| format!("Cannot read /proc/{}/task: {}", pid, e))?;
    let mut entries = Vec::new();
    for entry in dir.flatten() {
        let tid: u32 = match entry.file_name().to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => continue,
        };
        // Read thread name from status
        let name = std::fs::read_to_string(format!("{}/{}/status", task_dir, tid))
            .ok()
            .and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("Name:"))
                    .and_then(|l| l.split_whitespace().nth(1).map(|s| s.to_string()))
            })
            .unwrap_or_else(|| format!("{}", tid));
        // Read state and cpu_ticks from stat (reuse parse_stat_line)
        let stat_str = std::fs::read_to_string(
            format!("{}/{}/stat", task_dir, tid)
        ).unwrap_or_default();
        let sf = parse_stat_line(&stat_str);
        entries.push(ThreadEntry {
            tid,
            name,
            state: sf.state,
            cpu_ticks: sf.utime + sf.stime,
            priority: sf.priority,
            nice: sf.nice,
            processor: sf.processor,
        });
    }
    entries.sort_by_key(|e| e.tid);
    Ok(entries)
}

fn classify_fd(fd: u32, target: &str) -> FdType {
    if target.starts_with("socket:") {
        FdType::Socket
    } else if target.starts_with("pipe:") {
        FdType::Pipe
    } else if target.starts_with("anon_inode:") {
        FdType::Anon
    } else if target.starts_with('/') {
        match fd {
            0 => FdType::Stdin,
            1 => FdType::Stdout,
            2 => FdType::Stderr,
            _ => FdType::File,
        }
    } else {
        FdType::Other
    }
}

// ── Process list ───────────────────────────────────────────────────────

/// クロックティック数/秒（_SC_CLK_TCK）。取得失敗時は 100
pub fn clk_tck() -> f64 {
    let v = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
    if v <= 0.0 { 100.0 } else { v }
}

/// 累積CPU時間を top -H 風に整形: 1時間未満は m:ss.cc、以上は h:mm:ss
pub fn fmt_cpu_time(ticks: u64, tck: f64) -> String {
    let secs = ticks as f64 / tck;
    if secs < 3600.0 {
        let m = (secs / 60.0) as u64;
        format!("{}:{:05.2}", m, secs - m as f64 * 60.0)
    } else {
        let t = secs as u64;
        format!("{}:{:02}:{:02}", t / 3600, (t % 3600) / 60, t % 60)
    }
}

pub fn get_proc_list() -> Vec<ProcEntry> {
    let mem_total_kb = read_mem_total_kb();
    let clk_tck = clk_tck();
    let uptime: f64 = std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse().ok()))
        .unwrap_or(1.0);

    let dir = match std::fs::read_dir("/proc") {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };

    let mut entries = Vec::new();

    for entry in dir.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let pid: u32 = match name.parse() {
            Ok(v) => v,
            Err(_) => continue,
        };

        let stat_str = match std::fs::read_to_string(format!("/proc/{}/stat", pid)) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let sf = parse_stat_line(&stat_str);

        let (uid, vsz_kb, rss_kb) = read_proc_status_fields(pid);
        let user = uid_to_username(uid);

        let total_ticks = (sf.utime + sf.stime) as f64;
        let elapsed = (uptime - sf.starttime as f64 / clk_tck).max(1.0);
        let cpu = (total_ticks / clk_tck / elapsed * 100.0) as f32;

        let mem = if mem_total_kb > 0 {
            (rss_kb as f64 / mem_total_kb as f64 * 100.0) as f32
        } else {
            0.0
        };

        let stat = build_stat_string(&sf, pid);
        entries.push(ProcEntry { pid, ppid: sf.ppid, user, cpu, mem, vsz: vsz_kb, rss: rss_kb, stat, command: sf.comm });
    }

    entries
}

struct ParsedStat {
    comm: String,
    state: char,
    ppid: u32,
    pgrp: i32,
    session: i32,
    tpgid: i32,
    utime: u64,
    stime: u64,
    priority: i64,
    nice: i32,
    num_threads: u32,
    starttime: u64,
    processor: i32,
}

fn parse_stat_line(s: &str) -> ParsedStat {
    let comm_start = s.find('(').unwrap_or(0);
    let comm_end = s.rfind(')').unwrap_or(0);
    let comm = if comm_end > comm_start {
        s[comm_start + 1..comm_end].to_string()
    } else {
        String::new()
    };
    let after = if comm_end + 1 < s.len() { &s[comm_end + 1..] } else { "" };
    let f: Vec<&str> = after.split_whitespace().collect();
    // after ')': state(0) ppid(1) pgrp(2) session(3) tty_nr(4) tpgid(5) flags(6)
    //            ... utime(11) stime(12) ... priority(15) nice(16) num_threads(17)
    //            ... starttime(19) ... processor(36)
    ParsedStat {
        comm,
        state:       f.first().and_then(|s| s.chars().next()).unwrap_or('?'),
        ppid:        f.get(1).and_then(|s| s.parse().ok()).unwrap_or(0),
        pgrp:        f.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
        session:     f.get(3).and_then(|s| s.parse().ok()).unwrap_or(0),
        tpgid:       f.get(5).and_then(|s| s.parse().ok()).unwrap_or(-1),
        utime:       f.get(11).and_then(|s| s.parse().ok()).unwrap_or(0),
        stime:       f.get(12).and_then(|s| s.parse().ok()).unwrap_or(0),
        priority:    f.get(15).and_then(|s| s.parse().ok()).unwrap_or(0),
        nice:        f.get(16).and_then(|s| s.parse().ok()).unwrap_or(0),
        num_threads: f.get(17).and_then(|s| s.parse().ok()).unwrap_or(1),
        starttime:   f.get(19).and_then(|s| s.parse().ok()).unwrap_or(0),
        processor:   f.get(36).and_then(|s| s.parse().ok()).unwrap_or(0),
    }
}

fn build_stat_string(sf: &ParsedStat, pid: u32) -> String {
    let mut s = String::new();
    s.push(sf.state);
    if sf.nice < 0 { s.push('<'); }
    if sf.nice > 0 { s.push('N'); }
    if pid as i32 == sf.session { s.push('s'); }
    if sf.num_threads > 1 { s.push('l'); }
    if sf.tpgid >= 0 && sf.pgrp == sf.tpgid { s.push('+'); }
    s
}

fn read_proc_status_fields(pid: u32) -> (u32, u64, u64) {
    let s = match std::fs::read_to_string(format!("/proc/{}/status", pid)) {
        Ok(s) => s,
        Err(_) => return (0, 0, 0),
    };
    let mut uid: u32 = 0;
    let mut vsz: u64 = 0;
    let mut rss: u64 = 0;
    for line in s.lines() {
        if line.starts_with("Uid:") {
            uid = line.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
        } else if line.starts_with("VmSize:") {
            vsz = line.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
        } else if line.starts_with("VmRSS:") {
            rss = line.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
        }
    }
    (uid, vsz, rss)
}

fn uid_to_username(uid: u32) -> String {
    if let Ok(s) = std::fs::read_to_string("/etc/passwd") {
        for line in s.lines() {
            let mut parts = line.splitn(4, ':');
            let name = parts.next().unwrap_or("");
            let _ = parts.next();
            if parts.next().and_then(|v| v.parse::<u32>().ok()) == Some(uid) {
                return name.to_string();
            }
        }
    }
    uid.to_string()
}

fn read_mem_total_kb() -> u64 {
    if let Ok(s) = std::fs::read_to_string("/proc/meminfo") {
        for line in s.lines() {
            if line.starts_with("MemTotal:") {
                return line.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
        }
    }
    0
}

pub fn sort_proc_entries(entries: &mut Vec<ProcEntry>, mode: ProcSortMode, asc: bool) {
    match mode {
        ProcSortMode::Cpu => {
            entries.sort_by(|a, b| {
                a.cpu.partial_cmp(&b.cpu).unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        ProcSortMode::Mem => {
            entries.sort_by(|a, b| {
                a.mem.partial_cmp(&b.mem).unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        ProcSortMode::Pid => {
            entries.sort_by_key(|e| e.pid);
        }
        ProcSortMode::User => {
            entries.sort_by(|a, b| a.user.cmp(&b.user));
        }
        ProcSortMode::Command => {
            entries.sort_by(|a, b| a.command.cmp(&b.command));
        }
    }
    if !asc {
        entries.reverse();
    }
}

// ── プロセス詳細 ────────────────────────────────────────────────────────

pub fn get_proc_detail(pid: u32, entries: &[ProcEntry]) -> ProcDetail {
    let entry = entries.iter().find(|e| e.pid == pid);

    let cmdline = read_proc_cmdline(pid);
    let cwd = read_proc_cwd(pid);
    let (started_str, elapsed_str) = read_proc_times(pid);
    let fd_count = count_proc_fds(pid);
    let threads = read_proc_threads(pid);
    let (ppid, tty) = read_proc_ppid_tty(pid);

    if let Some(e) = entry {
        ProcDetail {
            pid,
            ppid,
            tty,
            user: e.user.clone(),
            stat: e.stat.clone(),
            command: e.command.clone(),
            cpu: e.cpu,
            mem: e.mem,
            vsz: e.vsz,
            rss: e.rss,
            cmdline,
            cwd,
            started_str,
            elapsed_str,
            fd_count,
            threads,
        }
    } else {
        ProcDetail {
            pid,
            ppid,
            tty,
            cmdline,
            cwd,
            started_str,
            elapsed_str,
            fd_count,
            threads,
            ..Default::default()
        }
    }
}

fn read_proc_ppid_tty(pid: u32) -> (u32, String) {
    let stat = match std::fs::read_to_string(format!("/proc/{}/stat", pid)) {
        Ok(s) => s,
        Err(_) => return (0, "?".to_string()),
    };
    let after_comm = match stat.rfind(')') {
        Some(i) => &stat[i + 1..],
        None => return (0, "?".to_string()),
    };
    let fields: Vec<&str> = after_comm.split_whitespace().collect();
    // after ')': state(0) ppid(1) pgrp(2) session(3) tty_nr(4) ...
    let ppid: u32 = fields.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let tty_nr: i32 = fields.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
    (ppid, decode_tty(tty_nr))
}

fn decode_tty(tty_nr: i32) -> String {
    if tty_nr == 0 {
        return "?".to_string();
    }
    let tty_nr = tty_nr as u32;
    let minor = (tty_nr & 0xff) | ((tty_nr >> 20) << 8);
    let major = (tty_nr >> 8) & 0xfff;
    match major {
        136 => format!("pts/{}", minor),
        4 if minor < 64 => format!("tty{}", minor),
        4 => format!("ttyS{}", minor - 64),
        _ => format!("{}:{}", major, minor),
    }
}

fn read_proc_cmdline(pid: u32) -> String {
    match std::fs::read(format!("/proc/{}/cmdline", pid)) {
        Ok(bytes) => {
            bytes
                .split(|&b| b == 0)
                .filter(|s| !s.is_empty())
                .map(|s| String::from_utf8_lossy(s).to_string())
                .collect::<Vec<_>>()
                .join(" ")
        }
        Err(_) => String::new(),
    }
}

fn read_proc_cwd(pid: u32) -> String {
    std::fs::read_link(format!("/proc/{}/cwd", pid))
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "?".to_string())
}

fn count_proc_fds(pid: u32) -> usize {
    std::fs::read_dir(format!("/proc/{}/fd", pid))
        .map(|d| d.count())
        .unwrap_or(0)
}

fn read_proc_threads(pid: u32) -> u32 {
    if let Ok(s) = std::fs::read_to_string(format!("/proc/{}/status", pid)) {
        for line in s.lines() {
            if line.starts_with("Threads:") {
                return line
                    .split_whitespace()
                    .nth(1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1);
            }
        }
    }
    1
}

/// /proc/{pid}/stat からプロセス開始時刻・経過時間を計算する
fn read_proc_times(pid: u32) -> (String, String) {
    let stat = match std::fs::read_to_string(format!("/proc/{}/stat", pid)) {
        Ok(s) => s,
        Err(_) => return ("?".to_string(), "?".to_string()),
    };
    // comm は括弧で囲まれている。最後の ')' 以降がフィールド列
    let after_comm = match stat.rfind(')') {
        Some(i) => &stat[i + 1..],
        None => return ("?".to_string(), "?".to_string()),
    };
    let fields: Vec<&str> = after_comm.split_whitespace().collect();
    // ')' の後: state(0) ppid(1) ... starttime(19)
    let starttime_ticks: u64 = fields
        .get(19)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let uptime_secs: f64 = std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|s| s.parse().ok()))
        .unwrap_or(0.0);

    let clk_tck = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
    if clk_tck <= 0.0 {
        return ("?".to_string(), "?".to_string());
    }

    let start_secs_since_boot = starttime_ticks as f64 / clk_tck;
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let boot_time = now_secs - uptime_secs;
    let start_unix = boot_time + start_secs_since_boot;
    let elapsed = (now_secs - start_unix).max(0.0) as u64;

    let started_str = format_unix_timestamp(start_unix as i64);
    let elapsed_str = format_elapsed(elapsed);
    (started_str, elapsed_str)
}

pub fn format_elapsed(secs: u64) -> String {
    let d = secs / 86400;
    let h = (secs % 86400) / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if d > 0 {
        format!("{}d {:02}:{:02}:{:02}", d, h, m, s)
    } else {
        format!("{:02}:{:02}:{:02}", h, m, s)
    }
}

fn format_unix_timestamp(unix_secs: i64) -> String {
    use chrono::{Local, TimeZone};
    match Local.timestamp_opt(unix_secs, 0).single() {
        Some(dt) => dt.format("%Y-%m-%d %H:%M:%S").to_string(),
        None => "?".to_string(),
    }
}

// ── System info ────────────────────────────────────────────────────────

pub fn get_sys_info() -> SysInfo {
    let (load_1, load_5, load_15) = read_loadavg();
    let (mem_used, mem_total, swap_used, swap_total) = read_meminfo();
    let cpu_online = read_cpu_count();
    let uptime_secs = read_uptime();
    SysInfo { load_1, load_5, load_15, mem_used, mem_total, swap_used, swap_total, cpu_online, uptime_secs }
}

fn read_loadavg() -> (f32, f32, f32) {
    #[cfg(target_os = "linux")]
    if let Ok(s) = std::fs::read_to_string("/proc/loadavg") {
        let mut p = s.split_whitespace();
        let l1 = p.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        let l5 = p.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        let l15 = p.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        return (l1, l5, l15);
    }
    (0.0, 0.0, 0.0)
}

fn read_meminfo() -> (u64, u64, u64, u64) {
    #[cfg(target_os = "linux")]
    if let Ok(s) = std::fs::read_to_string("/proc/meminfo") {
        let mut total: u64 = 0;
        let mut available: u64 = 0;
        let mut swap_total: u64 = 0;
        let mut swap_free: u64 = 0;
        for line in s.lines() {
            let kib: u64 = line
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0)
                * 1024;
            if line.starts_with("MemTotal:") {
                total = kib;
            } else if line.starts_with("MemAvailable:") {
                available = kib;
            } else if line.starts_with("SwapTotal:") {
                swap_total = kib;
            } else if line.starts_with("SwapFree:") {
                swap_free = kib;
            }
        }
        if total > 0 {
            return (
                total.saturating_sub(available),
                total,
                swap_total.saturating_sub(swap_free),
                swap_total,
            );
        }
    }
    (0, 0, 0, 0)
}

fn read_cpu_count() -> u32 {
    #[cfg(target_os = "linux")]
    if let Ok(s) = std::fs::read_to_string("/proc/cpuinfo") {
        let count = s.lines().filter(|l| l.starts_with("processor")).count() as u32;
        if count > 0 {
            return count;
        }
    }
    1
}

fn read_uptime() -> u64 {
    #[cfg(target_os = "linux")]
    if let Ok(s) = std::fs::read_to_string("/proc/uptime") {
        return s
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<f64>().ok())
            .map(|f| f as u64)
            .unwrap_or(0);
    }
    0
}

// ── Kill ───────────────────────────────────────────────────────────────

pub fn kill_pid(pid: u32, signal: i32) -> Result<()> {
    let ret = unsafe { libc::kill(pid as libc::pid_t, signal) };
    if ret == 0 {
        Ok(())
    } else {
        Err(anyhow::anyhow!(
            "kill({}, {}) failed: {}",
            pid,
            signal,
            std::io::Error::last_os_error()
        ))
    }
}

// ── Tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_entries(data: &[(u32, &str, f32, f32)]) -> Vec<ProcEntry> {
        data.iter()
            .map(|&(pid, user, cpu, mem)| ProcEntry {
                pid,
                ppid: 0,
                user: user.to_string(),
                cpu,
                mem,
                vsz: 0,
                rss: 0,
                stat: "S".to_string(),
                command: user.to_string(),
            })
            .collect()
    }

    #[test]
    fn test_sort_by_cpu_descending() {
        let mut entries = make_entries(&[(1, "a", 1.0, 0.0), (2, "b", 5.0, 0.0), (3, "c", 3.0, 0.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::Cpu, false);
        assert_eq!(entries[0].pid, 2); // highest cpu first
        assert_eq!(entries[1].pid, 3);
        assert_eq!(entries[2].pid, 1);
    }

    #[test]
    fn test_sort_by_cpu_ascending() {
        let mut entries = make_entries(&[(1, "a", 1.0, 0.0), (2, "b", 5.0, 0.0), (3, "c", 3.0, 0.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::Cpu, true);
        assert_eq!(entries[0].pid, 1); // lowest cpu first
        assert_eq!(entries[1].pid, 3);
        assert_eq!(entries[2].pid, 2);
    }

    #[test]
    fn test_sort_by_pid_ascending() {
        let mut entries = make_entries(&[(30, "a", 0.0, 0.0), (10, "b", 0.0, 0.0), (20, "c", 0.0, 0.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::Pid, true);
        assert_eq!(entries[0].pid, 10);
        assert_eq!(entries[1].pid, 20);
        assert_eq!(entries[2].pid, 30);
    }

    #[test]
    fn test_sort_by_pid_descending() {
        let mut entries = make_entries(&[(30, "a", 0.0, 0.0), (10, "b", 0.0, 0.0), (20, "c", 0.0, 0.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::Pid, false);
        assert_eq!(entries[0].pid, 30);
    }

    #[test]
    fn test_sort_by_mem_descending() {
        let mut entries = make_entries(&[(1, "a", 0.0, 2.0), (2, "b", 0.0, 8.0), (3, "c", 0.0, 5.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::Mem, false);
        assert_eq!(entries[0].pid, 2);
    }

    #[test]
    fn test_sort_by_user_ascending() {
        let mut entries = make_entries(&[(1, "zara", 0.0, 0.0), (2, "alice", 0.0, 0.0), (3, "bob", 0.0, 0.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::User, true);
        assert_eq!(entries[0].user, "alice");
        assert_eq!(entries[1].user, "bob");
        assert_eq!(entries[2].user, "zara");
    }

    #[test]
    fn test_sort_by_command_ascending() {
        let mut entries = make_entries(&[(1, "zsh", 0.0, 0.0), (2, "bash", 0.0, 0.0), (3, "cargo", 0.0, 0.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::Command, true);
        assert_eq!(entries[0].command, "bash");
        assert_eq!(entries[1].command, "cargo");
        assert_eq!(entries[2].command, "zsh");
    }

    #[test]
    fn test_format_elapsed_seconds() {
        assert_eq!(format_elapsed(45), "00:00:45");
    }

    #[test]
    fn test_format_elapsed_minutes() {
        assert_eq!(format_elapsed(90), "00:01:30");
    }

    #[test]
    fn test_format_elapsed_hours() {
        assert_eq!(format_elapsed(3661), "01:01:01");
    }

    #[test]
    fn test_format_elapsed_days() {
        assert_eq!(format_elapsed(86400 + 3600 + 60 + 1), "1d 01:01:01");
    }

    #[test]
    fn test_fmt_cpu_time_under_hour() {
        assert_eq!(fmt_cpu_time(0, 100.0), "0:00.00");
        assert_eq!(fmt_cpu_time(123, 100.0), "0:01.23");
        assert_eq!(fmt_cpu_time(60 * 100, 100.0), "1:00.00");
        assert_eq!(fmt_cpu_time(359_999, 100.0), "59:59.99");
    }

    #[test]
    fn test_fmt_cpu_time_over_hour() {
        assert_eq!(fmt_cpu_time(3600 * 100, 100.0), "1:00:00");
        assert_eq!(fmt_cpu_time((3600 + 62) * 100, 100.0), "1:01:02");
        assert_eq!(fmt_cpu_time(100_000 * 100, 100.0), "27:46:40");
    }

    #[test]
    fn test_proc_sort_mode_label() {
        assert_eq!(ProcSortMode::Cpu.label(), "CPU");
        assert_eq!(ProcSortMode::Mem.label(), "MEM");
        assert_eq!(ProcSortMode::Pid.label(), "PID");
        assert_eq!(ProcSortMode::User.label(), "USER");
        assert_eq!(ProcSortMode::Command.label(), "CMD");
    }

    #[test]
    fn test_proc_sort_mode_default_asc() {
        assert!(!ProcSortMode::Cpu.default_asc());
        assert!(!ProcSortMode::Mem.default_asc());
        assert!(ProcSortMode::Pid.default_asc());
        assert!(ProcSortMode::User.default_asc());
        assert!(ProcSortMode::Command.default_asc());
    }

    #[test]
    fn test_classify_fd_socket() {
        assert_eq!(classify_fd(5, "socket:[12345]"), FdType::Socket);
    }

    #[test]
    fn test_classify_fd_pipe() {
        assert_eq!(classify_fd(5, "pipe:[67890]"), FdType::Pipe);
    }

    #[test]
    fn test_classify_fd_anon() {
        assert_eq!(classify_fd(5, "anon_inode:[eventfd]"), FdType::Anon);
    }

    #[test]
    fn test_classify_fd_stdin() {
        assert_eq!(classify_fd(0, "/dev/pts/0"), FdType::Stdin);
    }

    #[test]
    fn test_classify_fd_stdout() {
        assert_eq!(classify_fd(1, "/dev/pts/0"), FdType::Stdout);
    }

    #[test]
    fn test_classify_fd_stderr() {
        assert_eq!(classify_fd(2, "/dev/pts/0"), FdType::Stderr);
    }

    #[test]
    fn test_classify_fd_file() {
        assert_eq!(classify_fd(5, "/home/user/file.txt"), FdType::File);
    }

    #[test]
    fn test_classify_fd_other() {
        assert_eq!(classify_fd(5, "?"), FdType::Other);
    }

    #[test]
    fn test_fd_type_tag() {
        assert_eq!(FdType::Socket.tag(), "socket");
        assert_eq!(FdType::Pipe.tag(), "pipe  ");
        assert_eq!(FdType::File.tag(), "file  ");
        assert_eq!(FdType::Stdin.tag(), "stdin ");
        assert_eq!(FdType::Stdout.tag(), "stdout");
        assert_eq!(FdType::Stderr.tag(), "stderr");
        assert_eq!(FdType::Anon.tag(), "anon  ");
        assert_eq!(FdType::Other.tag(), "other ");
    }

    #[test]
    fn test_sort_by_mem_ascending() {
        let mut entries = make_entries(&[(1, "a", 0.0, 2.0), (2, "b", 0.0, 8.0), (3, "c", 0.0, 5.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::Mem, true);
        assert_eq!(entries[0].pid, 1);
        assert_eq!(entries[1].pid, 3);
        assert_eq!(entries[2].pid, 2);
    }

    #[test]
    fn test_sort_by_user_descending() {
        let mut entries = make_entries(&[(1, "zara", 0.0, 0.0), (2, "alice", 0.0, 0.0), (3, "bob", 0.0, 0.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::User, false);
        assert_eq!(entries[0].user, "zara");
        assert_eq!(entries[2].user, "alice");
    }

    #[test]
    fn test_sort_by_command_descending() {
        let mut entries = make_entries(&[(1, "zsh", 0.0, 0.0), (2, "bash", 0.0, 0.0), (3, "cargo", 0.0, 0.0)]);
        sort_proc_entries(&mut entries, ProcSortMode::Command, false);
        assert_eq!(entries[0].command, "zsh");
        assert_eq!(entries[2].command, "bash");
    }

    // ── stat_to_ja / stat_to_en ───────────────────────────────────────────

    #[test]
    fn test_stat_to_ja_base_states() {
        assert_eq!(stat_to_ja("R"), "実行中");
        assert_eq!(stat_to_ja("S"), "スリープ");
        assert_eq!(stat_to_ja("D"), "I/O待ち");
        assert_eq!(stat_to_ja("Z"), "ゾンビ");
        assert_eq!(stat_to_ja("T"), "停止");
        assert_eq!(stat_to_ja("t"), "トレース");
        assert_eq!(stat_to_ja("I"), "アイドル");
        assert_eq!(stat_to_ja("X"), "?");
        assert_eq!(stat_to_ja(""), "?");
    }

    #[test]
    fn test_stat_to_ja_modifier_flags() {
        assert_eq!(stat_to_ja("S<sl+"), "スリープ 高優先 セッションL マルチスレッド フォアグラウンド");
        assert_eq!(stat_to_ja("RN"), "実行中 低優先");
        assert_eq!(stat_to_ja("SL"), "スリープ ページLock");
    }

    #[test]
    fn test_stat_to_en_base_states() {
        assert_eq!(stat_to_en("R"), "Running");
        assert_eq!(stat_to_en("S"), "Sleeping");
        assert_eq!(stat_to_en("D"), "I/O wait");
        assert_eq!(stat_to_en("Z"), "Zombie");
        assert_eq!(stat_to_en("T"), "Stopped");
        assert_eq!(stat_to_en("t"), "Traced");
        assert_eq!(stat_to_en("I"), "Idle");
        assert_eq!(stat_to_en("X"), "?");
    }

    #[test]
    fn test_stat_to_en_modifier_flags() {
        assert_eq!(stat_to_en("S<s"), "Sleeping High-prio Session-leader");
        assert_eq!(stat_to_en("Rl+"), "Running Multi-threaded Foreground");
    }

    // ── parse_stat_line / build_stat_string ───────────────────────────────

    #[test]
    fn test_parse_stat_line_fields() {
        let line = "1234 (my proc) S 1 100 100 0 100 0 0 0 0 0 50 30 0 0 20 0 3 0 999";
        let sf = parse_stat_line(line);
        assert_eq!(sf.comm, "my proc");
        assert_eq!(sf.state, 'S');
        assert_eq!(sf.ppid, 1);
        assert_eq!(sf.pgrp, 100);
        assert_eq!(sf.session, 100);
        assert_eq!(sf.tpgid, 100);
        assert_eq!(sf.utime, 50);
        assert_eq!(sf.stime, 30);
        assert_eq!(sf.priority, 20);
        assert_eq!(sf.nice, 0);
        assert_eq!(sf.num_threads, 3);
        assert_eq!(sf.starttime, 999);
        assert_eq!(sf.processor, 0); // フィールド不足時はデフォルト 0
    }

    #[test]
    fn test_parse_stat_line_processor_field() {
        // processor は ')' 以降の 37 番目（index 36）
        let mut fields = vec!["S"; 37];
        let nums: Vec<String> = (0..37).map(|i| format!("{}", i)).collect();
        for (i, f) in fields.iter_mut().enumerate().skip(1) {
            *f = &nums[i];
        }
        let line = format!("1 (x) {}", fields.join(" "));
        let sf = parse_stat_line(&line);
        assert_eq!(sf.processor, 36);
    }

    #[test]
    fn test_parse_stat_line_comm_with_parens() {
        // comm 自体に括弧が含まれる場合、最初の '(' と最後の ')' を使う
        let line = "5 (cat (1)) R 1 5 5 0 5 0 0 0 0 0 10 20 0 0 20 0 1 0 500";
        let sf = parse_stat_line(line);
        assert_eq!(sf.comm, "cat (1)");
        assert_eq!(sf.state, 'R');
    }

    #[test]
    fn test_build_stat_string_all_flags() {
        let sf = ParsedStat {
            comm: "x".to_string(), state: 'S', ppid: 0,
            pgrp: 100, session: 100, tpgid: 100,
            utime: 0, stime: 0, priority: 15, nice: -5, num_threads: 2,
            starttime: 0, processor: 0,
        };
        assert_eq!(build_stat_string(&sf, 100), "S<sl+");
    }

    #[test]
    fn test_build_stat_string_no_flags() {
        let sf = ParsedStat {
            comm: "x".to_string(), state: 'S', ppid: 0,
            pgrp: 100, session: 200, tpgid: -1,
            utime: 0, stime: 0, priority: 20, nice: 5, num_threads: 1,
            starttime: 0, processor: 0,
        };
        assert_eq!(build_stat_string(&sf, 999), "SN");
    }

    // ── decode_tty ─────────────────────────────────────────────────────────

    #[test]
    fn test_decode_tty_none() {
        assert_eq!(decode_tty(0), "?");
    }

    #[test]
    fn test_decode_tty_pts() {
        // major=136 (pts), minor=3
        assert_eq!(decode_tty((136 << 8) | 3), "pts/3");
    }

    #[test]
    fn test_decode_tty_console() {
        // major=4, minor=5 (< 64) → ttyN
        assert_eq!(decode_tty((4 << 8) | 5), "tty5");
    }

    #[test]
    fn test_decode_tty_serial() {
        // major=4, minor=64 (>= 64) → ttySN
        assert_eq!(decode_tty((4 << 8) | 64), "ttyS0");
    }

    #[test]
    fn test_decode_tty_unknown_major() {
        assert_eq!(decode_tty((7 << 8) | 1), "7:1");
    }

    // ── build_proc_tree ───────────────────────────────────────────────────

    fn make_tree_entries(data: &[(u32, u32)]) -> Vec<ProcEntry> {
        data.iter()
            .map(|&(pid, ppid)| ProcEntry {
                pid, ppid, user: "u".to_string(), cpu: 0.0, mem: 0.0,
                vsz: 0, rss: 0, stat: "S".to_string(), command: pid.to_string(),
            })
            .collect()
    }

    #[test]
    fn test_build_proc_tree_multi_level_and_orphan() {
        // 1 is root; 2,3 are children of 1; 4 is child of 2; 5 is an orphan
        // (ppid=999 not present) and becomes a second root.
        let entries = make_tree_entries(&[(1, 0), (2, 1), (3, 1), (4, 2), (5, 999)]);
        let rows = build_proc_tree(&entries);
        let pids: Vec<u32> = rows.iter().map(|r| entries[r.idx].pid).collect();
        assert_eq!(pids, vec![1, 2, 4, 3, 5]);
        assert_eq!(rows[0].prefix, "");
        assert_eq!(rows[1].prefix, "  ├─ ");
        assert_eq!(rows[2].prefix, "  │  └─ ");
        assert_eq!(rows[3].prefix, "  └─ ");
        assert_eq!(rows[4].prefix, "");
    }

    #[test]
    fn test_build_proc_tree_empty() {
        let entries: Vec<ProcEntry> = Vec::new();
        assert!(build_proc_tree(&entries).is_empty());
    }

    // ── ソケット情報のパース（/proc/net/tcp 等） ────────────────────────────

    #[test]
    fn test_decode_ipv4_hex_loopback() {
        assert_eq!(decode_ipv4_hex("0100007F"), "127.0.0.1");
    }

    #[test]
    fn test_decode_ipv4_hex_any() {
        assert_eq!(decode_ipv4_hex("00000000"), "0.0.0.0");
    }

    #[test]
    fn test_decode_ipv6_hex_loopback() {
        // ::1 は最後の 32bit ワードのみ 0x01000000 (LE)
        assert_eq!(
            decode_ipv6_hex("00000000000000000000000001000000"),
            "0000:0000:0000:0000:0000:0000:0000:0001"
        );
    }

    #[test]
    fn test_decode_ipv6_hex_too_short() {
        assert_eq!(decode_ipv6_hex("0011"), "?");
    }

    #[test]
    fn test_split_addr_v4() {
        let (ip, port) = split_addr("0100007F:1F90", false).unwrap();
        assert_eq!(ip, "127.0.0.1");
        assert_eq!(port, 8080);
    }

    #[test]
    fn test_split_addr_missing_colon_is_none() {
        assert!(split_addr("no-colon-here", false).is_none());
    }

    #[test]
    fn test_tcp_state_str_known_and_unknown() {
        assert_eq!(tcp_state_str("01"), "ESTABLISHED");
        assert_eq!(tcp_state_str("0A"), "LISTEN");
        assert_eq!(tcp_state_str("06"), "TIME_WAIT");
        assert_eq!(tcp_state_str("FF"), "?");
    }

    #[test]
    fn test_parse_net_tcp_line_listening_socket() {
        let line = "0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 12345 1 0000000000000000 100 0 0 10 0";
        let (inode, row) = parse_net_tcp_line(line, "TCP", false).unwrap();
        assert_eq!(inode, 12345);
        assert_eq!(row.proto, "TCP");
        assert_eq!(row.local, "127.0.0.1:8080");
        assert_eq!(row.remote, ""); // 0.0.0.0 は空欄扱い
        assert_eq!(row.state, "LISTEN");
    }

    #[test]
    fn test_parse_net_tcp_line_established_socket() {
        let line = "1: 0100007F:1F90 0200007F:01BB 01 00000000:00000000 00:00000000 00000000  1000        0 54321 1 0000000000000000 100 0 0 10 0";
        let (inode, row) = parse_net_tcp_line(line, "TCP", false).unwrap();
        assert_eq!(inode, 54321);
        assert_eq!(row.local, "127.0.0.1:8080");
        assert_eq!(row.remote, "127.0.0.2:443");
        assert_eq!(row.state, "ESTABLISHED");
    }

    #[test]
    fn test_parse_net_tcp_line_too_few_fields_is_none() {
        assert!(parse_net_tcp_line("0: 0100007F:1F90 0A", "TCP", false).is_none());
    }

    #[test]
    fn test_parse_net_unix_line_with_path() {
        let line = "0000000000000000: 00000002 00000000 00010000 0001 01 12345 /run/foo.sock";
        let (inode, row) = parse_net_unix_line(line).unwrap();
        assert_eq!(inode, 12345);
        assert_eq!(row.proto, "UNIX");
        assert_eq!(row.local, "/run/foo.sock");
    }

    #[test]
    fn test_parse_net_unix_line_abstract_socket_no_path() {
        // パスなし（abstract socket 等）: フィールドが7個のみ
        let line = "0000000000000000: 00000002 00000000 00010000 0001 01 67890";
        let (inode, row) = parse_net_unix_line(line).unwrap();
        assert_eq!(inode, 67890);
        assert_eq!(row.local, "");
    }

    #[test]
    fn test_parse_net_unix_line_too_few_fields_is_none() {
        assert!(parse_net_unix_line("0000000000000000: 00000002").is_none());
    }

    // ── get_thread_list / get_fd_list（実プロセスに対する統合テスト） ───────

    #[test]
    fn test_get_thread_list_current_process() {
        let pid = std::process::id();
        let threads = get_thread_list(pid).expect("should read own /proc/{pid}/task");
        assert!(!threads.is_empty());
        // メインスレッドの TID は PID と一致する
        assert!(threads.iter().any(|t| t.tid == pid));
    }

    #[test]
    fn test_get_fd_list_current_process() {
        let pid = std::process::id();
        let entries = get_fd_list(pid).expect("should read own /proc/{pid}/fd");
        assert!(!entries.is_empty());
        for w in entries.windows(2) {
            assert!(w[0].fd <= w[1].fd, "fd entries should be sorted ascending");
        }
    }
}
