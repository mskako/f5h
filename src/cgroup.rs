use std::fs;

const CGROUP_ROOT: &str = "/sys/fs/cgroup";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Limit {
    Max,
    Value(u64),
    #[default]
    Unknown,
}

#[derive(Clone, Debug, Default)]
pub struct CgroupNode {
    /// "/" or "/user.slice/user-1000.slice/session-1.scope"
    pub path: String,
    pub name: String,
    pub cpu_usage_usec: Option<u64>,
    pub mem_current: Option<u64>,
    pub mem_max: Limit,
    pub mem_high: Limit,
    pub pids_current: Option<u64>,
    pub pids_max: Limit,
    /// cpu.max の (quota, period)
    pub cpu_max: Option<(Limit, u64)>,
    /// cpu / memory / io の pressure "some avg10"
    pub psi: [Option<f32>; 3],
    pub controllers: String,
}

pub fn parse_limit(s: &str) -> Limit {
    let s = s.trim();
    if s == "max" {
        Limit::Max
    } else {
        s.parse().map(Limit::Value).unwrap_or(Limit::Unknown)
    }
}

pub fn parse_cpu_stat_usage(s: &str) -> Option<u64> {
    s.lines()
        .find_map(|l| l.strip_prefix("usage_usec "))
        .and_then(|v| v.trim().parse().ok())
}

pub fn parse_psi_some_avg10(s: &str) -> Option<f32> {
    s.lines()
        .find_map(|l| l.strip_prefix("some "))
        .and_then(|rest| rest.split_whitespace().find_map(|kv| kv.strip_prefix("avg10=")))
        .and_then(|v| v.parse().ok())
}

pub fn parse_cpu_max(s: &str) -> Option<(Limit, u64)> {
    let mut it = s.split_whitespace();
    let quota = parse_limit(it.next()?);
    let period = it.next()?.parse().ok()?;
    Some((quota, period))
}

/// /proc/{pid}/cgroup の内容から cgroup v2 のパス ("0::<path>") を取り出す
pub fn parse_proc_cgroup(s: &str) -> Option<String> {
    s.lines()
        .find_map(|l| l.strip_prefix("0::"))
        .map(|p| if p.is_empty() { "/".to_string() } else { p.to_string() })
}

pub fn proc_cgroup_path(pid: u32) -> Result<String, String> {
    let s = fs::read_to_string(format!("/proc/{pid}/cgroup")).map_err(|e| e.to_string())?;
    parse_proc_cgroup(&s).ok_or_else(|| "cgroup v2 not found".to_string())
}

/// "/a/b/c" → ["/", "/a", "/a/b", "/a/b/c"]
pub fn ancestor_paths(path: &str) -> Vec<String> {
    let mut out = vec!["/".to_string()];
    let mut cur = String::new();
    for seg in path.split('/').filter(|s| !s.is_empty()) {
        cur.push('/');
        cur.push_str(seg);
        out.push(cur.clone());
    }
    out
}

fn read_node(path: &str) -> CgroupNode {
    let dir = if path == "/" {
        CGROUP_ROOT.to_string()
    } else {
        format!("{CGROUP_ROOT}{path}")
    };
    let rd = |f: &str| fs::read_to_string(format!("{dir}/{f}")).ok();
    let num = |f: &str| rd(f).and_then(|s| s.trim().parse::<u64>().ok());
    let lim = |f: &str| rd(f).map(|s| parse_limit(&s)).unwrap_or_default();
    let psi = |f: &str| rd(f).and_then(|s| parse_psi_some_avg10(&s));
    CgroupNode {
        path: path.to_string(),
        name: path.rsplit('/').find(|s| !s.is_empty()).unwrap_or("/").to_string(),
        cpu_usage_usec: rd("cpu.stat").and_then(|s| parse_cpu_stat_usage(&s)),
        mem_current: num("memory.current"),
        mem_max: lim("memory.max"),
        mem_high: lim("memory.high"),
        pids_current: num("pids.current"),
        pids_max: lim("pids.max"),
        cpu_max: rd("cpu.max").and_then(|s| parse_cpu_max(&s)),
        psi: [psi("cpu.pressure"), psi("memory.pressure"), psi("io.pressure")],
        controllers: rd("cgroup.controllers").map(|s| s.trim().to_string()).unwrap_or_default(),
    }
}

/// root → 各祖先 → leaf の順に cgroup を読む
pub fn read_cgroup_chain(path: &str) -> Vec<CgroupNode> {
    ancestor_paths(path).iter().map(|p| read_node(p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_limit() {
        assert_eq!(parse_limit("max\n"), Limit::Max);
        assert_eq!(parse_limit("1048576\n"), Limit::Value(1048576));
        assert_eq!(parse_limit("garbage"), Limit::Unknown);
    }

    #[test]
    fn test_parse_cpu_stat_usage() {
        let s = "usage_usec 16698803\nuser_usec 12934117\nsystem_usec 3764685\n";
        assert_eq!(parse_cpu_stat_usage(s), Some(16698803));
        assert_eq!(parse_cpu_stat_usage("user_usec 1\n"), None);
    }

    #[test]
    fn test_parse_psi_some_avg10() {
        let s = "some avg10=1.25 avg60=0.00 avg300=0.00 total=3500\nfull avg10=9.00 avg60=0.00 avg300=0.00 total=3499\n";
        assert_eq!(parse_psi_some_avg10(s), Some(1.25));
        assert_eq!(parse_psi_some_avg10(""), None);
    }

    #[test]
    fn test_parse_cpu_max() {
        assert_eq!(parse_cpu_max("max 100000\n"), Some((Limit::Max, 100000)));
        assert_eq!(parse_cpu_max("50000 100000"), Some((Limit::Value(50000), 100000)));
        assert_eq!(parse_cpu_max(""), None);
    }

    #[test]
    fn test_parse_proc_cgroup() {
        assert_eq!(parse_proc_cgroup("0::/init.scope\n"), Some("/init.scope".to_string()));
        assert_eq!(parse_proc_cgroup("0::\n"), Some("/".to_string()));
        assert_eq!(parse_proc_cgroup("12:memory:/foo\n"), None);
        assert_eq!(
            parse_proc_cgroup("1:name=systemd:/x\n0::/user.slice\n"),
            Some("/user.slice".to_string())
        );
    }

    #[test]
    fn test_ancestor_paths() {
        assert_eq!(ancestor_paths("/"), vec!["/"]);
        assert_eq!(
            ancestor_paths("/user.slice/session-1.scope"),
            vec!["/", "/user.slice", "/user.slice/session-1.scope"]
        );
    }

    #[test]
    fn test_read_cgroup_chain_self() {
        // cgroup v2 が無い環境ではスキップ
        let Ok(path) = proc_cgroup_path(std::process::id()) else { return; };
        let chain = read_cgroup_chain(&path);
        assert_eq!(chain.first().map(|n| n.path.as_str()), Some("/"));
        assert_eq!(chain.last().map(|n| n.path.as_str()), Some(path.as_str()));
    }
}
