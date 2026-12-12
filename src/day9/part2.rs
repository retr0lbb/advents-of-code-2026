use std::collections::HashMap;

// Cada direção é um bit; cada traço é a combinação de duas direções.
const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

// (linha, coluna, bit dessa direção, bit da direção oposta)
const DIRECTIONS: [(i32, i32, u8, u8); 4] = [
    (-1, 0, UP, DOWN),
    (1, 0, DOWN, UP),
    (0, -1, LEFT, RIGHT),
    (0, 1, RIGHT, LEFT),
];

// os 6 traços possíveis, como pares de direções
const ALL_SHAPES: [u8; 6] = [
    UP | DOWN,
    LEFT | RIGHT,
    DOWN | RIGHT,
    DOWN | LEFT,
    UP | RIGHT,
    UP | LEFT,
];

type Grid = Vec<Vec<char>>;

fn openings(tile: char) -> u8 {
    match tile {
        '|' => UP | DOWN,
        '-' => LEFT | RIGHT,
        'F' => DOWN | RIGHT,
        '7' => DOWN | LEFT,
        'L' => UP | RIGHT,
        'J' => UP | LEFT,
        _ => 0,
    }
}

fn tile_from_openings(mask: u8) -> char {
    match mask {
        m if m == UP | DOWN => '|',
        m if m == LEFT | RIGHT => '-',
        m if m == DOWN | RIGHT => 'F',
        m if m == DOWN | LEFT => '7',
        m if m == UP | RIGHT => 'L',
        m if m == UP | LEFT => 'J',
        _ => '.',
    }
}

fn base_print_time(tile: char) -> u64 {
    match tile {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

/// Mesma função da parte 1: o que um '.' é OBRIGADO a ligar (`must`)
/// e o que ele PODE ligar (`can`).
fn must_and_can(grid: &[Vec<char>], row: usize, col: usize) -> (u8, u8) {
    let (mut must, mut can) = (0u8, 0u8);

    for (delta_row, delta_col, bit, opposite_bit) in DIRECTIONS {
        let neighbor_row = row as i32 + delta_row;
        let neighbor_col = col as i32 + delta_col;

        if neighbor_row < 0
            || neighbor_col < 0
            || neighbor_row as usize >= grid.len()
            || neighbor_col as usize >= grid[0].len()
        {
            continue;
        }

        match grid[neighbor_row as usize][neighbor_col as usize] {
            '#' => {}
            '.' => can |= bit,
            neighbor => {
                if openings(neighbor) & opposite_bit != 0 {
                    must |= bit;
                    can |= bit;
                }
            }
        }
    }

    (must, can)
}

/// Cada '.' que já tem UMA cadeia de traços chegando nele é uma "ponta".
/// Devolve, para cada ponta, a outra ponta da mesma cadeia e o tamanho da cadeia.
fn chain_ends(grid: &Grid) -> HashMap<(usize, usize), ((usize, usize), usize)> {
    let mut ends = HashMap::new();

    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if grid[row][col] != '.' || ends.contains_key(&(row, col)) {
                continue;
            }
            let (must, _) = must_and_can(grid, row, col);
            if must.count_ones() != 1 {
                continue;
            }

            // entra na cadeia pelo lado obrigatório e anda até achar um '.'
            let &(delta_row, delta_col, _, opposite) =
                DIRECTIONS.iter().find(|d| d.2 == must).unwrap();
            let mut tile_row = (row as i32 + delta_row) as usize;
            let mut tile_col = (col as i32 + delta_col) as usize;
            let mut came_from = opposite;
            let mut length = 0;

            loop {
                length += 1;
                let exit = openings(grid[tile_row][tile_col]) & !came_from;
                let &(delta_row, delta_col, _, opposite) =
                    DIRECTIONS.iter().find(|d| d.2 == exit).unwrap();

                let next_row = tile_row as i32 + delta_row;
                let next_col = tile_col as i32 + delta_col;
                if next_row < 0 || next_col < 0 || next_row as usize >= grid.len() || next_col as usize >= grid[0].len() {
                    break;
                }
                let (next_row, next_col) = (next_row as usize, next_col as usize);

                if grid[next_row][next_col] == '.' {
                    ends.insert((row, col), ((next_row, next_col), length));
                    ends.insert((next_row, next_col), ((row, col), length));
                    break;
                }
                if grid[next_row][next_col] == '#' {
                    break;
                }
                tile_row = next_row;
                tile_col = next_col;
                came_from = opposite;
            }
        }
    }

    ends
}

/// `must_and_can` + a regra nova: uma ponta NÃO pode se ligar à outra ponta
/// da própria cadeia (fecharia um anel antes da hora), a não ser que seja o último fecho.
fn analyze(
    grid: &Grid,
    row: usize,
    col: usize,
    ends: &HashMap<(usize, usize), ((usize, usize), usize)>,
    total_cells: usize,
) -> (u8, u8) {
    let (must, mut can) = must_and_can(grid, row, col);

    if let Some(&((other_row, other_col), chain_length)) = ends.get(&(row, col)) {
        if grid[other_row][other_col] == '.' && chain_length + 2 != total_cells {
            for (delta_row, delta_col, bit, _) in DIRECTIONS {
                if (row as i32 + delta_row, col as i32 + delta_col) == (other_row as i32, other_col as i32) {
                    can &= !bit; // não pode ligar naquela direção
                }
            }
        }
    }

    (must, can)
}

/// As deduções da parte 1, em loop até não dar mais. A novidade:
/// devolve `false` se descobrir que esse caminho é IMPOSSÍVEL
/// (um '.' que obrigatoriamente liga mais de 2 lados, ou que não consegue ligar 2).
fn propagate(grid: &mut Grid, total_cells: usize) -> bool {
    loop {
        let mut changed = false;
        let ends = chain_ends(grid);

        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                if grid[row][col] != '.' {
                    continue;
                }

                let (must, can) = analyze(grid, row, col, &ends, total_cells);

                if must.count_ones() > 2 || can.count_ones() < 2 {
                    return false; // absurdo: esse chute não funciona
                }

                let chosen = if must.count_ones() == 2 {
                    Some(must)
                } else if can.count_ones() == 2 {
                    Some(can)
                } else {
                    None
                };

                if let Some(mask) = chosen {
                    grid[row][col] = tile_from_openings(mask);
                    changed = true;
                }
            }
        }

        if !changed {
            return true;
        }
    }
}

/// Algum anel já ficou FECHADO sem passar por todas as casas?
/// Se sim, esse caminho nunca vai virar um anel único: pode desistir.
fn has_premature_ring(grid: &Grid, total_cells: usize) -> bool {
    let height = grid.len();
    let width = grid[0].len();
    let mut visited = vec![vec![false; width]; height];

    for start_row in 0..height {
        for start_col in 0..width {
            if visited[start_row][start_col] || openings(grid[start_row][start_col]) == 0 {
                continue;
            }

            // anda seguindo os traços a partir daqui
            let (mut row, mut col) = (start_row, start_col);
            let mut came_from: u8 = 0; // por qual lado chegamos (0 = ainda não andamos)
            let mut length = 0;

            loop {
                visited[row][col] = true;
                length += 1;

                // sai pelo lado por onde NÃO chegamos (no início, pega qualquer um dos 2)
                let exits = openings(grid[row][col]) & !came_from;
                let exit = exits & exits.wrapping_neg(); // fica só com o menor bit
                let &(delta_row, delta_col, _, opposite) =
                    DIRECTIONS.iter().find(|d| d.2 == exit).unwrap();

                let next_row = row as i32 + delta_row;
                let next_col = col as i32 + delta_col;
                if next_row < 0 || next_col < 0 || next_row as usize >= height || next_col as usize >= width {
                    break;
                }
                let (next_row, next_col) = (next_row as usize, next_col as usize);

                if (next_row, next_col) == (start_row, start_col) {
                    // voltamos ao começo: é um anel fechado
                    if length != total_cells {
                        return true; // fechou cedo demais
                    }
                    break;
                }
                // chegou num '.', num '#' ou em casa que já foi vista: anel aberto, para
                if grid[next_row][next_col] == '.'
                    || grid[next_row][next_col] == '#'
                    || visited[next_row][next_col]
                {
                    break;
                }

                came_from = opposite;
                row = next_row;
                col = next_col;
            }
        }
    }

    false
}

/// Ainda é possível ligar todas as casas num anel só? Se alguma região ficou
/// ilhada (nenhuma ligação possível até ela), já dá pra desistir desse caminho.
fn is_still_connected(
    grid: &Grid,
    ends: &HashMap<(usize, usize), ((usize, usize), usize)>,
    total_cells: usize,
) -> bool {
    let height = grid.len();
    let width = grid[0].len();

    // para cada casa: em quais direções ela AINDA pode ligar
    let mut possible = vec![vec![0u8; width]; height];
    let mut start = None;
    for row in 0..height {
        for col in 0..width {
            match grid[row][col] {
                '#' => {}
                '.' => {
                    possible[row][col] = analyze(grid, row, col, ends, total_cells).1;
                    start = Some((row, col));
                }
                tile => {
                    possible[row][col] = openings(tile);
                    start = Some((row, col));
                }
            }
        }
    }

    let Some(start) = start else { return true };

    // caminha por todas as ligações possíveis a partir de uma casa qualquer
    let mut seen = vec![vec![false; width]; height];
    let mut stack = vec![start];
    seen[start.0][start.1] = true;
    let mut reached = 1;

    while let Some((row, col)) = stack.pop() {
        for (delta_row, delta_col, bit, opposite) in DIRECTIONS {
            if possible[row][col] & bit == 0 {
                continue;
            }
            let next_row = row as i32 + delta_row;
            let next_col = col as i32 + delta_col;
            if next_row < 0 || next_col < 0 || next_row as usize >= height || next_col as usize >= width {
                continue;
            }
            let (next_row, next_col) = (next_row as usize, next_col as usize);
            if seen[next_row][next_col] || possible[next_row][next_col] & opposite == 0 {
                continue;
            }
            seen[next_row][next_col] = true;
            reached += 1;
            stack.push((next_row, next_col));
        }
    }

    reached == total_cells
}

/// Formas que um '.' ainda pode ter: dois lados dentre os possíveis,
/// incluindo os obrigatórios.
fn candidate_shapes(must: u8, can: u8) -> Vec<u8> {
    ALL_SHAPES
        .into_iter()
        .filter(|&shape| (shape & can) == shape && (shape & must) == must)
        .collect()
}

/// A busca: deduz o que dá, e se sobrar '.', chuta uma forma e tenta;
/// se o chute levar a um absurdo, volta e tenta a próxima.
fn search(mut grid: Grid, total_cells: usize) -> Option<Grid> {
    if !propagate(&mut grid, total_cells) {
        return None;
    }
    if has_premature_ring(&grid, total_cells) {
        return None;
    }

    let ends = chain_ends(&grid);
    if !is_still_connected(&grid, &ends, total_cells) {
        return None;
    }

    // escolhe o '.' com MENOS opções (chutar onde há menos chance de errar)
    let mut best: Option<(usize, usize, Vec<u8>)> = None;
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if grid[row][col] != '.' {
                continue;
            }
            let (must, can) = analyze(&grid, row, col, &ends, total_cells);
            let options = candidate_shapes(must, can);
            if options.is_empty() {
                return None;
            }
            if best.as_ref().map_or(true, |b| options.len() < b.2.len()) {
                best = Some((row, col, options));
            }
        }
    }

    // nenhum '.' sobrando: tudo definido e sem anel prematuro = um anel só
    let Some((row, col, options)) = best else {
        return Some(grid);
    };

    for shape in options {
        let mut attempt = grid.clone();
        attempt[row][col] = tile_from_openings(shape);
        if let Some(done) = search(attempt, total_cells) {
            return Some(done);
        }
    }

    None // nenhuma forma funcionou: quem chamou precisa voltar atrás
}

pub fn solve(input: &str) -> String {
    let grid: Grid = input
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect())
        .collect();

    let total_cells = grid.iter().flatten().filter(|&&tile| tile != '#').count();

    let repaired = search(grid, total_cells).expect("não existe jeito de formar um anel único");

    let mut total: u64 = 0;
    for (row, line) in repaired.iter().enumerate() {
        for (col, &tile) in line.iter().enumerate() {
            let position_factor = 1 + row as u64 + 1000 * col as u64;
            total += base_print_time(tile) * position_factor;
        }
    }

    total.to_string()
}