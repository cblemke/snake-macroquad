//! Un récord independiente por tablero de la campaña, guardado en texto local.

use std::{fs, path::Path};

use crate::{levels::LEVEL_COUNT, storage::replace_file};

const FILE: &str = "records.txt";

pub struct Records([usize; LEVEL_COUNT]);

impl Records {
    pub fn load() -> Self {
        let mut scores = [0; LEVEL_COUNT];
        if let Ok(contents) = fs::read_to_string(FILE) {
            for (record, line) in scores.iter_mut().zip(contents.lines()) {
                *record = line.parse().unwrap_or_default();
            }
        }
        Self(scores)
    }

    pub fn get(&self, level: usize) -> usize {
        self.0[level]
    }

    pub fn update(&mut self, level: usize, score: usize) {
        if score <= self.0[level] {
            return;
        }
        self.0[level] = score;
        let contents = self.0.map(|value| value.to_string()).join("\n");
        if let Err(error) = replace_file(Path::new(FILE), &contents) {
            eprintln!("No se pudo guardar el récord: {error}");
        }
    }
}
