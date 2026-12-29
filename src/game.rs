//! Reglas de la partida. Un paso avanza exactamente una casilla; no usa tiempo ni teclado.

use std::collections::{HashSet, VecDeque};

use crate::grid::{Cell, Direction};
use crate::levels::{Food, Level};

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Moved,
    Ate,
    Crashed,
    Cleared,
}

pub struct Game {
    level: Level,
    // La cabeza va delante; la cola sale por el otro extremo.
    snake: VecDeque<Cell>,
    direction: Direction,
    queued_turn: Option<Direction>,
    eaten: usize,
    score: usize,
    tick: usize,
    bonus_food: Option<Food>,
    bonus_tiles: HashSet<Cell>,
}

impl Game {
    pub fn new(level: Level) -> Self {
        let bonus_tiles = level.bonus_tiles().collect();
        Self {
            snake: VecDeque::from(level.initial_snake()),
            level,
            direction: Direction::Right,
            queued_turn: None,
            eaten: 0,
            score: 0,
            tick: 0,
            bonus_food: None,
            bonus_tiles,
        }
    }

    pub fn restart_level(&mut self) {
        *self = Self::new(self.level.clone());
    }

    pub fn level(&self) -> &Level {
        &self.level
    }

    pub fn snake(&self) -> &VecDeque<Cell> {
        &self.snake
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    pub fn score(&self) -> usize {
        self.score
    }

    pub fn tick(&self) -> usize {
        self.tick
    }

    pub fn door_open(&self) -> bool {
        self.eaten == self.level.food.len()
    }

    pub fn food(&self) -> Option<Food> {
        self.level.food.get(self.eaten).copied().or(self.bonus_food)
    }

    fn spawn_bonus(&self) -> Option<Food> {
        let width = self.level.width as usize;
        let area = width * self.level.height as usize;
        // Recorre todas las casillas desde un desplazamiento que cambia con cada punto.
        let offset = self.eaten.wrapping_add(self.score.wrapping_mul(37)) % area;
        (0..area)
            .map(|index| (offset + index) % area)
            .map(|index| Cell::new((index % width) as i32, (index / width) as i32))
            .find(|cell| !self.snake.contains(cell) && self.bonus_tiles.contains(cell))
            .map(|cell| Food {
                cell,
                double: self.score.is_multiple_of(5),
            })
    }

    pub fn queue_turn(&mut self, direction: Direction) {
        // Solo un giro por paso: dos teclas rápidas no permiten invertir la marcha.
        if self.queued_turn.is_none()
            && direction != self.direction
            && direction != self.direction.opposite()
        {
            self.queued_turn = Some(direction);
        }
    }

    pub fn step(&mut self) -> Step {
        let direction = self.queued_turn.take().unwrap_or(self.direction);
        let next = self.snake[0].neighbor(direction);
        // Solo se permite salir por esa casilla, y únicamente con la puerta abierta.
        if self.door_open() && next == self.level.door {
            return Step::Cleared;
        }

        let collected = self.food().filter(|food| food.cell == next);
        // Reserva al menos una casilla segura para el próximo punto aunque se llene el mapa.
        let grows =
            collected.is_some() && self.snake.len() < self.bonus_tiles.len().saturating_sub(1);
        // Si no crece, la cola saldrá en este mismo paso y su casilla se puede ocupar.
        let occupied = self.snake.len() - usize::from(!grows);
        let body_after_move = || self.snake.iter().take(occupied).copied();
        if !self.level.contains(next)
            || self.level.traps.contains(&next)
            || body_after_move().any(|cell| cell == next)
            || self.level.patrols.iter().any(|patrol| {
                let current = patrol.position(self.tick);
                let destination = patrol.position(self.tick + 1);
                next == current
                    || next == destination
                    || body_after_move().any(|cell| cell == destination)
            })
        {
            return Step::Crashed;
        }

        self.tick += 1;
        self.direction = direction;
        if !grows {
            self.snake.pop_back();
        }
        self.snake.push_front(next);

        if let Some(food) = collected {
            self.score = self.score.saturating_add(food.points());
            if !self.door_open() {
                self.eaten += 1;
            }
            if self.door_open() {
                self.bonus_food = self.spawn_bonus();
            }
            return Step::Ate;
        }

        if self.door_open() && self.bonus_food.is_none() {
            self.bonus_food = self.spawn_bonus();
        }
        Step::Moved
    }
}

#[cfg(test)]
mod tests;
