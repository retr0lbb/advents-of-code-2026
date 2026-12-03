use std::collections::HashMap;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Coordinates{
    x: usize,
    y: usize
}


fn get_same_row_trees(cords: &Coordinates, arr: &Vec<Coordinates>)-> Vec<Coordinates>{
    let target = cords.y;

    return arr.iter().filter(|item| item.y == target).copied().collect();
}

fn check_square_tree(distance: usize, tree_cords: &Coordinates, arr: &Vec<Coordinates>)-> bool{
    let right_tree_coords = Coordinates{ x: tree_cords.x + distance, y: tree_cords.y };
    let bottom_tree_coords = Coordinates{x: tree_cords.x, y: tree_cords.y + distance};
    let bottom_right_tree_cords =  Coordinates{x: tree_cords.x + distance, y: tree_cords.y + distance};


    if !arr.contains(&right_tree_coords){
        println!("NAO CONTEM ARVORE A DIREITA");
        return false
    }

    if !arr.contains(&bottom_tree_coords){
        println!("NAO CONTEM ARVORE PARA BAIXO");
        return false
    }

    if !arr.contains(&bottom_right_tree_cords){
        println!("NAO CONTEM ARVORE A DIAGONAL");
        return false
    }

    return true;
    
}


pub fn solve(input: &str) -> u32{
    let lines: Vec<&str> = input.lines().map(|l| l.trim()).collect();
    let mut tree_counts = 0_u32;

    let mut tree_arr: Vec<Coordinates> = Vec::new();

    let (mut row, mut col) = (0_usize, 0_usize);

    for line in lines{
        for character in line.chars(){
            col += 1 as usize;

            if character == '#' {
                let current = Coordinates{
                    y: row,
                    x: col
                };

                tree_arr.push(current);
            }
        }
        col = 0;

        row += 1;
    }

    if tree_arr.len() < 4{
        return 0_u32;
    }

    for tree in &tree_arr{
        let same_row_trees = get_same_row_trees(tree, &tree_arr);

        println!("SAME ROW TREES {:?}", same_row_trees);

        for same_row_tree in &same_row_trees{

            if same_row_tree != tree { //arvore diferente
                if same_row_tree.x > tree.x { //arvore depois
                    let distance = same_row_tree.x - tree.x;


                    if check_square_tree(distance, tree, &tree_arr) == true{
                        tree_counts += 1
                    }
                }
            }

        }

    }

    return tree_counts;
}



#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn detect_one(){

        let content = 
            "#...#
            .....
            .....
            .....
            #...#";
        assert_eq!(solve(&content), 1);
    }

    #[test]
    fn detect_five(){
        let content = 
        "#.#.#
        .....
        #.#.#
        .....
        #.#.#";
        assert_eq!(solve(&content), 5);

    }


    #[test]
    fn detect_one_messy(){
        let content = 
            "#.###
            .##.#
            ##.##
            .#.#.
            .##.#";
        assert_eq!(solve(&content), 1);

    }


    #[test]
    fn detect_two_iter_loop(){
        let content = 
"#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(solve(&content), 2);

    }
}