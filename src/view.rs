//! Dibujo compartido de los tableros, la partida y los botones.

use macroquad::prelude::*;

use crate::grid::{Cell, Direction};
use crate::levels::{LEVEL_COUNT, Level, Patrol};
use crate::play::{Play, Screen};

pub const BACKGROUND: Color = Color::from_rgba(12, 21, 28, 255);
pub const PANEL: Color = Color::from_rgba(19, 34, 43, 255);
pub const GRID: Color = Color::from_rgba(35, 55, 62, 255);
pub const TEXT: Color = Color::from_rgba(232, 241, 238, 255);
pub const MUTED: Color = Color::from_rgba(157, 181, 184, 255);
pub const GREEN: Color = Color::from_rgba(146, 243, 181, 255);
pub const BODY: Color = Color::from_rgba(63, 155, 122, 255);
pub const GOLD: Color = Color::from_rgba(255, 202, 106, 255);
pub const BONUS: Color = Color::from_rgba(212, 155, 255, 255);
pub const TRAP: Color = Color::from_rgba(247, 139, 138, 255);

pub struct Board {
    pub rect: Rect,
    pub tile: f32,
}

impl Board {
    pub fn fit(level: &Level, area: Rect, max_tile: f32) -> Self {
        let columns = level.width as f32;
        let rows = level.height as f32;
        // Reserva una corona de una casilla para dibujar la puerta exterior.
        let tile = (area.w / (columns + 2.0))
            .min(area.h / (rows + 2.0))
            .min(max_tile)
            .floor();
        let width = columns * tile;
        let height = rows * tile;
        let rect = Rect::new(
            area.x + (area.w - width) / 2.0,
            area.y + (area.h - height) / 2.0,
            width,
            height,
        );
        Self { rect, tile }
    }

    pub fn center(&self, cell: Cell) -> Vec2 {
        vec2(
            self.rect.x + (cell.x as f32 + 0.5) * self.tile,
            self.rect.y + (cell.y as f32 + 0.5) * self.tile,
        )
    }

    pub fn cell_at(&self, mouse: Vec2, outside: bool) -> Option<Cell> {
        let local = mouse - self.rect.point();
        let margin = if outside { self.tile } else { 0.0 };
        (local.x >= -margin
            && local.y >= -margin
            && local.x < self.rect.w + margin
            && local.y < self.rect.h + margin)
            .then(|| {
                Cell::new(
                    (local.x / self.tile).floor() as i32,
                    (local.y / self.tile).floor() as i32,
                )
            })
    }

    pub fn draw_grid(&self, level: &Level) {
        let Rect { x, y, w, h } = self.rect;
        draw_rectangle(x, y, w, h, PANEL);
        for col in 1..level.width {
            let line = x + col as f32 * self.tile;
            draw_line(line, y, line, y + h, 1.0, GRID);
        }
        for row in 1..level.height {
            let line = y + row as f32 * self.tile;
            draw_line(x, line, x + w, line, 1.0, GRID);
        }
        draw_rectangle_lines(x, y, w, h, 2.0, MUTED);
    }

    pub fn draw_trap(&self, cell: Cell) {
        let point = self.center(cell);
        let radius = self.tile * 0.19;
        for slope in [-1.0, 1.0] {
            draw_line(
                point.x - radius,
                point.y - radius * slope,
                point.x + radius,
                point.y + radius * slope,
                2.0,
                TRAP,
            );
        }
    }

    pub fn draw_patrol(&self, patrol: Patrol, tick: usize) {
        let a = self.center(patrol.start);
        let b = self.center(patrol.end);
        draw_line(a.x, a.y, b.x, b.y, 3.0, TRAP.with_alpha(0.35));
        self.draw_patrol_marker(patrol.position(tick));
    }

    pub fn draw_patrol_marker(&self, cell: Cell) {
        let center = self.center(cell);
        let size = self.tile * 0.58;
        draw_rectangle(
            center.x - size / 2.0,
            center.y - size / 2.0,
            size,
            size,
            TRAP,
        );
        draw_line(
            center.x - size * 0.25,
            center.y,
            center.x + size * 0.25,
            center.y,
            2.0,
            BACKGROUND,
        );
    }

    pub fn draw_open_exit(&self, door: Cell, entry: Cell) {
        let from = self.center(entry);
        let to = self.center(door);
        let mid = (from + to) / 2.0;
        let tangent = (to - from).normalize().perp() * (self.tile * 0.4);
        draw_line(
            mid.x - tangent.x,
            mid.y - tangent.y,
            mid.x + tangent.x,
            mid.y + tangent.y,
            4.0,
            PANEL,
        );
        self.draw_door(door);
    }

    pub fn draw_door(&self, cell: Cell) {
        let p = self.center(cell);
        let size = self.tile * 0.58;
        draw_rectangle_lines(p.x - size / 2.0, p.y - size / 2.0, size, size, 2.0, TEXT);
        draw_circle(p.x + size * 0.22, p.y, 2.0, GOLD);
    }

    pub fn draw_segment(&self, cell: Cell, facing: Option<Direction>) {
        let p = self.center(cell);
        let size = self.tile - 4.0;
        let color = if facing.is_some() { GREEN } else { BODY };
        draw_rectangle(p.x - size / 2.0, p.y - size / 2.0, size, size, color);
        if let Some(direction) = facing {
            let offset = Cell::new(0, 0).neighbor(direction);
            let forward = vec2(offset.x as f32, offset.y as f32);
            let across = vec2(-forward.y, forward.x);
            for side in [-1.0, 1.0] {
                let eye = p + (forward + across * side) * (self.tile * 0.18);
                draw_circle(eye.x, eye.y, self.tile * 0.075, BACKGROUND);
            }
        }
    }
}

pub fn centered(text: &str, x: f32, y: f32, size: u16, color: Color) {
    let metrics = measure_text(text, None, size, 1.0);
    draw_text(
        text,
        x - metrics.width / 2.0,
        y + metrics.offset_y - metrics.height / 2.0,
        size as f32,
        color,
    );
}

pub fn button(rect: Rect, label: &str, selected: bool) -> bool {
    let hover = rect.contains(mouse_position().into());
    let accent = if selected { GREEN } else { TEXT };
    let fill = if hover || selected { GRID } else { PANEL };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.0,
        if hover || selected { GREEN } else { GRID },
    );
    centered(
        label,
        rect.x + rect.w / 2.0,
        rect.y + rect.h / 2.0,
        20,
        accent,
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
}

pub fn draw_menu() -> (bool, bool) {
    clear_background(BACKGROUND);
    let x = screen_width() / 2.0;
    centered("Snake · Circuito", x, 232.0, 64, GREEN);
    let campaign = button(
        Rect::new(x - 160.0, 330.0, 320.0, 58.0),
        "Jugar campaña",
        true,
    );
    let editor = button(
        Rect::new(x - 160.0, 406.0, 320.0, 58.0),
        "Creador de mapas",
        false,
    );
    (campaign, editor)
}

pub fn draw_play(play: &Play, record: Option<usize>) -> (bool, bool) {
    clear_background(BACKGROUND);

    let game = &play.game;
    let title = match play.campaign_index {
        Some(index) => format!("Nivel {:02} / {LEVEL_COUNT:02}", index + 1),
        None => "Prueba de mapa".to_owned(),
    };
    draw_text(&title, 44.0, 61.0, 34.0, TEXT);
    let status = if game.door_open() {
        format!("{} puntos · Salida abierta", game.score())
    } else {
        format!("Puntos  {} / {}", game.score(), game.level().goal())
    };
    draw_text(&status, 430.0, 51.0, 26.0, GOLD);
    if let Some(record) = record {
        draw_text(format!("Récord: {record}"), 430.0, 76.0, 19.0, MUTED);
    }
    let back = button(
        Rect::new(800.0, 33.0, 196.0, 40.0),
        if play.campaign_index.is_some() {
            "Menú principal"
        } else {
            "Volver al editor"
        },
        false,
    );
    draw_line(44.0, 90.0, 996.0, 90.0, 1.0, GRID);

    let level = game.level();
    let board = Board::fit(level, Rect::new(44.0, 108.0, 952.0, 490.0), 34.0);
    board.draw_grid(level);
    for &cell in &level.traps {
        board.draw_trap(cell);
    }
    for &patrol in &level.patrols {
        board.draw_patrol(patrol, game.tick());
    }
    if game.door_open()
        && let Some(entry) = level.door_entry()
    {
        board.draw_open_exit(level.door, entry);
    }
    for (index, &cell) in game.snake().iter().enumerate() {
        board.draw_segment(cell, (index == 0).then(|| game.direction()));
    }
    if let Some(food) = game.food() {
        let point = board.center(food.cell);
        let color = if food.double { BONUS } else { GOLD };
        if game.snake().contains(&food.cell) {
            // Si el destino nace bajo el cuerpo, lo señalamos hasta que se libere.
            let size = board.tile - 2.0;
            draw_rectangle_lines(
                point.x - size / 2.0,
                point.y - size / 2.0,
                size,
                size,
                2.0,
                color,
            );
        } else {
            draw_poly(
                point.x,
                point.y,
                4,
                board.tile * if food.double { 0.38 } else { 0.29 },
                0.0,
                color,
            );
            if food.double {
                centered(
                    "2",
                    point.x,
                    point.y,
                    (board.tile * 0.48) as u16,
                    BACKGROUND,
                );
            }
        }
    }

    let x = screen_width() / 2.0;
    let prompt = match play.screen {
        Screen::Ready => Some(("Abre la salida o sigue sumando puntos", "Empezar")),
        Screen::Playing => None,
        Screen::Paused => Some(("En pausa", "Continuar")),
        Screen::Lost => Some(("Has chocado", "Reintentar")),
        Screen::Won if play.campaign_index.is_none() => {
            Some(("¡Mapa superado!", "Volver a probar"))
        }
        Screen::Won => Some(("¡Circuito completado!", "Volver al nivel 1")),
    };
    let accept = prompt.is_some_and(|(message, label)| {
        centered(message, x, 621.0, 25, GREEN);
        button(Rect::new(x - 100.0, 645.0, 200.0, 38.0), label, true)
    });
    centered(
        "Flechas / WASD: girar     ·     P / Esc: pausa     ·     Intro: continuar     ·     M: sonido",
        x,
        713.0,
        20,
        MUTED,
    );
    (back, accept)
}
