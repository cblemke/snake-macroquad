//! Creador visual: la cuadrícula edita el mismo Level que usa la partida.

mod library;

use macroquad::prelude::*;

use crate::grid::{Cell, Direction};
use crate::levels::{Food, Level, MAX_HEIGHT, MAX_WIDTH, MIN_HEIGHT, MIN_WIDTH, Patrol};
use crate::view::{self, BACKGROUND, BODY, Board, GOLD, GREEN, MUTED, TEXT};
use library::Source;

pub enum EditorAction {
    Stay,
    Back,
    Test(Level),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Start,
    Trap,
    Point,
    Door,
    Patrol,
    Erase,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Replace {
    New,
    Load(usize),
}

pub struct Editor {
    level: Level,
    origin: Option<Source>,
    sources: Vec<Source>,
    cursor: usize,
    tool: Tool,
    selected_point: Option<usize>,
    patrol_start: Option<Cell>,
    dirty: bool,
    confirm: Option<Replace>,
    notice: String,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            level: Level::blank(),
            origin: None,
            sources: Vec::new(),
            cursor: 0,
            tool: Tool::Point,
            selected_point: None,
            patrol_start: None,
            dirty: false,
            confirm: None,
            notice: String::new(),
        }
    }

    pub fn refresh_library(&mut self) {
        match library::sources() {
            Ok(sources) => self.sources = sources,
            Err(error) => {
                self.notice = format!("No se pudo leer mapas/: {error}");
                self.sources = (0..crate::levels::LEVEL_COUNT)
                    .map(Source::Campaign)
                    .collect();
            }
        }
        self.cursor = self.cursor.min(self.sources.len() - 1);
    }

    pub fn frame(&mut self) -> EditorAction {
        clear_background(BACKGROUND);
        draw_text("Creador de mapas", 44.0, 62.0, 38.0, TEXT);
        if view::button(Rect::new(800.0, 31.0, 196.0, 41.0), "Menú principal", false)
            || is_key_pressed(KeyCode::Escape)
        {
            return EditorAction::Back;
        }

        self.draw_library();
        if let Some(action) = self.draw_tools() {
            return action;
        }

        let board = Board::fit(&self.level, Rect::new(44.0, 151.0, 658.0, 470.0), 40.0);
        let mouse_cell = board.cell_at(mouse_position().into(), self.tool == Tool::Door);
        if let Some(cell) = mouse_cell {
            if is_mouse_button_pressed(MouseButton::Right) {
                self.edit_cell(cell, Tool::Erase);
            } else if is_mouse_button_pressed(MouseButton::Left) {
                self.edit_cell(cell, self.tool);
            }
        }
        self.draw_board(&board, mouse_cell);
        self.draw_status(mouse_cell);
        EditorAction::Stay
    }

    fn draw_library(&mut self) {
        let previous = view::button(Rect::new(44.0, 91.0, 46.0, 40.0), "<", false);
        let next = view::button(Rect::new(96.0, 91.0, 46.0, 40.0), ">", false);
        if previous || next {
            let len = self.sources.len();
            self.cursor = (self.cursor + if previous { len - 1 } else { 1 }) % len;
            self.confirm = None;
            self.notice.clear();
        }
        let source = &self.sources[self.cursor];
        let label: String = source.label().chars().take(31).collect();
        draw_text(&label, 156.0, 118.0, 22.0, TEXT);

        if view::button(Rect::new(460.0, 91.0, 116.0, 40.0), "Cargar", false) {
            self.replace(Replace::Load(self.cursor));
        }
        if view::button(Rect::new(584.0, 91.0, 118.0, 40.0), "Nuevo", false) {
            self.replace(Replace::New);
        }
    }

    fn replace(&mut self, action: Replace) {
        if self.dirty && self.confirm != Some(action) {
            self.confirm = Some(action);
            self.notice = "Hay cambios sin guardar. Repite el botón para descartarlos.".into();
            return;
        }
        self.confirm = None;

        let (level, source) = match action {
            Replace::New => (Ok(Level::blank()), None),
            Replace::Load(index) => {
                let source = self.sources[index].clone();
                (source.load(), Some(source))
            }
        };
        match level {
            Ok(level) => {
                self.level = level;
                self.origin = source;
                self.selected_point = None;
                self.patrol_start = None;
                self.dirty = false;
                self.notice.clear();
            }
            Err(error) => self.notice = format!("No se pudo cargar: {error}"),
        }
    }

    fn draw_tools(&mut self) -> Option<EditorAction> {
        let tools = [
            (Tool::Start, "Salida", 738.0, 143.0),
            (Tool::Trap, "Trampa", 870.0, 143.0),
            (Tool::Point, "Punto", 738.0, 187.0),
            (Tool::Door, "Puerta", 870.0, 187.0),
            (Tool::Patrol, "Patrulla", 738.0, 231.0),
            (Tool::Erase, "Borrar", 870.0, 231.0),
        ];
        for (tool, label, x, y) in tools {
            if view::button(Rect::new(x, y, 126.0, 37.0), label, self.tool == tool) {
                self.tool = tool;
                self.patrol_start = None;
                self.notice.clear();
            }
        }

        self.dimension_controls(true, 296.0);
        self.dimension_controls(false, 341.0);

        let selection = match self.selected_point {
            Some(index) => format!("Punto {} / {}", index + 1, self.level.food.len()),
            None => format!("Meta: {} puntos", self.level.goal()),
        };
        draw_text(&selection, 738.0, 421.0, 22.0, GOLD);
        if view::button(Rect::new(738.0, 435.0, 126.0, 38.0), "Antes", false) {
            self.reorder(-1);
        }
        if view::button(Rect::new(870.0, 435.0, 126.0, 38.0), "Después", false) {
            self.reorder(1);
        }
        let double = self
            .selected_point
            .is_some_and(|index| self.level.food[index].double);
        if view::button(
            Rect::new(738.0, 479.0, 258.0, 35.0),
            "Punto doble ×2",
            double,
        ) {
            if let Some(index) = self.selected_point {
                self.level.food[index].double = !double;
                self.changed();
            } else {
                self.notice = "Selecciona un punto para cambiar su valor.".into();
            }
        }

        let save_label = if matches!(self.origin, Some(Source::File(_))) {
            "Guardar cambios"
        } else {
            "Guardar mapa propio"
        };
        if view::button(Rect::new(738.0, 526.0, 258.0, 42.0), save_label, false) {
            self.save();
        }
        if view::button(Rect::new(738.0, 577.0, 258.0, 42.0), "Probar mapa", true) {
            self.confirm = None;
            match self.level.validate() {
                Ok(()) => return Some(EditorAction::Test(self.level.clone())),
                Err(error) => self.notice = error,
            }
        }
        None
    }

    fn dimension_controls(&mut self, horizontal: bool, y: f32) {
        let (title, value) = if horizontal {
            ("Columnas", self.level.width)
        } else {
            ("Filas", self.level.height)
        };
        draw_text(format!("{title}: {value}"), 738.0, y + 24.0, 21.0, TEXT);
        let minus = view::button(Rect::new(910.0, y, 40.0, 34.0), "-", false);
        let plus = view::button(Rect::new(956.0, y, 40.0, 34.0), "+", false);
        if minus || plus {
            self.resize(horizontal, if plus { 1 } else { -1 });
        }
    }

    fn resize(&mut self, horizontal: bool, delta: i32) {
        let (width, height) = if horizontal {
            (
                (self.level.width + delta).clamp(MIN_WIDTH, MAX_WIDTH),
                self.level.height,
            )
        } else {
            (
                self.level.width,
                (self.level.height + delta).clamp(MIN_HEIGHT, MAX_HEIGHT),
            )
        };
        if (width, height) == (self.level.width, self.level.height) {
            return;
        }
        let mut door = self.level.door;
        if door.x == self.level.width {
            door.x = width;
        }
        if door.y == self.level.height {
            door.y = height;
        }
        let cropped = self
            .level
            .initial_snake()
            .into_iter()
            .chain(self.level.traps.iter().copied())
            .chain(self.level.food.iter().map(|food| food.cell))
            .chain(self.level.patrols.iter().flat_map(|patrol| patrol.cells()))
            .any(|cell| cell.x >= width || cell.y >= height);
        let entry = Cell::new(door.x.clamp(0, width - 1), door.y.clamp(0, height - 1));
        if cropped
            || !entry.is_adjacent(door)
            || self.level.traps.contains(&entry)
            || self.level.in_patrol_lane(entry)
        {
            self.notice = "Retira o mueve las piezas del borde antes de cambiar el tamaño.".into();
            return;
        }
        self.level.width = width;
        self.level.height = height;
        self.level.door = door;
        self.patrol_start = None;
        self.changed();
    }

    fn edit_cell(&mut self, cell: Cell, tool: Tool) {
        let trap = self.level.traps.iter().position(|&tile| tile == cell);
        let point = self.level.food.iter().position(|food| food.cell == cell);
        let patrol = self
            .level
            .patrols
            .iter()
            .position(|patrol| patrol.cells().any(|tile| tile == cell));
        match tool {
            Tool::Door => {
                self.place_door(cell);
                return;
            }
            Tool::Patrol => {
                self.place_patrol(cell);
                return;
            }
            _ => {}
        }
        if !self.level.contains(cell) {
            return;
        }
        let reserved = self.level.initial_snake().contains(&cell);

        match tool {
            Tool::Erase => {
                if let Some(index) = trap {
                    self.level.traps.remove(index);
                } else if let Some(index) = point {
                    self.level.food.remove(index);
                    self.selected_point = None;
                } else if let Some(index) = patrol {
                    self.level.patrols.remove(index);
                } else {
                    if reserved {
                        self.notice =
                            "La salida y la puerta se mueven con su propia herramienta.".into();
                    }
                    return;
                }
            }
            Tool::Start => {
                let neck = cell.neighbor(Direction::Left);
                let body = [cell, neck, neck.neighbor(Direction::Left)];
                if body.into_iter().any(|tile| {
                    !self.level.contains(tile)
                        || self.level.traps.contains(&tile)
                        || self.level.food.iter().any(|food| food.cell == tile)
                        || self.level.in_patrol_lane(tile)
                }) {
                    self.notice = "La salida necesita dos casillas libres a su izquierda.".into();
                    return;
                }
                self.level.start = cell;
            }
            Tool::Point if point.is_some() => {
                self.selected_point = point;
                self.notice.clear();
                return;
            }
            _ if reserved || trap.is_some() || point.is_some() || patrol.is_some() => {
                self.notice = "Esa casilla ya está ocupada.".into();
                return;
            }
            Tool::Trap if self.level.door_entry() == Some(cell) => {
                self.notice = "La entrada de la puerta debe quedar libre.".into();
                return;
            }
            Tool::Trap => self.level.traps.push(cell),
            Tool::Door | Tool::Patrol => return,
            Tool::Point => {
                if let Some(index) = self
                    .selected_point
                    .filter(|_| is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift))
                {
                    self.level.food[index].cell = cell;
                } else {
                    self.selected_point = Some(self.level.food.len());
                    self.level.food.push(Food {
                        cell,
                        double: false,
                    });
                }
            }
        }
        self.changed();
    }

    fn place_door(&mut self, cell: Cell) {
        let outside = if self.level.contains(cell) {
            self.level.outside_from_edge(cell)
        } else {
            Some(cell)
        };
        let Some(door) = outside else {
            self.notice = "Coloca la puerta en el borde, no en el centro.".into();
            return;
        };
        let entry = Cell::new(
            door.x.clamp(0, self.level.width - 1),
            door.y.clamp(0, self.level.height - 1),
        );
        if !entry.is_adjacent(door)
            || self.level.traps.contains(&entry)
            || self.level.in_patrol_lane(entry)
        {
            self.notice = "La puerta necesita una entrada libre en el borde.".into();
            return;
        }
        self.level.door = door;
        self.changed();
    }

    fn place_patrol(&mut self, cell: Cell) {
        let Some(start) = self.patrol_start else {
            self.patrol_start = Some(cell);
            self.notice = "Marca el otro extremo en la misma fila o columna.".into();
            return;
        };
        if start == cell || (start.x != cell.x && start.y != cell.y) {
            self.notice =
                "La patrulla debe recorrer un tramo recto entre dos casillas distintas.".into();
            return;
        }
        let patrol = Patrol {
            start,
            end: cell,
            period: 2,
        };
        if patrol.cells().any(|tile| {
            self.level.traps.contains(&tile)
                || self.level.in_patrol_lane(tile)
                || self.level.food.iter().any(|food| food.cell == tile)
                || self.level.initial_snake().contains(&tile)
                || self.level.door_entry() == Some(tile)
        }) {
            self.notice = "Deja libre todo el recorrido de la patrulla.".into();
            return;
        }
        self.level.patrols.push(patrol);
        self.patrol_start = None;
        self.changed();
    }

    fn reorder(&mut self, delta: isize) {
        let Some(index) = self.selected_point else {
            self.notice = "Selecciona un punto de la cuadrícula para cambiar su orden.".into();
            return;
        };
        let Some(next) = index.checked_add_signed(delta) else {
            return;
        };
        if next < self.level.food.len() {
            self.level.food.swap(index, next);
            self.selected_point = Some(next);
            self.changed();
        }
    }

    fn changed(&mut self) {
        self.dirty = true;
        self.confirm = None;
        self.notice.clear();
    }

    fn save(&mut self) {
        self.confirm = None;
        match library::save(&self.level, self.origin.as_ref()) {
            Ok(source) => {
                self.notice = format!("Guardado en mapas/{}", source.label());
                self.origin = Some(source.clone());
                self.dirty = false;
                self.refresh_library();
                if let Some(index) = self.sources.iter().position(|entry| *entry == source) {
                    self.cursor = index;
                }
            }
            Err(error) => self.notice = format!("No se pudo guardar: {error}"),
        }
    }

    fn draw_board(&self, board: &Board, hovered: Option<Cell>) {
        board.draw_grid(&self.level);
        for &cell in &self.level.traps {
            board.draw_trap(cell);
        }
        for (index, cell) in self.level.initial_snake().into_iter().enumerate() {
            board.draw_segment(cell, (index == 0).then_some(Direction::Right));
        }
        board.draw_door(self.level.door);
        for &patrol in &self.level.patrols {
            board.draw_patrol(patrol, 0);
        }
        if let Some(start) = self.patrol_start {
            board.draw_patrol_marker(start);
        }
        for (index, food) in self.level.food.iter().enumerate() {
            let point = board.center(food.cell);
            let selected = Some(index) == self.selected_point;
            let radius = board.tile * 0.43;
            let color = if selected {
                GOLD
            } else if food.double {
                view::BONUS
            } else {
                BODY
            };
            draw_circle(point.x, point.y, radius, color);
            view::centered(
                &(index + 1).to_string(),
                point.x,
                point.y,
                (board.tile * 0.48) as u16,
                BACKGROUND,
            );
        }
        if let Some(cell) = hovered {
            let center = board.center(cell);
            let size = board.tile;
            draw_rectangle_lines(
                center.x - size / 2.0,
                center.y - size / 2.0,
                size,
                size,
                2.0,
                GREEN,
            );
        }
    }

    fn draw_status(&self, hovered: Option<Cell>) {
        let name = self
            .origin
            .as_ref()
            .map_or_else(|| "Mapa nuevo".into(), Source::label);
        let coords = hovered.map_or_else(String::new, |cell| {
            format!("   ·   ({}, {})", cell.x, cell.y)
        });
        let name: String = name.chars().take(40).collect();
        let dirty = if self.dirty {
            "   ·   Sin guardar"
        } else {
            ""
        };
        draw_text(format!("{name}{dirty}{coords}"), 44.0, 642.0, 21.0, TEXT);
        let hint = if !self.notice.is_empty() {
            &self.notice
        } else {
            match self.tool {
                Tool::Patrol => {
                    "Marca los dos extremos del recorrido · Clic derecho para borrar una patrulla"
                }
                Tool::Door => {
                    "Pulsa en el borde o una casilla justo por fuera para colocar la puerta"
                }
                _ => {
                    "Clic para editar · Clic derecho para borrar · Mayús + clic para mover el punto seleccionado"
                }
            }
        };
        let visible: String = hint.chars().take(96).collect();
        draw_text(
            &visible,
            44.0,
            684.0,
            19.0,
            if self.notice.is_empty() { MUTED } else { GOLD },
        );
    }
}
