//! Process list via sysinfo. `Proc` is a plain snapshot row; `sort_by_cpu` is a
//! pure, tested helper. Killing uses sysinfo's signal API.
use sysinfo::{Pid, ProcessRefreshKind, RefreshKind, Signal, System};

#[derive(Debug, Clone, PartialEq)]
pub struct Proc {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,     // percent
    pub mem_mb: u64,  // resident, MiB
}

/// Sort processes by CPU descending (stable on name for ties). Pure + tested.
pub fn sort_by_cpu(mut v: Vec<Proc>) -> Vec<Proc> {
    v.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal).then(a.name.cmp(&b.name)));
    v
}

/// Take a fresh snapshot. Two refreshes with a short gap so CPU% is meaningful.
pub fn snapshot() -> Vec<Proc> {
    let mut sys = System::new_with_specifics(
        RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
    );
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    std::thread::sleep(std::time::Duration::from_millis(200));
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let self_pid = std::process::id();
    let procs = sys
        .processes()
        .iter()
        .filter(|(pid, _)| pid.as_u32() != self_pid)
        .map(|(pid, p)| Proc {
            pid: pid.as_u32(),
            name: p.name().to_string_lossy().into_owned(),
            cpu: p.cpu_usage(),
            mem_mb: p.memory() / 1024 / 1024,
        })
        .collect();
    sort_by_cpu(procs)
}

/// Send a signal to a pid. Returns true if the process was found.
pub fn signal(pid: u32, sig: Signal) -> bool {
    let mut sys = System::new_with_specifics(RefreshKind::new().with_processes(ProcessRefreshKind::everything()));
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    if let Some(p) = sys.process(Pid::from_u32(pid)) {
        p.kill_with(sig).unwrap_or(false)
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sorts_by_cpu_desc() {
        let v = vec![
            Proc { pid: 1, name: "a".into(), cpu: 5.0, mem_mb: 10 },
            Proc { pid: 2, name: "b".into(), cpu: 50.0, mem_mb: 10 },
        ];
        let s = sort_by_cpu(v);
        assert_eq!(s[0].pid, 2);
        assert_eq!(s[1].pid, 1);
    }
}
