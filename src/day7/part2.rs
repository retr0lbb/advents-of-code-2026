use std::collections::HashMap;

type Point = (i32, i32);

fn convert_coords(coords: &str) -> Point {
    let (a, b) = coords.split_once(',').expect("coordenada sem vírgula");
    (
        a.parse().expect("não consegui converter x"),
        b.parse().expect("não consegui converter y"),
    )
}

fn propagate<'a>(instructions: &[Vec<&'a str>], known: &mut HashMap<&'a str, Point>) {
    loop {
        let mut progress = false;

        for line in instructions {
            match line.as_slice() {
                [letter, "is", "at", coords] => {
                    if !known.contains_key(letter) {
                        known.insert(*letter, convert_coords(coords));
                        progress = true;
                    }
                }

                [letter, "is", coords, "from", target] => {
                    let off = convert_coords(coords);
                    match (known.get(letter).copied(), known.get(target).copied()) {
                        (None, Some(t)) => {
                            known.insert(*letter, (t.0 + off.0, t.1 + off.1));
                            progress = true;
                        }
                        (Some(l), None) => {
                            known.insert(*target, (l.0 - off.0, l.1 - off.1));
                            progress = true;
                        }
                        _ => {}
                    }
                }

                [letter, "is", "between", a, "and", b] => {
                    match (
                        known.get(letter).copied(),
                        known.get(a).copied(),
                        known.get(b).copied(),
                    ) {
                        (None, Some(pa), Some(pb)) => {
                            known.insert(*letter, ((pa.0 + pb.0) / 2, (pa.1 + pb.1) / 2));
                            progress = true;
                        }
                        (Some(m), Some(pa), None) => {
                            known.insert(*b, (2 * m.0 - pa.0, 2 * m.1 - pa.1));
                            progress = true;
                        }
                        (Some(m), None, Some(pb)) => {
                            known.insert(*a, (2 * m.0 - pb.0, 2 * m.1 - pb.1));
                            progress = true;
                        }
                        _ => {}
                    }
                }

                _ => {}
            }
        }

        if !progress {
            break;
        }
    }
}

/// Etapa 2: o que sobrou vira um sistema linear (uma equação por linha).
///   from:    v_L - v_T = off
///   between: 2*v_M - v_A - v_B = 0
/// Letras já conhecidas passam pro lado direito. Resolve por Gauss-Jordan.
fn solve_linear(
    instructions: &[Vec<&str>],
    known: &HashMap<&str, Point>,
    target: &str,
) -> Option<Point> {
    const EPS: f64 = 1e-9;

    let mut eqs: Vec<(Vec<(&str, f64)>, (f64, f64))> = Vec::new();
    for line in instructions {
        match line.as_slice() {
            [l, "is", c, "from", t] => {
                let o = convert_coords(c);
                eqs.push((vec![(*l, 1.0), (*t, -1.0)], (o.0 as f64, o.1 as f64)));
            }
            [m, "is", "between", a, "and", b] => {
                eqs.push((vec![(*m, 2.0), (*a, -1.0), (*b, -1.0)], (0.0, 0.0)));
            }
            _ => {}
        }
    }

    // cada letra desconhecida ganha uma coluna
    let mut index: HashMap<&str, usize> = HashMap::new();
    for (terms, _) in &eqs {
        for (l, _) in terms {
            if !known.contains_key(l) {
                let n = index.len();
                index.entry(*l).or_insert(n);
            }
        }
    }
    let n = index.len();
    let xi = *index.get(target)?;

    // matriz: n colunas de coeficientes + 2 de resultado (x e y)
    let mut m: Vec<Vec<f64>> = Vec::new();
    for (terms, rhs) in &eqs {
        let mut row = vec![0.0; n + 2];
        row[n] = rhs.0;
        row[n + 1] = rhs.1;
        let mut has_unknown = false;
        for (l, coef) in terms {
            match known.get(l) {
                Some(p) => {
                    row[n] -= coef * p.0 as f64;
                    row[n + 1] -= coef * p.1 as f64;
                }
                None => {
                    row[index[l]] += coef;
                    has_unknown = true;
                }
            }
        }
        if has_unknown {
            m.push(row);
        }
    }

    // Gauss-Jordan com pivô parcial
    let rows = m.len();
    let mut pivot_of_col: Vec<Option<usize>> = vec![None; n];
    let mut r = 0;
    for c in 0..n {
        if r >= rows {
            break;
        }
        let p = (r..rows)
            .max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs()))
            .unwrap();
        if m[p][c].abs() < EPS {
            continue; // coluna sem pivô: variável livre
        }
        m.swap(r, p);
        let div = m[r][c];
        for v in m[r].iter_mut() {
            *v /= div;
        }
        let pivot_row = m[r].clone();
        for i in 0..rows {
            if i != r {
                let f = m[i][c];
                if f != 0.0 {
                    for k in 0..n + 2 {
                        m[i][k] -= f * pivot_row[k];
                    }
                }
            }
        }
        pivot_of_col[c] = Some(r);
        r += 1;
    }

    // X só é determinado se sua linha não depende de nenhuma variável livre
    let pr = pivot_of_col[xi]?;
    let depende_de_livre = (0..n)
        .any(|j| j != xi && pivot_of_col[j].is_none() && m[pr][j].abs() > 1e-6);
    if depende_de_livre {
        return None;
    }
    Some((m[pr][n].round() as i32, m[pr][n + 1].round() as i32))
}

pub fn solve_for(input: &str, target: &str) -> String {
    let instructions: Vec<Vec<&str>> = input
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.split_whitespace().collect())
        .collect();

    let mut known: HashMap<&str, Point> = HashMap::new();
    propagate(&instructions, &mut known);

    if let Some(p) = known.get(target) {
        return format!("{},{}", p.0, p.1);
    }

    match solve_linear(&instructions, &known, target) {
        Some(p) => format!("{},{}", p.0, p.1),
        None => panic!("{target} não é determinado pelas equações"),
    }
}

pub fn solve(input: &str) -> String {
    solve_for(input, "X")
}