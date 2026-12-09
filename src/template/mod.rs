use std::{collections::HashMap, fs::OpenOptions, io::Write};

use serde::{Deserialize, Serialize};

use crate::terminal::TerminalOption;
#[derive(Debug, Clone)]
pub struct TemplateRunState {
    user_variables: HashMap<String, String>,
}

#[serde_with::serde_as]
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateCommand {
    List(#[serde(default, skip_serializing_if = "Vec::is_empty")] Vec<TemplateCommand>),
    Dir {
        #[serde(rename = "@name")]
        name: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        list: Vec<TemplateCommand>,
    },
    #[serde(rename = "file")]
    File {
        #[serde(rename = "@name")]
        name: String,
        #[serde(rename = "#text")]
        data: String,
    },
    Run {
        #[serde(rename = "#text")]
        cmd: String,
    },
    OptionAny {
        #[serde(rename = "@id")]
        id: String,
        #[serde(rename = "#text")]
        text: String,
    },
}

impl TemplateCommand {
    fn wildcard_text(state: &mut TemplateRunState, text: &mut String) {
        for (wildcard, change) in &state.user_variables {
            log::info!("changing @{wildcard} -> {change}");
            *text = text.replace(format!("@{wildcard}").as_str(), change);
        }
    }
    fn run_inner(&self, current_path: &String, state: &mut TemplateRunState) -> anyhow::Result<()> {
        match self {
            Self::Dir { name, list } => {
                log::info!("running dir template command");
                let cloned = if current_path.is_empty() {
                    name.clone()
                } else {
                    let mut current_path = current_path.clone();
                    current_path.push('/');
                    current_path.push_str(name);
                    current_path
                };
                if std::fs::exists(&cloned).ok() != Some(true) {
                    log::info!("Creating directory {}", cloned);
                    std::fs::create_dir(&cloned)?;
                }
                for command in list {
                    command.run_inner(&cloned, state)?;
                }
                log::info!("finished running dir template command");
            }
            Self::File { name, data } => {
                log::info!("running file template command");
                let path = if current_path.is_empty() {
                    name.clone()
                } else {
                    let mut current_path = current_path.clone();
                    current_path.push('/');
                    current_path.push_str(name);
                    current_path
                };
                log::info!("Creating file {}", path);
                let mut file = OpenOptions::new()
                    .create(true)
                    .read(true)
                    .write(true)
                    .truncate(true)
                    .open(path.clone())?;
                log::info!("Created file {}", path);
                let mut data = data.clone();
                Self::wildcard_text(state, &mut data);
                file.write_fmt(format_args!("{data}"))?;
                log::info!("finished running file template command");
            }
            Self::List(list) => {
                log::info!("running list template command");
                for command in list {
                    command.run_inner(&current_path, state)?;
                }
                log::info!("finished running list dir template command");
            }
            Self::Run { cmd } => {
                log::info!("running command template command");
                let mut splitted = cmd.split(' ').map(Into::into).collect::<Vec<String>>();
                for arg in &mut splitted {
                    Self::wildcard_text(state, arg);
                }
                let x = splitted
                    .iter()
                    .flat_map(|v| v.chars().chain([' ']))
                    .collect::<String>();
                log::info!("running {}", x);
                let mut command = std::process::Command::new(&splitted[0])
                    .args(&splitted[1..])
                    .spawn();
                match &mut command {
                    Ok(ok) => {
                        let _out = ok.wait()?;
                        if _out.success() {
                            log::info!("finished running command template command succesfully");
                        } else {
                            log::error!("finished running command template command with {_out}");
                        }
                    }
                    Err(err) => {
                        log::error!("finished running command template command with error: {err}");
                    }
                }
            }
            Self::OptionAny { id, text } => {
                log::info!("running option any command template command");
                let mut option = TerminalOption::new(text.clone());
                option.run();
                state
                    .user_variables
                    .insert(id.clone(), option.get_input().clone());
                log::info!("finished running option any command template command");
            }
        }
        anyhow::Ok(())
    }
    pub fn run(&self) -> anyhow::Result<()> {
        let mut state = TemplateRunState {
            user_variables: HashMap::new(),
        };
        let current_path = String::new();
        self.run_inner(&current_path, &mut state)
    }
}
