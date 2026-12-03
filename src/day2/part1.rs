

pub fn solve(input: &str) -> u32{
    let roy_tray: Vec<char> = "roygbv".chars().collect();

    let mut total = 0_u32;
    let mut distance = 0;

    let mut pointer = 0_usize;

    for letter in input.chars(){
        loop {
            pointer = (pointer + 1) % roy_tray.len();
            distance += 1;
            
            if letter == roy_tray[pointer]{
                break;
            }
        }

        total += distance;
        distance = 0
    }

    return total;
}

#[cfg(test)]
mod tests{
    use super::*;
    
    use std::path::Path;
    use crate::lib::read_input_text::read_input_text;

    #[test]
    fn enunciate(){
        let input_path = Path::new("./src/day2/test.txt");

        let content = read_input_text(input_path).expect("Erro ao ler input de teste");
        assert_eq!(solve(&content), 16);
    }
}