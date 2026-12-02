use std::{fs, path::Path};

pub fn read_input_text(path: &Path)-> Result<String, String>{
    fs::read_to_string(path)
        .map_err(|e| format!("falha ao ler {}: {e}", path.display()))
}