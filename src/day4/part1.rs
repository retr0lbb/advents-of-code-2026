/// Diz se um padrão de `p` instruções consegue produzir o barcode `s`.
fn period_works(s: &str, p: usize) -> bool {
    // Uma "caixa" por coluna: guarda a letra que essa coluna exige.
    // None = ainda sem exigência.
    let mut seen: Vec<Option<char>> = vec![None; p];

    for (i, ch) in s.chars().enumerate() {
        if ch == '?' {
            continue; // curinga: qualquer letra serve, não exige nada
        }

        let col = i % p; // a posição i usa a instrução (i % p)

        match seen[col] {
            None => seen[col] = Some(ch),   // primeira letra desta coluna
            Some(prev) if prev == ch => {}  // mesma letra: tudo certo
            Some(_) => return false,        // letra diferente: p não serve
        }
    }

    true
}

/// Menor número de instruções para reproduzir o barcode `s`.
pub fn min_instructions(s: &str) -> usize {
    // Testa p = 1, 2, 3... e para no primeiro que serve.
    // p = s.len() sempre serve, então o find nunca devolve None
    // (desde que `s` não seja vazia).
    (1..=s.len())
        .find(|&p| period_works(s, p))
        .expect("p = tamanho do barcode sempre funciona")
}

pub fn solve(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(min_instructions)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn individual_barcodes() {
        assert_eq!(min_instructions("rgbrgbrgbr"), 3);
        assert_eq!(min_instructions("?rv"), 2);
        assert_eq!(min_instructions("o??v???y"), 5);
        assert_eq!(min_instructions("??bg?v??"), 4);
        assert_eq!(min_instructions("??b?????"), 1);
        assert_eq!(min_instructions("???"), 1);
    }

    #[test]
    fn example_total() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(solve(input), 16);
    }
}