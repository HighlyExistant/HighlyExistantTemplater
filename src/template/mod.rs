use std::{fs::{File, OpenOptions}, io::{Read, Write}};

use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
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
    }
}

impl TemplateCommand {
    fn run_inner(&self, current_path: &String) -> anyhow::Result<()> {
        match self {
            Self::Dir { name, list } => {
                let cloned = if current_path.is_empty() {
                    name.clone()
                } else {
                    let mut current_path = current_path.clone();
                    current_path.push('/');
                    current_path.push_str(name);
                    current_path
                };
                if std::fs::exists(&cloned).ok() != Some(true) {
                    println!("Creating directory {}", cloned);
                    std::fs::create_dir(&cloned)?;
                }
                for command in list {
                    command.run_inner(&cloned)?;
                }
            }
            Self::File { name, data } => {
                let mut path = current_path.clone();
                path.push('/');
                path.push_str(name);
                println!("Creating file {}", path);
                let mut file = OpenOptions::new()
                    .create(true)
                    .read(true)
                    .write(true)
                    .open(path.clone())?;
                println!("Created file {}", path);
                file.write_fmt(format_args!("{data}"))?;
            }
            Self::List(list) => {
                for command in list {
                    command.run_inner(&current_path)?;
                }
            }
            Self::Run { cmd } => {
                let splitted = cmd.split(' ').collect::<Vec<_>>();
                println!("running {cmd}");
                let mut command = std::process::Command::new(splitted[0])
                    .args(&splitted[1..])
                    .spawn()?;
                let out = command.wait()?;
            }
        }
        anyhow::Ok(())
    }
    pub fn run(&self) -> anyhow::Result<()> {
        let current_path = String::new();
        self.run_inner(&current_path)
    }
}

/// [`TemplateFile`]'s are XML files which
/// execute commands sequentially
pub struct TemplateFile {
    root: TemplateCommand,
}

impl TemplateFile {
    pub fn from_reader(reader: impl Read) -> Self {
        let root: TemplateCommand = serde_xml_rs::from_reader(reader).unwrap();
        Self { root }
    }
}