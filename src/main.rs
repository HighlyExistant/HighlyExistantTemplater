use env_logger::Env;
use hetemp::app::TemplateApp;

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    let app = TemplateApp::new()?;
    app.run()?;

    anyhow::Ok(())
}
