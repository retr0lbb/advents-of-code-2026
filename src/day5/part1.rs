use std::collections::HashSet;


fn resolve_commands(command_chain: Vec<&&str>)-> u32{
    let mut result_str = "0".to_string();

    for command in command_chain{
        if command.starts_with('*'){
            let result_as_num = result_str.parse::<u32>().expect("Cannot convert number");
            let command_parsed = command.trim_matches(|c| c == '*').parse::<u32>().expect("COMMAND BROKEN");
            result_str = (result_as_num * command_parsed).to_string()
        }else if command.starts_with('/') {
            let result_as_num = result_str.parse::<u32>().expect("Cannot convert number");
            if result_as_num != 0{
                let command_parsed = command.trim_matches(|c| c == '/').parse::<u32>().expect("COMMAND BROKEN");
                result_str = (result_as_num / command_parsed).to_string()    
            }
        }else if command.contains("->") {
            let nums: Vec<&str> = command.split("->").collect();
            result_str = result_str.replace(nums[0], nums[1])
        }else if command == &"oct" {
            let result_as_num = result_str.parse::<u32>().expect("Cannot convert number");
            let octal = format!("{:o}", result_as_num);
            let novo: u64 = octal.parse().unwrap();
            result_str = novo.to_string()
        }else if command == &"bksp" {
            if result_str.len() <= 1{
                result_str = "0".to_string();
            }else {
                result_str.pop();
            }
        }else {
            result_str.push_str(command);
        }
    }

    println!("RESULT :{}", result_str);

    return result_str.parse::<u32>().expect("result are unparsable");
}


pub fn solve(input: &str) -> u32{
    let keys: Vec<&str> = input
        .split_whitespace()
        .map(|key| key.trim_matches(|c| c == '[' || c == ']'))
        .collect();



    let mut unique_results: HashSet<u32> = HashSet::new();
    for a_command in &keys{
        for b_command in &keys{
            for c_command in &keys{
                let mut chain_of_commands = Vec::new();
                chain_of_commands.push(a_command);
                chain_of_commands.push(b_command);
                chain_of_commands.push(c_command);

                println!("CADEIA DE COMANDOS {:?}", chain_of_commands);
                let value = resolve_commands(chain_of_commands);

                unique_results.insert(value);

            }
        }
    }

    let mut counter: u32 = 0;

    for num in unique_results.iter(){
        counter += num
    }

    return counter;
}



#[cfg(test)]
const MICRON_KEYS: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

mod tests{
    use super::*;

    #[test]
    fn solved(){
        assert_eq!(solve(MICRON_KEYS), 4268)
    }
}