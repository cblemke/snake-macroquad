//! Archivos locales del editor. La campaña se puede abrir, pero nunca se sobrescribe.

use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::levels::{LEVEL_COUNT, Level};
use crate::storage::{replace_file, write_new};

const DIRECTORY: &str = "mapas";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Campaign(usize),
    File(PathBuf),
}

impl Source {
    pub fn label(&self) -> String {
        match self {
            Self::Campaign(index) => format!("Campaña · Nivel {:02}", index + 1),
            Self::File(path) => path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
        }
    }

    pub fn load(&self) -> Result<Level, String> {
        match self {
            Self::Campaign(index) => Ok(Level::campaign(*index)),
            Self::File(path) => {
                let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
                Level::parse(&contents)
            }
        }
    }
}

pub fn sources() -> io::Result<Vec<Source>> {
    let mut list: Vec<_> = (0..LEVEL_COUNT).map(Source::Campaign).collect();
    let entries = match fs::read_dir(DIRECTORY) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(list),
        Err(error) => return Err(error),
    };
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "snake") && entry.file_type()?.is_file() {
            paths.push(path);
        }
    }
    paths.sort();
    list.extend(paths.into_iter().map(Source::File));
    Ok(list)
}

pub fn save(level: &Level, current: Option<&Source>) -> Result<Source, String> {
    level.validate()?;
    save_file(&level.encode(), current)
        .map(Source::File)
        .map_err(|error| error.to_string())
}

fn save_file(contents: &str, current: Option<&Source>) -> io::Result<PathBuf> {
    fs::create_dir_all(DIRECTORY)?;
    if let Some(Source::File(path)) = current {
        replace_file(path, contents)?;
        return Ok(path.clone());
    }

    for number in 1.. {
        let path = Path::new(DIRECTORY).join(format!("mapa-{number:03}.snake"));
        match write_new(&path, contents) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    unreachable!()
}
