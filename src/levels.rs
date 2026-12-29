//! Formato de mapas compartido por la campaña y el editor, sin depender de Macroquad.

use std::collections::{HashSet, VecDeque};
use std::fmt::Write;

use crate::grid::{Cell, Direction};

const CAMPAIGN: &[&str] = &[
    include_str!("../niveles/01.snake"),
    include_str!("../niveles/02.snake"),
    include_str!("../niveles/03.snake"),
    include_str!("../niveles/04.snake"),
    include_str!("../niveles/05.snake"),
    include_str!("../niveles/06.snake"),
    include_str!("../niveles/07.snake"),
    include_str!("../niveles/08.snake"),
    include_str!("../niveles/09.snake"),
    include_str!("../niveles/10.snake"),
];

pub const LEVEL_COUNT: usize = CAMPAIGN.len();
pub const MIN_WIDTH: i32 = 4;
pub const MIN_HEIGHT: i32 = 3;
pub const MAX_WIDTH: i32 = 24;
pub const MAX_HEIGHT: i32 = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Food {
    pub cell: Cell,
    pub double: bool,
}

impl Food {
    pub fn points(self) -> usize {
        if self.double { 2 } else { 1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patrol {
    pub start: Cell,
    pub end: Cell,
    /// Pasos de la serpiente entre dos movimientos del obstáculo.
    pub period: usize,
}

impl Patrol {
    pub fn cells(self) -> impl Iterator<Item = Cell> {
        (self.start.y.min(self.end.y)..=self.start.y.max(self.end.y)).flat_map(move |y| {
            (self.start.x.min(self.end.x)..=self.start.x.max(self.end.x))
                .map(move |x| Cell::new(x, y))
        })
    }

    pub fn position(self, tick: usize) -> Cell {
        // Un triángulo: 0, 1, …, distancia, …, 1; después vuelve a empezar.
        let distance =
            self.start.x.abs_diff(self.end.x) as usize + self.start.y.abs_diff(self.end.y) as usize;
        let phase = (tick / self.period) % (2 * distance);
        let offset = phase.min(2 * distance - phase) as i32;
        Cell::new(
            self.start.x + (self.end.x - self.start.x).signum() * offset,
            self.start.y + (self.end.y - self.start.y).signum() * offset,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    pub width: i32,
    pub height: i32,
    pub start: Cell,
    pub traps: Vec<Cell>,
    pub food: Vec<Food>,
    pub patrols: Vec<Patrol>,
    /// La puerta está una casilla fuera del tablero.
    pub door: Cell,
}

impl Level {
    pub fn campaign(index: usize) -> Self {
        Self::parse(CAMPAIGN[index])
            .unwrap_or_else(|error| panic!("Nivel de campaña {}: {error}", index + 1))
    }

    pub fn blank() -> Self {
        Self {
            width: 16,
            height: 12,
            start: Cell::new(2, 1),
            traps: Vec::new(),
            food: vec![Food {
                cell: Cell::new(7, 5),
                double: false,
            }],
            patrols: Vec::new(),
            door: Cell::new(16, 9),
        }
    }

    pub fn parse(source: &str) -> Result<Self, String> {
        let mut lines = source.trim().lines().map(str::trim);
        let rows: Vec<_> = lines.by_ref().take_while(|line| !line.is_empty()).collect();
        let width = rows.first().map_or(0, |row| row.len());
        let mut map = Self::blank();
        map.width = width as i32;
        map.height = rows.len() as i32;
        map.validate_size()?;
        map.food.clear();
        let mut start = None;
        let mut door = None;
        let mut lettered_food = Vec::new();

        for (y, row) in rows.iter().enumerate() {
            if row.len() != width {
                return Err(format!("La fila {} no tiene {width} casillas.", y + 1));
            }
            for (x, tile) in row.bytes().enumerate() {
                let cell = Cell::new(x as i32, y as i32);
                match tile {
                    b'.' => {}
                    b'#' => map.traps.push(cell),
                    b'S' if start.is_none() => start = Some(cell),
                    b'*' if door.is_none() => door = Some(cell),
                    b'a'..=b'z' => lettered_food.push((tile, cell)),
                    _ => return Err(format!("Símbolo no válido o repetido en ({x}, {y}).")),
                }
            }
        }

        map.start = start.ok_or("Falta la salida S.")?;
        let mut outside_door = None;

        for line in lines.filter(|line| !line.is_empty()) {
            let fields: Vec<_> = line.split_whitespace().collect();
            let invalid = || format!("Línea no válida: «{line}».");
            let point = |x: &str, y: &str| {
                Ok::<_, String>(Cell::new(
                    x.parse().map_err(|_| invalid())?,
                    y.parse().map_err(|_| invalid())?,
                ))
            };
            match fields.as_slice() {
                ["door", x, y] if outside_door.is_none() => outside_door = Some(point(x, y)?),
                ["patrol", x, y, end_x, end_y, period] => map.patrols.push(Patrol {
                    start: point(x, y)?,
                    end: point(end_x, end_y)?,
                    period: period.parse().map_err(|_| invalid())?,
                }),
                [x, y] | [x, y, "2"] => map.food.push(Food {
                    cell: point(x, y)?,
                    double: fields.len() == 3,
                }),
                _ => return Err(invalid()),
            }
        }

        map.door = match (outside_door, door) {
            (Some(cell), None) => cell,
            (None, Some(cell)) => map
                .reachable(cell)
                .into_iter()
                .find_map(|tile| map.outside_from_edge(tile))
                .ok_or("La antigua puerta no tiene salida hacia el borde.")?,
            _ => return Err("Indica una sola puerta (door x y o * en el formato antiguo).".into()),
        };

        // Importa también los mapas de la primera versión de la plantilla.
        if !lettered_food.is_empty() {
            if !map.food.is_empty() {
                return Err("Usa letras o una lista de coordenadas, no ambas.".into());
            }
            lettered_food.sort_unstable_by_key(|&(letter, _)| letter);
            for (index, (letter, cell)) in lettered_food.into_iter().enumerate() {
                if usize::from(letter - b'a') != index {
                    return Err("Las letras de los puntos deben ser consecutivas y únicas.".into());
                }
                map.food.push(Food {
                    cell,
                    double: false,
                });
            }
        }

        map.validate()?;
        Ok(map)
    }

    pub fn encode(&self) -> String {
        let mut source = String::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = Cell::new(x, y);
                source.push(if cell == self.start {
                    'S'
                } else if self.traps.contains(&cell) {
                    '#'
                } else {
                    '.'
                });
            }
            source.push('\n');
        }
        source.push('\n');
        writeln!(source, "door {} {}", self.door.x, self.door.y).unwrap();
        for food in &self.food {
            let suffix = if food.double { " 2" } else { "" };
            writeln!(source, "{} {}{suffix}", food.cell.x, food.cell.y).unwrap();
        }
        for patrol in &self.patrols {
            writeln!(
                source,
                "patrol {} {} {} {} {}",
                patrol.start.x, patrol.start.y, patrol.end.x, patrol.end.y, patrol.period
            )
            .unwrap();
        }
        source
    }

    pub fn goal(&self) -> usize {
        self.food.iter().map(|food| food.points()).sum()
    }

    pub fn door_entry(&self) -> Option<Cell> {
        let entry = Cell::new(
            self.door.x.clamp(0, self.width - 1),
            self.door.y.clamp(0, self.height - 1),
        );
        entry.is_adjacent(self.door).then_some(entry)
    }

    /// Al hacer clic en una casilla del borde, coloca la puerta hacia fuera.
    pub fn outside_from_edge(&self, cell: Cell) -> Option<Cell> {
        if !self.contains(cell) {
            return None;
        }
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
        .into_iter()
        .map(|direction| cell.neighbor(direction))
        .find(|&next| !self.contains(next))
    }

    pub fn in_patrol_lane(&self, cell: Cell) -> bool {
        self.patrols
            .iter()
            .any(|patrol| patrol.cells().any(|tile| tile == cell))
    }

    pub fn contains(&self, cell: Cell) -> bool {
        (0..self.width).contains(&cell.x) && (0..self.height).contains(&cell.y)
    }

    pub fn initial_snake(&self) -> [Cell; 3] {
        let neck = self.start.neighbor(Direction::Left);
        [self.start, neck, neck.neighbor(Direction::Left)]
    }

    fn validate_size(&self) -> Result<(), String> {
        if !(MIN_WIDTH..=MAX_WIDTH).contains(&self.width)
            || !(MIN_HEIGHT..=MAX_HEIGHT).contains(&self.height)
        {
            return Err(format!(
                "Tamaño admitido: {MIN_WIDTH}–{MAX_WIDTH} columnas y {MIN_HEIGHT}–{MAX_HEIGHT} filas."
            ));
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String> {
        self.validate_size()?;
        if self.food.is_empty() {
            return Err("Coloca al menos un punto.".into());
        }

        let entry = self
            .door_entry()
            .ok_or("La puerta debe quedar a una casilla del borde.")?;
        let mut occupied = HashSet::new();
        for cell in self
            .initial_snake()
            .into_iter()
            .chain(self.traps.iter().copied())
            .chain(self.food.iter().map(|food| food.cell))
        {
            if !self.contains(cell) || !occupied.insert(cell) {
                return Err(format!(
                    "Casilla fuera del mapa o repetida: ({}, {}).",
                    cell.x, cell.y
                ));
            }
        }

        for patrol in &self.patrols {
            if patrol.period == 0
                || !self.contains(patrol.start)
                || !self.contains(patrol.end)
                || patrol.start == patrol.end
                || (patrol.start.x != patrol.end.x && patrol.start.y != patrol.end.y)
            {
                return Err(
                    "Cada patrulla necesita un tramo recto y un intervalo positivo.".into(),
                );
            }
            if patrol
                .cells()
                .any(|cell| cell == entry || !occupied.insert(cell))
            {
                return Err(
                    "El recorrido de una patrulla pisa una pieza, otra patrulla o la entrada."
                        .into(),
                );
            }
        }

        let first_moves = [Direction::Right, Direction::Up, Direction::Down];
        if !first_moves
            .into_iter()
            .map(|dir| self.start.neighbor(dir))
            .any(|cell| {
                self.contains(cell)
                    && !self.traps.contains(&cell)
                    && self
                        .patrols
                        .iter()
                        .all(|patrol| patrol.position(0) != cell && patrol.position(1) != cell)
            })
        {
            return Err("La serpiente no tiene un primer movimiento libre.".into());
        }

        // La conectividad del terreno no garantiza una ruta con el cuerpo largo.
        let seen: HashSet<_> = self.reachable(self.start).into_iter().collect();
        if !seen.contains(&entry) || self.food.iter().any(|food| !seen.contains(&food.cell)) {
            return Err("Hay puntos o una puerta aislados por las trampas.".into());
        }
        Ok(())
    }

    pub fn bonus_tiles(&self) -> impl Iterator<Item = Cell> + '_ {
        self.reachable(self.start)
            .into_iter()
            .filter(|&cell| !self.in_patrol_lane(cell))
    }

    // Mantiene orden por distancia para trasladar una puerta antigua al borde más cercano.
    fn reachable(&self, from: Cell) -> Vec<Cell> {
        let mut found = Vec::new();
        let mut visited = HashSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(cell) = queue.pop_front() {
            found.push(cell);
            for direction in [
                Direction::Right,
                Direction::Left,
                Direction::Up,
                Direction::Down,
            ] {
                let next = cell.neighbor(direction);
                if self.contains(next) && !self.traps.contains(&next) && visited.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        found
    }

    /// Segundos por paso. El cuerpo largo aporta dificultad sin disparar la velocidad.
    pub fn step_seconds(index: usize) -> f32 {
        (0.25 - index as f32 * 0.006).max(0.18)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_lettered_food_is_loaded_and_saved_in_order() {
        let level = Level::parse("...b.\n..S..\n..a*.").unwrap();
        assert_eq!(
            level.food.iter().map(|food| food.cell).collect::<Vec<_>>(),
            [Cell::new(2, 2), Cell::new(3, 0)]
        );
        assert_eq!(level.door, Cell::new(3, 3));
        assert_eq!(Level::parse(&level.encode()).unwrap(), level);
    }

    #[test]
    fn an_isolated_target_is_rejected() {
        let error = Level::parse("....#..\n..S.#.*\n....#..\n\n3 2").unwrap_err();
        assert!(error.contains("aislados"));
    }
}
