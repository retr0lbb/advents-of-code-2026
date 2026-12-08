use std::{collections::{HashMap, HashSet}, ptr::null, result};



pub fn solve(input: &str) -> u32{
    let input_lines = input.lines();


    let mut lights_map: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line in input_lines {
        let Some((letter, connection_list)) = line.trim().split_once('-') else {
            continue;
        };

        for neighbor in connection_list.split(',').map(str::trim) {
            lights_map.entry(letter).or_default().insert(neighbor);
            lights_map.entry(neighbor).or_default().insert(letter);
        }
    }

    while lights_map.len() > 1 {
        let doomed: Vec<&str> = lights_map
            .iter()
            .filter(|(_, conns)| conns.len() < 4)
            .map(|(&node, _)| node)
            .collect();

        for node in doomed {
            if let Some(conns) = lights_map.remove(node) {
                for neighbor in conns {
                    if let Some(set) = lights_map.get_mut(neighbor) {
                        set.remove(node);
                    }
                }
            }
        }
    }

    let mut result = 0;

    for (num, _) in lights_map.iter(){
        result = num.parse::<u32>().expect("cannot parse");
    }

    return result;

}

#[cfg(test)]
mod tests{
  use super::*;


    #[test]
    fn test1(){
        let input = "
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        ";

        assert_eq!(solve(input), 6);
    }
}