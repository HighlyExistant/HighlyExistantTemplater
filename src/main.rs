use env_logger::Env;
use hetemp::{
    app::TemplateApp,
    template::{MatchCase, TemplateCommand},
};

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    let app = TemplateApp::new()?;
    app.run()?;
    // TemplateCommand::File {
    //     dependency: None,
    //     name: "yes".to_string(),
    //     data: "yes".to_string(),
    // };
    // let template = TemplateCommand::List(vec![
    //     TemplateCommand::File {
    //         dependency: None,
    //         name: "yes".to_string(),
    //         data: "yes".to_string(),
    //     },
    //     TemplateCommand::File {
    //         dependency: None,
    //         name: "two".to_string(),
    //         data: "two".to_string(),
    //     },
    // ]);
    // let template = TemplateCommand::Dir {
    //     dependency: None,
    //     name: "Man".to_string(),
    //     list: vec![
    //         TemplateCommand::File {
    //             dependency: None,
    //             name: "yes".to_string(),
    //             data: "yes".to_string(),
    //         },
    //         TemplateCommand::File {
    //             dependency: None,
    //             name: "two".to_string(),
    //             data: "two".to_string(),
    //         },
    //     ],
    // };
    // let text = serde_xml_rs::to_string(&template).unwrap();
    // println!("{text:}");
    anyhow::Ok(())
}
