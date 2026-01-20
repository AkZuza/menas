use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug)]
pub struct Document {
    name: String,
    full_path: PathBuf,
    size: usize,
}

impl Document {
    pub fn new(name: &String, directory: &String, size: usize) -> Result<Document, String> {
        let mut pathbuf = PathBuf::new();

        pathbuf.push(directory);
        if pathbuf.is_dir() {
            pathbuf.push(name);
        }

        match pathbuf.try_exists() {
            Ok(exists) => {
                if !exists {
                    std::fs::File::create(pathbuf.as_path()).expect("Failed to create file");
                    println!("Created empty file: {}", pathbuf.display());
                }
            }
            Err(err) => {
                eprintln!("{}", err);
            }
        }

        Ok(Document {
            name: name.clone(),
            full_path: pathbuf,
            size: size,
        })
    }

    pub fn get_name(&self) -> &String {
        &self.name
    }

    pub fn get_full_path(&self) -> String {
        self.full_path.to_str().unwrap().to_string()
    }

    pub fn get_directory(&self) -> String {
        self.full_path
            .parent()
            .unwrap()
            .to_str()
            .unwrap()
            .to_string()
    }

    pub fn get_size(&self) -> usize {
        self.size
    }
}
