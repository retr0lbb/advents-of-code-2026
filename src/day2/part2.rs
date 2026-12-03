use std::collections::HashMap;



pub fn solve(input: &str) -> u32{

    let roy_tray: Vec<char> = "roygbv".chars().collect();

    let mut rearrange_str = String::new();

    let mut roy_map: HashMap<char, u32> = HashMap::new();

    for letter in input.chars(){
        *roy_map.entry(letter).or_insert(0) += 1;
    }

    for i in 0..roy_tray.len() {
        let index = (roy_tray.len() - i) % roy_tray.len();
        let letter = roy_tray[index];

        if let Some(num) = roy_map.get(&letter) {
            rearrange_str.push_str(&letter.to_string().repeat(*num as usize));
        }
    }

    let yor: Vec<char> = rearrange_str.chars().collect();
    let mut total = 0_u32;
    let mut distance = 0;

    let mut pointer = 0_usize;

    for letter in rearrange_str.chars(){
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

    #[test]
    fn enunciate1(){

        let content = "rybryb";
        assert_eq!(solve(content), 32);
    }

    #[test]
    fn enunciate2() {
        let content = "vrvbvg";
        assert_eq!(solve(content), 33);
    }

    #[test]
    fn enunciate3(){
        
        let content = "groovyyoyo";
        assert_eq!(solve(content), 55);
    }

    #[test]
    fn enunciate4(){
        let content = "roygbvroygbvroygbv";
        assert_eq!(solve(content), 103);
    }
}