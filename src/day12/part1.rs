use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

type Grid = Vec<Vec<char>>;

struct Room {
    recursive: Grid, // desenho de letras (o molde)
    mundane: Grid,   // desenho de # e . (a sala de verdade)
}

/// Lê o texto e devolve um dicionário: letra da sala -> seus dois desenhos.
fn parse_rooms(input: &str) -> HashMap<char, Room> {
    let mut rooms = HashMap::new();
    let mut current_name: Option<char> = None;
    let mut current_lines: Vec<&str> = Vec::new();

    // guarda a sala que estava sendo lida (se houver) no dicionário
    fn save(rooms: &mut HashMap<char, Room>, name: Option<char>, lines: &[&str]) {
        if let Some(name) = name {
            let half = lines.len() / 2; // metade de cima = recursivo, metade de baixo = mundano
            let to_grid = |part: &[&str]| -> Grid { part.iter().map(|l| l.chars().collect()).collect() };
            rooms.insert(
                name,
                Room {
                    recursive: to_grid(&lines[..half]),
                    mundane: to_grid(&lines[half..]),
                },
            );
        }
    }

    for line in input.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        if line.starts_with("Room") {
            save(&mut rooms, current_name, &current_lines);
            current_name = line.chars().nth(6); // Room "T":  -> a letra fica na posição 6
            current_lines.clear();
        } else {
            current_lines.push(line);
        }
    }
    save(&mut rooms, current_name, &current_lines);

    rooms
}

/// Troca cada letra pelo desenho RECURSIVO inteiro daquela sala.
fn expand(map: &Grid, rooms: &HashMap<char, Room>) -> Grid {
    let room_size = rooms.values().next().unwrap().recursive.len();
    let mut new_map: Grid = vec![vec![' '; map.len() * room_size]; map.len() * room_size];

    for (row, line) in map.iter().enumerate() {
        for (col, letter) in line.iter().enumerate() {
            let room = &rooms[letter];
            for inner_row in 0..room_size {
                for inner_col in 0..room_size {
                    new_map[row * room_size + inner_row][col * room_size + inner_col] =
                        room.recursive[inner_row][inner_col];
                }
            }
        }
    }
    new_map
}

/// Troca cada letra pelo desenho MUNDANO (# e .), é o passo final.
fn deploy(map: &Grid, rooms: &HashMap<char, Room>) -> Grid {
    let room_size = rooms.values().next().unwrap().mundane.len();
    let mut new_map: Grid = vec![vec![' '; map.len() * room_size]; map.len() * room_size];

    for (row, line) in map.iter().enumerate() {
        for (col, letter) in line.iter().enumerate() {
            let room = &rooms[letter];
            for inner_row in 0..room_size {
                for inner_col in 0..room_size {
                    new_map[row * room_size + inner_row][col * room_size + inner_col] =
                        room.mundane[inner_row][inner_col];
                }
            }
        }
    }
    new_map
}

/// BFS que começa em TODOS os chãos da coluna da esquerda ao mesmo tempo
/// e para quando chega em qualquer chão da coluna da direita.
fn shortest_path(map: &Grid) -> Option<usize> {
    let size = map.len();
    let mut distance: Vec<Vec<Option<usize>>> = vec![vec![None; size]; size];
    let mut queue = VecDeque::new();

    for row in 0..size {
        if map[row][0] == '.' {
            distance[row][0] = Some(0);
            queue.push_back((row, 0));
        }
    }

    while let Some((row, col)) = queue.pop_front() {
        let steps = distance[row][col].unwrap();

        if col == size - 1 {
            return Some(steps); // primeiro a chegar na direita = o mais curto
        }

        let neighbors = [
            (row.wrapping_sub(1), col),
            (row + 1, col),
            (row, col.wrapping_sub(1)),
            (row, col + 1),
        ];
        for (next_row, next_col) in neighbors {
            if next_row < size && next_col < size && map[next_row][next_col] == '.' && distance[next_row][next_col].is_none() {
                distance[next_row][next_col] = Some(steps + 1);
                queue.push_back((next_row, next_col));
            }
        }
    }
    None
}

/// Versão força bruta: só aguenta poucas expansões (0 ou 1, talvez 2).
pub fn solve(input: &str, expansions: usize) -> Option<usize> {
    let rooms = parse_rooms(input);

    let mut map = rooms[&'T'].recursive.clone(); // começa com o molde da sala T
    for _ in 0..expansions {
        map = expand(&map, &rooms);
    }
    let final_map = deploy(&map, &rooms);

    shortest_path(&final_map)
}

// ======================= VERSÃO ESPERTA =======================

// as 4 portas de uma sala (ou de um bloco de salas)
const UP: usize = 0;
const DOWN: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

/// "Caixa-preta": distância entre cada par das 4 portas do meio.
/// None = não dá pra ir de uma porta à outra por dentro.
type Gadget = [[Option<u64>; 4]; 4];

/// Onde fica a porta do meio de cada lado numa grade size×size.
fn door_cell(size: usize, door: usize) -> (usize, usize) {
    let middle = size / 2;
    match door {
        UP => (0, middle),
        DOWN => (size - 1, middle),
        LEFT => (middle, 0),
        _ => (middle, size - 1),
    }
}

/// Nível 0: a sala mundana. BFS dentro dela saindo de cada porta.
fn room_gadget(mundane: &Grid) -> Gadget {
    let size = mundane.len();
    let mut gadget: Gadget = [[None; 4]; 4];

    for from in 0..4 {
        let (start_row, start_col) = door_cell(size, from);
        let mut distance = vec![vec![None; size]; size];
        let mut queue = VecDeque::new();
        distance[start_row][start_col] = Some(0u64);
        queue.push_back((start_row, start_col));

        while let Some((row, col)) = queue.pop_front() {
            let steps = distance[row][col].unwrap();
            let neighbors = [
                (row.wrapping_sub(1), col),
                (row + 1, col),
                (row, col.wrapping_sub(1)),
                (row, col + 1),
            ];
            for (next_row, next_col) in neighbors {
                if next_row < size && next_col < size && mundane[next_row][next_col] == '.' && distance[next_row][next_col].is_none() {
                    distance[next_row][next_col] = Some(steps + 1);
                    queue.push_back((next_row, next_col));
                }
            }
        }

        for to in 0..4 {
            let (row, col) = door_cell(size, to);
            gadget[from][to] = distance[row][col];
        }
    }
    gadget
}

/// Um "ponto" dentro de um bloco: (linha do sub-bloco, coluna do sub-bloco, porta)
type Node = (usize, usize, usize);

/// Dijkstra dentro de um bloco: o bloco é uma grade de sub-blocos (caixas-pretas)
/// do nível de baixo. Anda por dentro de um sub-bloco usando a tabela dele,
/// e atravessa pra o vizinho pela porta com custo 1.
fn distances_inside_block(template: &Grid, gadgets_below: &HashMap<char, Gadget>, start: Node) -> HashMap<Node, u64> {
    let size = template.len();
    let mut distance: HashMap<Node, u64> = HashMap::new();
    let mut heap = BinaryHeap::new();
    distance.insert(start, 0);
    heap.push(Reverse((0u64, start)));

    while let Some(Reverse((steps, node))) = heap.pop() {
        if distance[&node] < steps {
            continue; // já achamos um caminho melhor pra esse ponto
        }
        let (row, col, door) = node;
        let gadget = &gadgets_below[&template[row][col]];

        let mut next_moves: Vec<(Node, u64)> = Vec::new();

        // andar por DENTRO do sub-bloco até outra porta dele
        for other_door in 0..4 {
            if let Some(cost) = gadget[door][other_door] {
                next_moves.push(((row, col, other_door), cost));
            }
        }

        // atravessar a porta pro sub-bloco vizinho (1 passo)
        match door {
            UP if row > 0 => next_moves.push(((row - 1, col, DOWN), 1)),
            DOWN if row + 1 < size => next_moves.push(((row + 1, col, UP), 1)),
            LEFT if col > 0 => next_moves.push(((row, col - 1, RIGHT), 1)),
            RIGHT if col + 1 < size => next_moves.push(((row, col + 1, LEFT), 1)),
            _ => {}
        }

        for (next, cost) in next_moves {
            let new_steps = steps + cost;
            if distance.get(&next).map_or(true, |&old| new_steps < old) {
                distance.insert(next, new_steps);
                heap.push(Reverse((new_steps, next)));
            }
        }
    }
    distance
}

/// As portas na BORDA de fora do bloco: (sub-bloco, porta virada pra fora).
/// O índice `position` vai de 0 a size-1 ao longo do lado.
fn outer_door(size: usize, side: usize, position: usize) -> Node {
    match side {
        UP => (0, position, UP),
        DOWN => (size - 1, position, DOWN),
        LEFT => (position, 0, LEFT),
        _ => (position, size - 1, RIGHT),
    }
}

/// Monta a caixa-preta de um bloco a partir das caixas-pretas do nível de baixo.
fn block_gadget(letter: char, rooms: &HashMap<char, Room>, gadgets_below: &HashMap<char, Gadget>) -> Gadget {
    let template = &rooms[&letter].recursive;
    let size = template.len();
    let middle = size / 2;

    // Conferência: a ideia só vale se, na borda do bloco, SÓ as portas do meio
    // levam a algum lugar. Se uma porta fora do meio se ligar a outra porta da
    // borda, a caixa-preta de 4 portas não basta e o programa avisa.
    for side in 0..4 {
        for position in 0..size {
            if position == middle {
                continue;
            }
            let reached = distances_inside_block(template, gadgets_below, outer_door(size, side, position));
            for other_side in 0..4 {
                for other_position in 0..size {
                    let other = outer_door(size, other_side, other_position);
                    if other != outer_door(size, side, position) && reached.contains_key(&other) {
                        panic!("sala {letter}: uma porta fora do meio da borda se liga a outra porta, a ideia das 4 portas não vale aqui");
                    }
                }
            }
        }
    }

    let mut gadget: Gadget = [[None; 4]; 4];
    for from in 0..4 {
        let reached = distances_inside_block(template, gadgets_below, outer_door(size, from, middle));
        for to in 0..4 {
            gadget[from][to] = reached.get(&outer_door(size, to, middle)).copied();
        }
    }
    gadget
}

/// Versão esperta: aguenta as 8 expansões.
pub fn solve_smart(input: &str, expansions: usize) -> Option<u64> {
    let rooms = parse_rooms(input);

    // nível 0: cada sala mundana vira uma caixa-preta de 4 portas
    let mut gadgets: HashMap<char, Gadget> = rooms
        .iter()
        .map(|(&letter, room)| (letter, room_gadget(&room.mundane)))
        .collect();

    // cada nível monta as caixas-pretas usando as do nível de baixo (memoização)
    for _level in 1..=expansions + 1 {
        gadgets = rooms
            .keys()
            .map(|&letter| (letter, block_gadget(letter, &rooms, &gadgets)))
            .collect();
    }

    // o mapa inteiro é a sala T no nível mais alto: da porta da esquerda à da direita
    gadgets[&'T'][LEFT][RIGHT]
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[test]
    fn example_without_expansions() {
        assert_eq!(solve(EXAMPLE, 0), Some(40));
    }

    #[test]
    fn smart_matches_brute_force() {
        for expansions in 0..=2 {
            assert_eq!(solve_smart(EXAMPLE, expansions), solve(EXAMPLE, expansions).map(|steps| steps as u64));
        }
    }

    #[test]
    fn smart_example_eight_expansions() {
        assert_eq!(solve_smart(EXAMPLE, 8), Some(19472200));
    }

    #[test]
    fn map_sizes_match_the_statement() {
        let rooms = parse_rooms(EXAMPLE);
        let start = rooms[&'T'].recursive.clone();
        assert_eq!(start.len(), 5);
        assert_eq!(expand(&start, &rooms).len(), 25);
        assert_eq!(deploy(&start, &rooms).len(), 25);
        assert_eq!(deploy(&expand(&start, &rooms), &rooms).len(), 125);
    }
}