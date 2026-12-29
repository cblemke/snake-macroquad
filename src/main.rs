//! Menú principal y navegación entre la campaña y el creador de mapas.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod editor;
mod game;
mod grid;
mod levels;
mod play;
mod records;
mod storage;
mod view;

use editor::{Editor, EditorAction};
use game::Step;
use macroquad::prelude::*;
use play::Play;

enum Scene {
    Menu,
    Game(Box<Play>),
    Editor,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake · Circuito".to_owned(),
        window_width: 1040,
        window_height: 740,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut scene = Scene::Menu;
    let mut audio = audio::Audio::load().await;
    let mut records = records::Records::load();
    // El borrador sobrevive al volver al menú y al probar el mapa.
    let mut editor = Editor::new();

    loop {
        if is_key_pressed(KeyCode::M) {
            audio.toggle_mute();
        }
        match &mut scene {
            Scene::Menu => {
                let (campaign, edit) = view::draw_menu();
                if campaign || is_key_pressed(KeyCode::Enter) {
                    scene = Scene::Game(Box::new(Play::campaign()));
                } else if edit || is_key_pressed(KeyCode::E) {
                    editor.refresh_library();
                    scene = Scene::Editor;
                }
            }
            Scene::Editor => match editor.frame() {
                EditorAction::Stay => {}
                EditorAction::Back => scene = Scene::Menu,
                EditorAction::Test(level) => scene = Scene::Game(Box::new(Play::preview(level))),
            },
            Scene::Game(play) => {
                let level = play.campaign_index;
                let (back, accept) = view::draw_play(play, level.map(|index| records.get(index)));
                if back {
                    scene = if play.campaign_index.is_some() {
                        Scene::Menu
                    } else {
                        Scene::Editor
                    };
                } else {
                    match play.update(accept) {
                        Some(Step::Ate) => {
                            audio.pickup();
                            if let Some(index) = level {
                                records.update(index, play.game.score());
                            }
                        }
                        Some(Step::Crashed) => audio.crash(),
                        _ => {}
                    }
                }
            }
        }
        next_frame().await;
    }
}
