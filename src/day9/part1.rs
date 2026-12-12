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

/// Para onde um traço aponta (0 se não for traço).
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

/// Qual traço tem exatamente essas duas aberturas.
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

/// Olha os 4 vizinhos de um '.' e diz:
///  - `must`: direções onde um traço vizinho JÁ aponta pra cá (obrigatório)
///  - `can`: direções onde ainda é possível ligar (inclui as obrigatórias)
fn must_and_can(grid: &[Vec<char>], row: usize, col: usize) -> (u8, u8) {
    let (mut must, mut can) = (0u8, 0u8);

    for (delta_row, delta_col, bit, opposite_bit) in DIRECTIONS {
        let neighbor_row = row as i32 + delta_row;
        let neighbor_col = col as i32 + delta_col;

        // fora da placa: não dá pra ligar
        if neighbor_row < 0
            || neighbor_col < 0
            || neighbor_row as usize >= grid.len()
            || neighbor_col as usize >= grid[0].len()
        {
            continue;
        }

        let neighbor = grid[neighbor_row as usize][neighbor_col as usize];

        match neighbor {
            '#' => {}                  // obstáculo: não liga
            '.' => can |= bit,         // ainda indefinido: pode ligar
            _ => {
                // traço já conhecido: só liga se ele apontar pra cá
                if openings(neighbor) & opposite_bit != 0 {
                    must |= bit;
                    can |= bit;
                }
            }
        }
    }

    (must, can)
}

pub fn solve(input: &str) -> String {
    let mut grid: Vec<Vec<char>> = input
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect())
        .collect();

    // repete até uma volta inteira não conseguir deduzir mais nada
    loop {
        let mut changed = false;

        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                if grid[row][col] != '.' {
                    continue;
                }

                let (must, can) = must_and_can(&grid, row, col);

                // um traço liga exatamente 2 lados
                let chosen = if must.count_ones() == 2 {
                    Some(must) // já tem dois vizinhos ligando: é isso
                } else if can.count_ones() == 2 {
                    Some(can) // só sobraram dois lados possíveis: é isso
                } else {
                    None // ainda não dá pra saber
                };

                if let Some(mask) = chosen {
                    grid[row][col] = tile_from_openings(mask);
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }

    // soma o tempo de impressão dos traços conhecidos
    let mut total: u64 = 0;
    for (row, line) in grid.iter().enumerate() {
        for (col, &tile) in line.iter().enumerate() {
            let position_factor = 1 + row as u64 + 1000 * col as u64;
            total += base_print_time(tile) * position_factor;
        }
    }

    total.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enunciate() {
        let example = "
            ...#..
            ......
            F...F.
            L..7..
            ......
            ...#..
        ";
        assert_eq!(solve(example), "290521");
    }

    #[test]
    fn tiny_board() {
        let tiny = "
            F-7
            |#|
            L-J
        ";
        assert_eq!(solve(tiny), "50104");
    }

    #[test]
    fn larger_board() {
        let larger = "
            ..........
            .|.F..|...
            ..|....-..
            ...L.F-..J
            L...#...-.
            .....-...|
            ..7#L..|..
            |.........
            ..||..-.-.
            ..........
        ";
        assert_eq!(solve(larger), "1853455");
    }
}