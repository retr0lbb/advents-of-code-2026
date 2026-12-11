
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
fn len_after(seed_len: u64, n: u64) -> u64 {
    seed_len + n * (n + 1) / 2
}

fn step_that_created(seed_len: u64, p: u64) -> u64 {
    let (mut lo, mut hi) = (1_u64, 4_000_000_000_u64);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if len_after(seed_len, mid) > p {
            hi = mid;
        } else {
            lo = mid + 1; // mid ainda é curto demais: a resposta é maior
        }
    }
    lo
}

fn solve_with_offset(input: &str, offset: u64) -> String {
    let (seed, start, len) = get_params(input);
    let seed = seed.as_bytes();

    // o enunciado conta a partir de 1; o código a partir de 0
    let first = start - 1 + offset;

    (first..first + len).map(|p| letter_at(seed, p)).collect()
}


pub fn solve_part2(input: &str) -> String {
    solve_with_offset(input, 100_000_000_000_000)
}

fn letter_at(seed: &[u8], mut p: u64) -> char {
    let seed_len = seed.len() as u64;

    while p >= seed_len {
        let n = step_that_created(seed_len, p);
        let j = p - len_after(seed_len, n - 1); // posição dentro do trecho colado
        p = (2 * n - 2) - j;                    // trecho foi colado invertido
    }

    seed[p as usize] as char
}


pub fn solve(input: &str) -> String{
    solve_with_offset(input, 100_000_000_000_000)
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

        assert_eq!(solve(input), "edebcaac".to_string())
    }
}