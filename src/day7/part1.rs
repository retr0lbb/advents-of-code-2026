use std::collections::HashMap;

fn convert_coords(coords: &&str) -> (i32, i32) {
    return coords
        .split_once(",")
        .map(|coord| 
            (
                coord.0.parse::<i32>().expect("Cannot convert number a"), 
                coord.1.parse::<i32>().expect("unable to convert number b")
            )
        )
        .unwrap();
}

pub fn solve(input: &str) -> String{
    let mut shovel_coordinates = String::new();

    let mut axis_maps: HashMap<&str, (i32, i32)> = HashMap::new();

    let mut instructions_arr: Vec<Vec<&str>> = Vec::new();

    for line in input.lines(){
        instructions_arr.push(line.trim().split(" ").collect());
    }

    let mut index: usize = 0;

    while shovel_coordinates.len() == 0 {
        match instructions_arr[index].as_slice() {
            [letter, .., coords] if instructions_arr[index].contains(&"at") => {
                let current_coords = convert_coords(coords);

                if letter == &"SHOVEL"{
                    shovel_coordinates = format!("{},{}", current_coords.0, current_coords.1);
                }else {
                    axis_maps.entry(*letter).or_insert(current_coords);
                }

            }

            [letter, _,  coords,_, axis] if instructions_arr[index].contains(&"from") => {
                let current_coords = convert_coords(coords);

                if let Some(target_coordinates) = axis_maps.get(axis){
                    let new_coords = (target_coordinates.0 + current_coords.0, target_coordinates.1 + current_coords.1);
                    if letter == &"SHOVEL"{
                        shovel_coordinates = format!("{},{}", new_coords.0, new_coords.1);
                    }else {
                        axis_maps.entry(*letter).or_insert(new_coords);
                    }
                }
            }

            [letter, _, _, target_a, _, target_b] if instructions_arr[index].contains(&"between") => {

                if let (Some(a), Some(b)) = (axis_maps.get(target_a), axis_maps.get(target_b)) {
                    let mid = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);

                    if letter == &"SHOVEL"{
                        shovel_coordinates = format!("{},{}", mid.0, mid.1);
                    }else {
                        axis_maps.entry(*letter).or_insert(mid);
                    }
                }
            }

            _ => {
                
            } 
        }

        if index + 1 >= instructions_arr.len(){
            index = 0;
        }else {
            index += 1;
        }
    }
    

    return shovel_coordinates;
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn enunciate(){
        let input = "
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
        ";

        assert_eq!(solve(input), "10185,13797".to_string())
    }
}