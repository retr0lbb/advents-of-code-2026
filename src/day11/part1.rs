fn get_values_conditions(acc: &i64, op: &&str)-> i64{
    let final_val: i64 = if op == &"acc"{
        *acc
    }else {
        op.parse::<i64>().expect("CANNOT CONVERT VAL")
    };

    return final_val
}

pub fn solve(target: i64, input: &str) -> i64 {
    let instructions_vec: Vec<&str> = input.lines().collect();

    let mut acc = target;

    for instruction in instructions_vec{
        let instruction_vec: Vec<&str> = instruction.trim().split(" ").collect();

        match instruction_vec.as_slice() {
            [_, _, target, operation, value, _, cond_1, op_2, cond_2] if instruction_vec.contains(&"if") => {
                let target_val: i64 = get_values_conditions(&acc, target);
                let value_val: i64 = get_values_conditions(&acc, value);
                let condition_1_val = get_values_conditions(&acc, cond_1);
                let condition_2_val = get_values_conditions(&acc, cond_2);

                let mut can_do = false;

                if op_2 == &">"{
                    can_do = condition_1_val > condition_2_val;
                }

                if op_2 == &"<"{
                    can_do = condition_1_val < condition_2_val;
                }

                if can_do{
                    match operation {
                        &"+" =>{
                            let result = target_val + value_val;
                            acc = result
                        }
                        &"-" =>{
                            let result = target_val - value_val;
                            acc = result
                        }

                        _ => {
                            println!("OPP NOT PERMITTED")
                        }
                    }
                    
                }
            }
            [_, _, target, op, val] if !instruction_vec.contains(&"if") => {
                let target_val: i64 = get_values_conditions(&acc, target);

                let value_val: i64 = get_values_conditions(&acc, val);

                if op == &"+"{
                    let result = target_val + value_val;
                    acc = result
                }

                match op {
                    &"+" =>{
                        let result = target_val + value_val;
                        acc = result
                    }
                    &"-" =>{
                        let result = target_val - value_val;
                        acc = result
                    }

                    _ => {
                        println!("OPP NOT PERMITTED")
                    }
                }
            }
            _ => {
                println!("UNKNOWN OPERATION")    
            } 
        }
    }


    return  acc;
}


#[cfg(test)]
mod tests{
    use super::*;


        #[test]
    fn enunciate() {
        let example = "
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359
        ";

        let target = 2026_i64;
        
        assert_eq!(solve(target, example), 3545);
    }
}