mod source;
mod summary_cmd;
mod app;

use launcher_core::summary::wants_summary;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if wants_summary(&args) {
        let repos = source::discover_repos();
        println!("{}", summary_cmd::build_summary(&repos).emit_json());
        return Ok(());
    }
    app::run()
}
