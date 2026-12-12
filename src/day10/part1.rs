use std::collections::{HashMap, VecDeque};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Coordinates {
    x: usize,
    y: usize,
}

type Grid = Vec<Vec<char>>;

/// Separa o input em regiões (separadas por linha em branco).
fn parse_regions(input: &str) -> Vec<Grid> {
    let mut regions: Vec<Grid> = Vec::new();
    let mut current: Grid = Vec::new();

    for line in input.lines().map(|l| l.trim()) {
        if line.is_empty() {
            if !current.is_empty() {
                regions.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line.chars().collect());
        }
    }
    if !current.is_empty() {
        regions.push(current);
    }

    regions
}

/// Acha onde estão os robôs ('@') e os abrigos ('S').
fn find_robots_and_shelters(grid: &Grid) -> (Vec<Coordinates>, Vec<Coordinates>) {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (y, line) in grid.iter().enumerate() {
        for (x, &tile) in line.iter().enumerate() {
            match tile {
                '@' => robots.push(Coordinates { x, y }),
                'S' => shelters.push(Coordinates { x, y }),
                _ => {}
            }
        }
    }

    (robots, shelters)
}

/// BFS: quantos passos, no mínimo, de `start` até cada abrigo.
/// `None` quer dizer que o abrigo é inalcançável.
fn steps_to_each_shelter(
    grid: &Grid,
    start: Coordinates,
    shelters: &[Coordinates],
) -> Vec<Option<u32>> {
    let mut steps: Vec<Vec<Option<u32>>> = grid.iter().map(|line| vec![None; line.len()]).collect();
    let mut queue = VecDeque::new();

    steps[start.y][start.x] = Some(0);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let current_steps = steps[current.y][current.x].unwrap();

        for (delta_x, delta_y) in [(0_i32, 1_i32), (0, -1), (-1, 0), (1, 0)] {
            let next_x = current.x as i32 + delta_x;
            let next_y = current.y as i32 + delta_y;
            if next_x < 0 || next_y < 0 {
                continue;
            }
            let (next_x, next_y) = (next_x as usize, next_y as usize);

            let Some(&tile) = grid.get(next_y).and_then(|line| line.get(next_x)) else {
                continue; // fora da grade
            };

            if tile == '#' || steps[next_y][next_x].is_some() {
                continue; // cristal, ou já visitado
            }

            steps[next_y][next_x] = Some(current_steps + 1);
            queue.push_back(Coordinates { x: next_x, y: next_y });
        }
    }

    shelters.iter().map(|shelter| steps[shelter.y][shelter.x]).collect()
}

/// A RECURSÃO: o robô `robot` tenta cada abrigo que ainda não foi pego.
/// Para cada tentativa, resolve o resto dos robôs (chamando a si mesma)
/// e guarda a de menor custo total.
///
/// `used_shelters` é uma "lista de presença" em bits: bit 3 ligado = abrigo 3 já foi pego.
/// `memo` lembra respostas já calculadas, pra não refazer o mesmo caso.
fn cheapest_assignment(
    robot: usize,
    used_shelters: u64,
    steps: &[Vec<Option<u32>>],
    memo: &mut HashMap<u64, Option<u32>>,
) -> Option<u32> {
    if robot == steps.len() {
        return Some(0); // todos os robôs já têm abrigo
    }
    if let Some(&already_known) = memo.get(&used_shelters) {
        return already_known;
    }

    let mut best: Option<u32> = None;

    for shelter in 0..steps[robot].len() {
        if used_shelters & (1 << shelter) != 0 {
            continue; // esse abrigo já é de outro robô
        }
        let Some(cost) = steps[robot][shelter] else {
            continue; // esse robô não chega nesse abrigo
        };

        if let Some(rest) = cheapest_assignment(robot + 1, used_shelters | (1 << shelter), steps, memo) {
            let total = cost + rest;
            best = Some(best.map_or(total, |current_best| current_best.min(total)));
        }
    }

    memo.insert(used_shelters, best);
    best
}

fn solve_region(grid: &Grid) -> u32 {
    let (robots, shelters) = find_robots_and_shelters(grid);

    assert!(shelters.len() <= 64, "mais de 64 abrigos numa região");
    assert!(robots.len() <= shelters.len(), "mais robôs do que abrigos");

    let steps: Vec<Vec<Option<u32>>> = robots
        .iter()
        .map(|&robot| steps_to_each_shelter(grid, robot, &shelters))
        .collect();

    cheapest_assignment(0, 0, &steps, &mut HashMap::new())
        .expect("algum robô não consegue chegar a um abrigo")
}

pub fn solve(input: &str) -> u128 {
    parse_regions(input)
        .iter()
        .map(|region| solve_region(region) as u128)
        .product()
}

pub fn solve_regions(input: &str) -> Vec<u32> {
    parse_regions(input).iter().map(solve_region).collect()
}