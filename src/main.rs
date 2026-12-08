use hetemp::{app::TemplateApp, template::TemplateCommand};

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let app = TemplateApp::new()?;
    app.run()?;
    
    anyhow::Ok(())
}
