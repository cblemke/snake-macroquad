//! Presenta una partida y decide qué hacer cuando se cruza la puerta.

use macroquad::prelude::*;

use crate::game::{Game, Step};
use crate::grid::Direction;
use crate::levels::{LEVEL_COUNT, Level};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Ready,
    Playing,
    Paused,
    Lost,
    Won,
}

pub struct Play {
    pub game: Game,
    pub screen: Screen,
    // None representa la prueba de un mapa suelto, sin niveles posteriores.
    pub campaign_index: Option<usize>,
    elapsed: f32,
}

impl Play {
    pub fn campaign() -> Self {
        Self::new(Level::campaign(0), Some(0))
    }

    pub fn preview(level: Level) -> Self {
        Self::new(level, None)
    }

    fn new(level: Level, campaign_index: Option<usize>) -> Self {
        Self {
            game: Game::new(level),
            screen: Screen::Ready,
            campaign_index,
            elapsed: 0.0,
        }
    }

    pub fn update(&mut self, accept: bool) -> Option<Step> {
        let enter = accept || is_key_pressed(KeyCode::Enter);
        let pause = is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape);
        match self.screen {
            Screen::Ready if enter => self.screen = Screen::Playing,
            Screen::Playing if pause => self.screen = Screen::Paused,
            Screen::Paused if pause || enter => self.screen = Screen::Playing,
            Screen::Lost | Screen::Won if enter => {
                if self.screen == Screen::Won && self.campaign_index.is_some() {
                    *self = Self::campaign();
                } else {
                    self.game.restart_level();
                    self.elapsed = 0.0;
                    self.screen = Screen::Playing;
                }
            }
            Screen::Playing => return self.advance_clock(),
            _ => {}
        }
        None
    }

    fn advance_clock(&mut self) -> Option<Step> {
        if let Some(direction) = pressed_direction() {
            self.game.queue_turn(direction);
        }

        // Como máximo un paso por fotograma aunque el juego se bloquee un instante.
        let interval = Level::step_seconds(self.campaign_index.unwrap_or(0));
        self.elapsed += get_frame_time().min(interval);
        if self.elapsed < interval {
            return None;
        }
        self.elapsed -= interval;
        let event = self.game.step();
        match event {
            Step::Moved | Step::Ate => {}
            Step::Crashed => self.screen = Screen::Lost,
            Step::Cleared => {
                let next = self.campaign_index.map(|index| index + 1);
                if let Some(index) = next.filter(|&index| index < LEVEL_COUNT) {
                    *self = Self::new(Level::campaign(index), Some(index));
                } else {
                    self.screen = Screen::Won;
                }
            }
        }
        Some(event)
    }
}

fn pressed_direction() -> Option<Direction> {
    [
        (KeyCode::Up, KeyCode::W, Direction::Up),
        (KeyCode::Down, KeyCode::S, Direction::Down),
        (KeyCode::Left, KeyCode::A, Direction::Left),
        (KeyCode::Right, KeyCode::D, Direction::Right),
    ]
    .into_iter()
    .find(|&(arrow, letter, _)| is_key_pressed(arrow) || is_key_pressed(letter))
    .map(|(_, _, direction)| direction)
}
