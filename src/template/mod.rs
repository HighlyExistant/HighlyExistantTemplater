use std::{collections::{HashMap, HashSet}, fs::OpenOptions, io::Write};

use serde::{Deserialize, Serialize};

use crate::terminal::{r#match::MatchOption, input::TerminalInput};

#[derive(Debug, Clone)]
pub struct TemplateRunState {
    user_variables: HashMap<String, String>,
    user_booleans: HashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchCase {
    #[serde(rename = "@var")]
    pub var: String,
    #[serde(rename = "#text")]
    pub text: String,
}

#[serde_with::serde_as]
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateCommand {
    List {
        #[serde(default, rename = "#content", skip_serializing_if = "Vec::is_empty")]
        list: Vec<TemplateCommand>
    },
    Dir {
        #[serde(default, rename = "@dependency")]
        dependency: Option<String>,
        #[serde(rename = "@name")]
        name: String,
        #[serde(rename = "#content")]
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        list: Vec<TemplateCommand>,
    },
    #[serde(rename = "file")]
    File {
        #[serde(default, rename = "@dependency")]
        dependency: Option<String>,
        #[serde(rename = "@name")]
        name: String,
        #[serde(rename = "#text")]
        data: String,
    },
    Run {
        #[serde(default, rename = "@dependency")]
        dependency: Option<String>,
        #[serde(rename = "#text")]
        cmd: String,
    },
    Input {
        #[serde(default, rename = "@dependency")]
        dependency: Option<String>,
        #[serde(rename = "@id")]
        id: String,
        #[serde(rename = "#text")]
        text: String,
    },
    Match {
        #[serde(default, rename = "@dependency")]
        dependency: Option<String>,
        case: Vec<MatchCase>,
    },
}

impl TemplateCommand {
    fn has_dependency(dependency: &Option<String>, state: &TemplateRunState) -> bool {
        if let Some(dependency) = &dependency {
            state.user_booleans.contains(dependency)
        } else {
            true
        }
    }
    fn wildcard_text(state: &mut TemplateRunState, text: &mut String) {
        for (wildcard, change) in &state.user_variables {
            log::info!("changing @{wildcard} -> {change}");
            *text = text.replace(format!("@{wildcard}").as_str(), change);
        }
    }
    fn run_inner(&self, current_path: &String, state: &mut TemplateRunState) -> anyhow::Result<()> {
        match self {
            Self::Dir { dependency, name, list } => {
                if !Self::has_dependency(dependency, state) {
                    return anyhow::Ok(());
                }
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
            Self::File { dependency, name, data } => {
                if !Self::has_dependency(dependency, state) {
                    return anyhow::Ok(());
                }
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
            Self::List { list } => {
                log::info!("running list template command");
                for command in list {
                    command.run_inner(&current_path, state)?;
                }
                log::info!("finished running list dir template command");
            }
            Self::Run { dependency, cmd } => {
                if !Self::has_dependency(dependency, state) {
                    return anyhow::Ok(());
                }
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
            Self::Input { dependency, id, text } => {
                if !Self::has_dependency(dependency, state) {
                    return anyhow::Ok(());
                }
                log::info!("running option any command template command");
                let mut option = TerminalInput::new(text.clone());
                option.run();
                state
                    .user_variables
                    .insert(id.clone(), option.get_input().clone());
                log::info!("finished running option any command template command");
            }
            Self::Match { dependency, case } => {
                if !Self::has_dependency(dependency, state) {
                    return anyhow::Ok(());
                }
                log::info!("running match command template command");
                let vars = case.iter().map(|v|{
                    v.var.clone()
                }).collect::<Vec<_>>();
                let cases = case.iter().map(|v|{
                    v.text.clone()
                }).collect::<Vec<_>>();
                let mut option = MatchOption::new("choose".to_string(), vars, cases);
                option.run();
                state
                    .user_booleans
                    .insert(option.selected().unwrap());

                log::info!("finished running match command template command");
            }
        }
        anyhow::Ok(())
    }
    pub fn run(&self) -> anyhow::Result<()> {
        let mut state = TemplateRunState {
            user_variables: HashMap::new(),
            user_booleans: HashSet::new(),
        };
        let current_path = String::new();
        self.run_inner(&current_path, &mut state)
    }
}
