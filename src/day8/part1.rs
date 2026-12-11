use std::collections::HashMap;

fn get_params(input: &str) -> (String, u64, u64) {
    let lines: Vec<&str> = input
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();

    let valor = |linha: &str| -> u64 {
        linha
            .split_once(':')
            .expect("linha sem ':'")
            .1
            .trim()
            .parse()
            .expect("não consegui converter o número")
    };

    let seed = lines[0].split_once(' ').expect("delimiter not found").1.trim().to_string();

    (seed, valor(lines[1]), valor(lines[2]))
}

pub fn solve(input: &str) -> String{

    let data = get_params(input);

    let mut passwd: String = String::from(data.0);

    let stop_index: usize = (data.1 + data.2 + 1) as usize;
    let mut step = 1 as usize;

    while passwd.len() < stop_index{
        let start_index = step - 1;
        let pedaco: String = passwd[start_index..start_index+step].chars().rev().collect(); 
        

        println!("PASSWORD ANEXADO {pedaco}, PEGO {step}");
        passwd.push_str(&pedaco);

        step += 1
    }

    let len_usize: usize = data.1 as usize -1;

    let real_psw = &passwd[len_usize..stop_index-2];

    return real_psw.to_string()
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn enunciate(){
        let input = "
            Seed: abcde
            Password start: 60
            Password length: 8
        ";

        assert_eq!(solve(input), "dceacbed".to_string())
    }
}