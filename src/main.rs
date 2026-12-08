use hetemp::template::TemplateCommand;

const APP_DATA_FOLDER: &'static str = "hetemp_data";

fn main() -> anyhow::Result<()> {
    let args = std::env::args().collect::<Vec<_>>();
    let mut app_data = std::env::var_os("APPDATA").expect("APPDATA is not defined").to_str().unwrap().to_string();
    app_data.push('\\');
    app_data.push_str(APP_DATA_FOLDER);
    if std::fs::exists(&app_data).ok() != Some(true) {
        std::fs::create_dir(&app_data)?;
    }

    let cmd = &args[1]; 
    match cmd.as_str() { // Check options
        "create" => {
            let from = &args[2];
            let mut to = app_data.clone();
            to.push('\\');
            to.push_str(&from);
            println!("Copying {from} -> {to}");
            let _ = std::fs::copy(from, to)?;
        }
        "new" => {
            let template = &args[2];
            let mut new_template = app_data.clone();
            new_template.push('\\');
            new_template.push_str(&template);
            let command = std::fs::read_to_string(new_template)?;
            let template: TemplateCommand = serde_xml_rs::from_str(&command).unwrap();
            template.run()?;
        }
        _ => {
            println!("failed to parse command {}", cmd);
        }
    }
    
    anyhow::Ok(())
}
