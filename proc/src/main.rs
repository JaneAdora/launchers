mod source;
mod app;

use launcher_core::summary::{wants_summary, Summary};

fn build_summary(procs: &[source::Proc]) -> Summary {
    let headline = procs.first().map(|p| format!("{} {:.0}%", p.name, p.cpu)).unwrap_or_else(|| "idle".into());
    let items: Vec<String> = procs.iter().take(3).map(|p| format!("{} {:.0}%", p.name, p.cpu)).collect();
    Summary::new("proc", headline, items, procs.len())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if wants_summary(&args) {
        println!("{}", build_summary(&source::snapshot()).emit_json());
        return Ok(());
    }
    app::run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::Proc;
    #[test]
    fn headline_is_top_proc() {
        let p = vec![Proc { pid: 1, name: "firefox".into(), cpu: 87.0, mem_mb: 100 }];
        assert_eq!(build_summary(&p).headline, "firefox 87%");
    }
}
