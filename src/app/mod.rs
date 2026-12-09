use crate::template::TemplateCommand;

pub enum TemplateArgRunCode {
    FileNotFound,
    Success,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateAppArg {
    New(String),
    Create(String),
    NewLocal(String),
}

impl TemplateAppArg {
    pub fn from_arg(args: &[String]) -> anyhow::Result<(Self, usize)> {
        match args[0].as_str() {
            "new" => {
                let argument = args
                    .get(1)
                    .ok_or(anyhow::Error::msg("Failed to find another argument"))?;
                anyhow::Ok((Self::New(argument.clone()), 2))
            }
            "create" => {
                let argument = args
                    .get(1)
                    .ok_or(anyhow::Error::msg("Failed to find another argument"))?;
                anyhow::Ok((Self::Create(argument.clone()), 2))
            }
            "new_local" => {
                let argument1 = args
                    .get(1)
                    .ok_or(anyhow::Error::msg("Failed to find another argument"))?;
                anyhow::Ok((Self::NewLocal(argument1.clone()), 2))
            }
            _ => Err(anyhow::Error::msg("wrong arg")),
        }
    }
}

pub struct TemplateApp {
    arguments: Vec<TemplateAppArg>,
    app_data: String,
}

impl TemplateApp {
    const APP_DATA_FOLDER: &'static str = "hetemp_data";
    pub fn new() -> anyhow::Result<Self> {
        let app_data = Self::create_app_data_folder()?;
        let args = std::env::args().collect::<Vec<_>>();
        
        let mut arguments = vec![];
        let mut i = 1;
        while i < args.len() {
            let (template, inc) = TemplateAppArg::from_arg(&args[i..])?;
            arguments.push(template);
            i += inc;
        }

        anyhow::Ok(Self {
            arguments,
            app_data,
        })
    }
    fn app_data_path(&self, append: &String) -> String {
        let mut path = self.app_data.clone();
        path.push('\\');
        path.push_str(append);
        path
    }
    fn run_arg(&self, arg: &TemplateAppArg) -> anyhow::Result<TemplateArgRunCode> {
        match arg {
            // Check options
            TemplateAppArg::Create(create) => {
                // Creates a new template from a file in local directory, in system files.
                let from = create;
                let to = self.app_data_path(&from);
                log::info!("Copying {from} -> {to}");
                let result = std::fs::copy(from, to);
                match result {
                    Ok(ok) => {
                        log::info!("Succesfully created file with code {}", ok);
                    }
                    Err(err) => {
                        log::error!("{}", err);
                        return anyhow::Ok(TemplateArgRunCode::FileNotFound);
                    }
                }
            }
            TemplateAppArg::New(new) => {
                // Loads template from system files, in local directory.
                let template = new;
                let new_template = self.app_data_path(&template);
                log::info!("Creating {new_template}");
                let result = std::fs::read_to_string(new_template);
                let command = match result {
                    Ok(ok) => {
                        log::info!("Succesfully created file with code {}", ok);
                        ok
                    }
                    Err(err) => {
                        log::error!("{}", err);
                        return anyhow::Ok(TemplateArgRunCode::FileNotFound);
                    }
                };
                let template: TemplateCommand = serde_xml_rs::from_str(&command).unwrap();
                template.run()?;
            }
            TemplateAppArg::NewLocal(local) => {
                // Loads template from system files, in local directory.
                log::info!("Creating {local}");
                let result = std::fs::read_to_string(local);
                let command = match result {
                    Ok(ok) => {
                        log::info!("Succesfully created file with code {}", ok);
                        ok
                    }
                    Err(err) => {
                        log::error!("{}", err);
                        return anyhow::Ok(TemplateArgRunCode::FileNotFound);
                    }
                };
                let template: TemplateCommand = serde_xml_rs::from_str(&command).unwrap();
                template.run()?;
            }
        }
        anyhow::Ok(TemplateArgRunCode::Success)
    }
    pub fn run(&self) -> anyhow::Result<TemplateArgRunCode> {
        for arg in &self.arguments {
            self.run_arg(arg)?;
        }
        anyhow::Ok(TemplateArgRunCode::Success)
    }
    fn create_app_data_folder() -> anyhow::Result<String> {
        let mut app_data = std::env::var_os("APPDATA")
            .ok_or(anyhow::Error::msg("APPDATA is not defined"))?
            .into_string()
            .unwrap();
        app_data.push('\\');
        app_data.push_str(Self::APP_DATA_FOLDER);
        if std::fs::exists(&app_data).ok() != Some(true) {
            std::fs::create_dir(&app_data)?;
        }
        anyhow::Ok(app_data)
    }
}
