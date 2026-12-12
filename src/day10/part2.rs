use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

// Se dois robôs estão em fila (um atrás do outro) e os dois conseguem andar,
// o de trás pode ocupar a casa que o da frente acabou de deixar?
//   true  = sim (todos se movem ao mesmo tempo)
//   false = não (só entra em casa que estava livre ANTES da instrução)
const ROBOTS_CAN_FOLLOW_EACH_OTHER: bool = true;

// as 4 instruções: (delta_x, delta_y)
const DIRECTIONS: [(i32, i32); 4] = [(0, 1), (0, -1), (-1, 0), (1, 0)];

type Grid = Vec<Vec<char>>;

/// O mapa já "traduzido" pra números: cada casa vira um número (linha * largura + coluna),
/// e a gente prepara de antemão pra onde se vai a partir de cada casa.
struct Board {
    /// next_cell[direção][casa] = casa onde se chega andando nessa direção (None = parede)
    next_cell: Vec<Vec<Option<usize>>>,
    is_shelter: Vec<bool>,
    robots: Vec<usize>,
}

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

fn build_board(grid: &Grid) -> Board {
    let width = grid.iter().map(|line| line.len()).max().unwrap();
    let height = grid.len();

    let tile_at = |x: i32, y: i32| -> Option<char> {
        if x < 0 || y < 0 {
            return None;
        }
        grid.get(y as usize).and_then(|line| line.get(x as usize)).copied()
    };

    let mut next_cell = vec![vec![None; width * height]; 4];
    let mut is_shelter = vec![false; width * height];
    let mut robots = Vec::new();

    for y in 0..height {
        for x in 0..width {
            let cell = y * width + x;
            let tile = tile_at(x as i32, y as i32);

            if tile == Some('S') {
                is_shelter[cell] = true;
            }
            if tile == Some('@') {
                robots.push(cell);
            }
            if matches!(tile, None | Some('#')) {
                continue; // não dá pra sair de uma parede
            }

            for (direction, (delta_x, delta_y)) in DIRECTIONS.iter().enumerate() {
                let (next_x, next_y) = (x as i32 + delta_x, y as i32 + delta_y);
                if !matches!(tile_at(next_x, next_y), None | Some('#')) {
                    next_cell[direction][cell] = Some(next_y as usize * width + next_x as usize);
                }
            }
        }
    }

    Board { next_cell, is_shelter, robots }
}

/// Para cada casa: quantos passos até o abrigo MAIS PRÓXIMO (BFS partindo dos abrigos).
/// Serve de estimativa: nenhuma sequência de instruções pode ser menor que
/// a distância do robô mais longe, porque cada instrução move um robô no máximo 1 casa.
fn distance_to_nearest_shelter(board: &Board) -> Vec<u32> {
    let mut distance = vec![u32::MAX; board.is_shelter.len()];
    let mut queue = VecDeque::new();

    for (cell, &shelter) in board.is_shelter.iter().enumerate() {
        if shelter {
            distance[cell] = 0;
            queue.push_back(cell);
        }
    }

    while let Some(cell) = queue.pop_front() {
        for direction in 0..4 {
            // andar é reversível, então "de onde posso chegar aqui" = "pra onde posso ir daqui"
            if let Some(next) = board.next_cell[direction][cell] {
                if distance[next] == u32::MAX {
                    distance[next] = distance[cell] + 1;
                    queue.push_back(next);
                }
            }
        }
    }

    distance
}

/// Manda UMA instrução pra TODOS os robôs e devolve onde cada um fica.
fn move_all(board: &Board, positions: &[usize], direction: usize) -> Vec<usize> {
    // pra onde cada robô iria (None = bate na parede)
    let targets: Vec<Option<usize>> = positions
        .iter()
        .map(|&position| board.next_cell[direction][position])
        .collect();

    // começa assumindo que todo robô que não bate na parede anda...
    let mut moves: Vec<bool> = targets.iter().map(|target| target.is_some()).collect();

    // ...e tira quem esbarraria em outro robô. Repete porque, quando um robô
    // desiste de andar, o que estava atrás dele também pode ter que desistir.
    loop {
        let mut changed = false;

        for me in 0..positions.len() {
            if !moves[me] {
                continue;
            }
            let my_target = targets[me].unwrap();

            let blocked = positions.iter().enumerate().any(|(other, &other_position)| {
                other != me
                    && other_position == my_target
                    && (!ROBOTS_CAN_FOLLOW_EACH_OTHER || !moves[other])
            });

            if blocked {
                moves[me] = false;
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    positions
        .iter()
        .enumerate()
        .map(|(me, &position)| if moves[me] { targets[me].unwrap() } else { position })
        .collect()
}

/// A*: igual à BFS (um estado é "onde está cada robô"), mas em vez de olhar
/// os estados na ordem em que apareceram, olha primeiro o mais promissor:
///   prioridade = instruções já usadas + estimativa do que falta.
fn fewest_instructions(grid: &Grid) -> Option<u32> {
    let board = build_board(grid);
    let remaining = distance_to_nearest_shelter(&board);

    let estimate = |positions: &[usize]| -> u32 {
        positions.iter().map(|&position| remaining[position]).max().unwrap_or(0)
    };

    let mut start = board.robots.clone();
    start.sort(); // os robôs são intercambiáveis: ordenar evita estados repetidos

    let mut best_cost: HashMap<Vec<usize>, u32> = HashMap::new();
    let mut heap = BinaryHeap::new();

    best_cost.insert(start.clone(), 0);
    heap.push(Reverse((estimate(&start), 0_u32, start)));

    while let Some(Reverse((_, cost, positions))) = heap.pop() {
        if best_cost.get(&positions).is_some_and(|&known| known < cost) {
            continue; // já achamos um jeito melhor de chegar nesse estado
        }

        if positions.iter().all(|&position| board.is_shelter[position]) {
            return Some(cost);
        }

        for direction in 0..4 {
            let mut next = move_all(&board, &positions, direction);
            next.sort();

            let next_cost = cost + 1;
            if best_cost.get(&next).map_or(true, |&known| next_cost < known) {
                best_cost.insert(next.clone(), next_cost);
                heap.push(Reverse((next_cost + estimate(&next), next_cost, next)));
            }
        }
    }

    None
}

pub fn solve_regions(input: &str) -> Vec<u32> {
    parse_regions(input)
        .iter()
        .map(|region| fewest_instructions(region).expect("os robôs não conseguem chegar todos aos abrigos"))
        .collect()
}

pub fn solve(input: &str) -> u128 {
    solve_regions(input).iter().map(|&n| n as u128).product()
}