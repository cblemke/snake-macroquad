use super::*;

// Una ruta testigo por mapa. R/D/L/U son pasos unitarios; un grupo termina
// justo al recoger un punto o cruzar la puerta. Se ejecutan las reglas reales.
#[test]
fn every_campaign_level_has_a_solution_with_the_full_snake() {
    use crate::levels::LEVEL_COUNT;
    let solutions: Vec<_> = include_str!("rutas.txt").lines().collect();
    assert_eq!(solutions.len(), LEVEL_COUNT);
    let mut previous_area = i32::MAX;
    let mut previous_goal = 0;

    for (index, solution) in solutions.iter().enumerate() {
        let map = Level::campaign(index);
        assert_eq!(Level::parse(&map.encode()).unwrap(), map);
        let mut game = Game::new(map);
        assert_eq!(game.snake().len(), 3);
        assert_eq!(game.score(), 0);
        assert!(!game.door_open());

        let area = game.level().width * game.level().height;
        assert!(
            area < previous_area,
            "El nivel {} no se ha reducido",
            index + 1
        );
        previous_area = area;
        assert_eq!(game.level().traps.is_empty(), index < 4);
        assert_eq!(game.level().patrols.is_empty(), index < 6);

        let goal = game.level().food.len();
        assert!(goal > previous_goal);
        previous_goal = goal;
        for (stage, path) in solution.split_whitespace().enumerate() {
            for (step, key) in path.bytes().enumerate() {
                let direction = match key {
                    b'R' => Direction::Right,
                    b'D' => Direction::Down,
                    b'L' => Direction::Left,
                    b'U' => Direction::Up,
                    _ => panic!("Dirección de prueba desconocida"),
                };
                game.queue_turn(direction);

                let expected = if step + 1 < path.len() {
                    Step::Moved
                } else if stage < goal {
                    Step::Ate
                } else {
                    Step::Cleared
                };
                let actual = game.step();
                // Si la ruta de salida pasa por un bonus, se puede recoger sin cerrarla.
                if stage == goal && expected == Step::Moved && actual == Step::Ate {
                    continue;
                }
                assert_eq!(
                    actual,
                    expected,
                    "Nivel {}, tramo {}, paso {}",
                    index + 1,
                    stage + 1,
                    step + 1
                );
            }
            if stage < goal {
                assert_eq!(game.snake().len(), 4 + stage);
                let expected_score: usize = game.level().food[..=stage]
                    .iter()
                    .map(|food| food.points())
                    .sum();
                assert_eq!(game.score(), expected_score);
                assert_eq!(game.door_open(), stage + 1 == goal);
            }
        }
        assert_eq!(solution.split_whitespace().count(), goal + 1);
    }
}

#[test]
fn only_one_turn_is_accepted_per_step() {
    let mut game = Game::new(Level::blank());
    game.queue_turn(Direction::Left); // Giro de 180°: se ignora.
    game.queue_turn(Direction::Down);
    game.queue_turn(Direction::Left); // Segundo giro: se ignora hasta el siguiente paso.
    assert_eq!(game.step(), Step::Moved);
    assert_eq!(game.snake()[0], Cell::new(2, 2));
}

#[test]
fn entering_the_tail_only_works_when_it_moves() {
    let mut game = Game::new(Level::blank());
    game.snake = VecDeque::from([
        Cell::new(2, 1),
        Cell::new(1, 1),
        Cell::new(1, 2),
        Cell::new(2, 2),
    ]);
    game.level.food[0].cell = Cell::new(2, 2);
    game.queue_turn(Direction::Down);
    assert_eq!(game.step(), Step::Crashed);

    game.level.food[0].cell = Cell::new(4, 4);
    game.queue_turn(Direction::Down);
    assert_eq!(game.step(), Step::Moved);
    assert_eq!(game.snake()[0], Cell::new(2, 2));
}

#[test]
fn a_double_scores_two_and_bonus_food_keeps_the_exit_open() {
    let level = Level::parse("......\n..S...\n......\n......\n\ndoor 6 1\n3 1 2").unwrap();
    let mut game = Game::new(level);
    assert_eq!(game.step(), Step::Ate);
    assert_eq!(game.score(), 2);
    assert_eq!(game.snake().len(), 4);
    assert!(game.door_open());
    assert!(
        game.food()
            .is_some_and(|food| !game.snake().contains(&food.cell))
    );

    game.bonus_food = Some(Food {
        cell: Cell::new(4, 1),
        double: false,
    });
    game.bonus_tiles = (0..5).map(|x| Cell::new(x, 0)).collect();
    assert_eq!(game.step(), Step::Ate);
    assert_eq!(game.score(), 3);
    assert_eq!(game.snake().len(), 4);
    assert!(game.door_open());
    assert!(game.food().is_some());
}

#[test]
fn the_only_safe_step_outside_is_through_the_open_door() {
    let mut game = Game::new(Level::blank());
    let last = game.level.width - 1;
    game.snake = VecDeque::from([
        Cell::new(last, 9),
        Cell::new(last - 1, 9),
        Cell::new(last - 2, 9),
    ]);
    assert_eq!(game.step(), Step::Crashed);
    game.eaten = game.level.food.len();
    assert_eq!(game.step(), Step::Cleared);
    for cell in &mut game.snake {
        cell.y = 8;
    }
    assert_eq!(game.step(), Step::Crashed);
}

#[test]
fn moving_obstacles_can_hit_the_body_and_reverse_at_the_endpoint() {
    use crate::levels::Patrol;
    let mut level = Level::blank();
    let patrol = Patrol {
        start: Cell::new(7, 4),
        end: Cell::new(8, 4),
        period: 1,
    };
    level.patrols.push(patrol);
    let mut game = Game::new(level);
    game.snake = VecDeque::from([Cell::new(8, 3), Cell::new(8, 4), Cell::new(8, 5)]);
    game.direction = Direction::Up;
    assert_eq!(patrol.position(0), patrol.start);
    assert_eq!(patrol.position(1), patrol.end);
    assert_eq!(patrol.position(2), patrol.start);
    assert_eq!(game.step(), Step::Crashed);
    game.restart_level();
    assert_eq!(game.tick(), 0);
}
