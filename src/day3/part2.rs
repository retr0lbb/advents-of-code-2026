use std::collections::{HashMap, HashSet};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Coordinates {
    x: i32,
    y: i32,
}

// Pra cada par ordenado (A, B) de árvores diferentes
// Calcule C e D com a fórmula
// Se as duas existirem no conjunto, achou um quadrado

fn get_vector_from_trees(tree_a: &Coordinates, tree_b: &Coordinates)-> (i32, i32) {
    let mut vector = (0, 0);

    vector.0 = tree_a.x - tree_b.x;

    vector.1 = tree_a.y - tree_b.y;


    return vector;
}



pub fn solve(input: &str) -> u32{
    let lines: Vec<&str> = input.lines().map(|l| l.trim()).collect();
    let mut tree_counts = 0_u32;

    let mut tree_arr: HashSet<Coordinates> = HashSet::new();

    let mut row = 0;
    for line in lines{
        let mut col = 0;
        for character in line.chars(){
            if character == '#'{
                tree_arr.insert(Coordinates { x: col, y: row });
            }
            col += 1;
        }
        row += 1;
    }

    for a in tree_arr.iter() {
        for b in tree_arr.iter() {
            if a == b { continue; }

            let (dx, dy) = get_vector_from_trees(a, b);
            let (rx, ry) = (-dy, dx);

            let c = Coordinates { x: b.x + rx, y: b.y + ry };
            let d = Coordinates { x: a.x + rx, y: a.y + ry };


            if tree_arr.contains(&c) && tree_arr.contains(&d){
                tree_counts += 1
            }
        }
    }

    return tree_counts / 4;
}



#[cfg(test)]
mod tests{
    use super::*;


    #[test]
    fn part2_rotated_one() {
        let input = ".#...\n....#\n.....\n#....\n...#.";
        assert_eq!(solve(input), 1);
    }

    #[test]
    fn part2_six() {
        let input = "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#";
        assert_eq!(solve(input), 6);
    }

    #[test]
    fn part2_full_grid() {
        let input = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
        assert_eq!(solve(input), 196);
    }
}