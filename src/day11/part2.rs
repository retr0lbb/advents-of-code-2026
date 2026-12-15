/// As duas instruções possíveis do enunciado.
#[derive(Debug, Clone, Copy)]
enum Operation {
    AddToAcc(i64),        // acc = acc + X
    SubtractFromAcc(i64), // acc = X - acc
}

/// O "if" opcional de uma instrução.
#[derive(Debug, Clone, Copy)]
enum Condition {
    LessThan(i64),    // if acc < Y
    GreaterThan(i64), // if acc > Y
}

impl Condition {
    fn holds_for(&self, acc: i64) -> bool {
        match self {
            Condition::LessThan(limit) => acc < *limit,
            Condition::GreaterThan(limit) => acc > *limit,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

/// Lê uma linha igual você já fazia (split + slice pattern),
/// só que em vez de executar, guarda a instrução pra usar depois.
fn parse_instruction(line: &str) -> Instruction {
    let instruction_vec: Vec<&str> = line.trim().split(" ").collect();

    let (target, op, value, condition) = match instruction_vec.as_slice() {
        [_, _, target, op, value] => (target, op, value, None),
        [_, _, target, op, value, _, _, comparison, limit] => {
            (target, op, value, Some((comparison, limit)))
        }
        _ => panic!("LINHA INVÁLIDA: {line}"),
    };

    // "acc + X" tem o número no value; "X - acc" tem o número no target
    let operation = match *op {
        "+" => Operation::AddToAcc(value.parse::<i64>().expect("CANNOT CONVERT VAL")),
        "-" => Operation::SubtractFromAcc(target.parse::<i64>().expect("CANNOT CONVERT VAL")),
        _ => panic!("OPP NOT PERMITTED"),
    };

    let condition = condition.map(|(comparison, limit)| {
        let limit = limit.parse::<i64>().expect("CANNOT CONVERT VAL");

        match *comparison {
            "<" => Condition::LessThan(limit),
            ">" => Condition::GreaterThan(limit),
            _ => panic!("COMPARISON NOT PERMITTED"),
        }
    });

    Instruction { operation, condition }
}

/// Uma faixa de valores seguidos: (menor, maior), os dois inclusos.
type ValueRange = (i64, i64);

/// Desfaz UMA instrução, mas para faixas inteiras de uma vez:
/// dadas as faixas de valores DEPOIS dela, devolve as faixas de valores possíveis ANTES.
fn ranges_before(ranges_after: &[ValueRange], instruction: &Instruction) -> Vec<ValueRange> {
    let mut before: Vec<ValueRange> = Vec::new();

    for &(low, high) in ranges_after {
        // Jeito 1: a instrução NÃO rodou (só possível se tem "if" e ele era falso).
        // O acc não mudou, então só sobram os valores da faixa em que o "if" é falso.
        match instruction.condition {
            Some(Condition::LessThan(limit)) => {
                // "if acc < limit" é falso quando acc >= limit
                let (low, high) = (low.max(limit), high);
                if low <= high {
                    before.push((low, high));
                }
            }
            Some(Condition::GreaterThan(limit)) => {
                // "if acc > limit" é falso quando acc <= limit
                let (low, high) = (low, high.min(limit));
                if low <= high {
                    before.push((low, high));
                }
            }
            None => {}
        }

        // Jeito 2: a instrução rodou. Desfaz a conta na faixa inteira...
        let (low, high) = match instruction.operation {
            Operation::AddToAcc(x) => (low - x, high - x),
            // X - acc inverte a ordem: o menor vira o maior
            Operation::SubtractFromAcc(x) => (x - high, x - low),
        };

        // ...e fica só com a parte em que o "if" (se tiver) era verdadeiro ANTES.
        let (low, high) = match instruction.condition {
            Some(Condition::LessThan(limit)) => (low, high.min(limit - 1)),
            Some(Condition::GreaterThan(limit)) => (low.max(limit + 1), high),
            None => (low, high),
        };

        if low <= high {
            before.push((low, high));
        }
    }

    merge_ranges(before)
}

/// Junta faixas que se tocam ou se sobrepõem: [1,3] e [4,6] viram [1,6].
fn merge_ranges(mut ranges: Vec<ValueRange>) -> Vec<ValueRange> {
    ranges.sort();

    let mut merged: Vec<ValueRange> = Vec::new();

    for (low, high) in ranges {
        match merged.last_mut() {
            Some(last) if low <= last.1 + 1 => last.1 = last.1.max(high),
            _ => merged.push((low, high)),
        }
    }

    merged
}

/// Todos os location IDs que produzem o item 2026, como faixas:
/// roda o programa DE TRÁS PRA FRENTE.
pub fn find_location_ranges(item_number: i64, input: &str) -> Vec<ValueRange> {
    let instructions: Vec<Instruction> = input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(parse_instruction)
        .collect();

    // começa com o único valor que sabemos: o acc no FIM tem que ser 2026
    let mut ranges: Vec<ValueRange> = vec![(item_number, item_number)];

    for instruction in instructions.iter().rev() {
        ranges = ranges_before(&ranges, instruction);
    }

    ranges
}

pub fn resolve(input: &str) -> u64 {
    find_location_ranges(2026, input)
        .iter()
        .map(|&(low, high)| (high - low + 1) as u64)
        .sum()
}