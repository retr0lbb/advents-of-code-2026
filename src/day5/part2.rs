use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
enum Button {
    Append(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse_button(text: &str) -> Button {
    if text == "oct" {
        Button::Oct
    } else if text == "bksp" {
        Button::Bksp
    } else if let Some(n) = text.strip_prefix('*') {
        Button::Mul(n.parse().expect("número inválido depois de '*'"))
    } else if let Some(n) = text.strip_prefix('/') {
        Button::Div(n.parse().expect("número inválido depois de '/'"))
    } else if let Some((from, to)) = text.split_once("->") {
        Button::Replace(from.to_string(), to.to_string())
    } else {
        Button::Append(text.to_string())
    }
}

fn parse_keys(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|key| parse_button(key.trim_matches(|c| c == '[' || c == ']')))
        .collect()
}
fn press(value: u64, button: &Button, max_value: u64) -> u64 {
    let digits = value.to_string();

    // None = a conta deu errado (estouro, divisão por zero...) e o botão não faz nada
    let next: Option<u64> = match button {
        Button::Append(a) => {
            if value == 0 {
                a.parse().ok()
            } else {
                format!("{digits}{a}").parse().ok()
            }
        }
        Button::Mul(n) => value.checked_mul(*n),
        Button::Div(n) => value.checked_div(*n),
        Button::Replace(from, to) => digits.replace(from.as_str(), to).parse().ok(),
        Button::Oct => format!("{value:o}").parse().ok(),
        Button::Bksp => {
            if digits.len() <= 1 {
                Some(0)
            } else {
                digits[..digits.len() - 1].parse().ok()
            }
        }
    };

    match next {
        Some(v) if v <= max_value => v,
        _ => value, // passou do limite de dígitos: o botão não faz nada
    }
}

fn sum_reachable(keys: &[Button], max_presses: Option<usize>, max_value: u64) -> u64 {
    let mut visited: HashSet<u64> = HashSet::from([0]);
    let mut frontier: Vec<u64> = vec![0];
    let mut presses = 0;

    while !frontier.is_empty() && max_presses.is_none_or(|m| presses < m) {
        let mut next_frontier = Vec::new();

        for &value in &frontier {
            for button in keys {
                let next = press(value, button, max_value);
                if visited.insert(next) {
                    next_frontier.push(next);
                }
            }
        }

        frontier = next_frontier;
        presses += 1;
    }

    visited.iter().sum()
}


pub fn solve(input: &str) -> u64 {
    sum_reachable(&parse_keys(input), None, 9999)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    fn p(value: u64, key: &str, max: u64) -> u64 {
        press(value, &parse_button(key), max)
    }

    #[test]
    fn buttons_from_the_statement() {
        assert_eq!(p(0, "3", u64::MAX), 3);
        assert_eq!(p(3, "3", u64::MAX), 33);
        assert_eq!(p(0, "*11", u64::MAX), 0);
        assert_eq!(p(123, "*11", u64::MAX), 1353);
        assert_eq!(p(118, "/7", u64::MAX), 16);
        assert_eq!(p(16, "/7", u64::MAX), 2);
        assert_eq!(p(101, "1->8", u64::MAX), 808);
        assert_eq!(p(0, "0->8", u64::MAX), 8);
        assert_eq!(p(123, "oct", u64::MAX), 173);
        assert_eq!(p(173, "oct", u64::MAX), 255);
        assert_eq!(p(26, "bksp", u64::MAX), 2);
        assert_eq!(p(2, "bksp", u64::MAX), 0);
        assert_eq!(p(0, "bksp", u64::MAX), 0);
    }

    #[test]
    fn four_digit_limit() {
        assert_eq!(p(4096, "*2", 9999), 8192);
        assert_eq!(p(8192, "*2", 9999), 8192);
        assert_eq!(p(9999, "oct", 9999), 9999);
    }
    #[test]
    fn part2_example() {
        assert_eq!(solve(EXAMPLE), 35332647);
    }
}