use std::{collections::HashMap};

pub fn solve(input: &str) -> u32{
    let nums_vec:Vec<u32> = input.lines()
        .map(|num| 
            num.parse::<u32>().unwrap_or_else(|_| panic!("Erro ao transformar o numero {num}"))
        )
        .collect();

    let mut visibility_map: HashMap<u32, u32> = HashMap::new();
    
    for num in nums_vec{
        *visibility_map.entry(num).or_insert(0) += 1;
    }

    let mut result: u32 = 1;

    for _ in 0..3{
        
        let mut current_most_active: u32 = u32::MAX;
        let mut current_most_active_key: u32 = u32::MAX;

        for (key, value) in visibility_map.iter(){
            if *value < current_most_active{
                current_most_active = *value;
                current_most_active_key = *key
            }    
        }

        result *= current_most_active_key;

        visibility_map.remove_entry(&current_most_active_key);
    }

    return result;

}

#[cfg(test)]
mod tests{
    use super::*;
    
    use std::path::Path;
    use crate::lib::read_input_text::read_input_text;

    #[test]
    fn enunciate(){
        let input_path = Path::new("./src/day1/test.txt");

        let content = read_input_text(input_path).expect("Erro ao ler input de teste");
        assert_eq!(solve(&content), 193050);
    }
}