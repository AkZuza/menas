use std::{
    fs::{self, write},
    path::Path,
};

use crate::docm::document::Document;
use serde::{Deserialize, Serialize};

static DOCUMENT_MANAGER_PATH: &str = "document_manager.yaml";

#[derive(Serialize, Deserialize, Debug)]
struct DocumentManager {
    config_path: String,
    allowed_directories: Vec<String>,
    cached_documents: Vec<Document>,
}

impl DocumentManager {
    pub fn new(config_path: &String) -> DocumentManager {
        DocumentManager::load_and_deserialize_state(config_path)
    }

    pub fn create_document(
        &mut self,
        name: &String,
        abs_path: &String,
        data: &Vec<u8>,
    ) -> Result<u64, String> {
        let new_id = self.cached_documents.iter().count() as u64;

        if self.get_document_by_name(name).is_some() {
            return Err(format!("Document of name \"{}\" already exists", name));
        }

        let new_size = data.iter().count();
        let new_document = Document::new(new_id, name, abs_path, new_size)?;

        let mut stream = new_document.get_stream();
        stream.write_bytes(data);
        Ok(new_id)
    }

    pub fn delete_document(
        &mut self,
        id: Option<u64>,
        name: Option<&String>,
    ) -> Result<(), String> {
        if id.is_none() && name.is_none() {
            return Err("Both id and name cannot be None".to_string());
        }

        if id.is_some() {
            let id = id.unwrap();
            match self
                .cached_documents
                .iter()
                .position(|document| document.get_id() == id)
            {
                Some(idx) => {
                    self.cached_documents.remove(idx);
                    return Ok(());
                }
                None => println!("Document of id \"{}\" not found", id),
            };
        }

        if name.is_some() {
            let name = name.unwrap();
            match self
                .cached_documents
                .iter()
                .position(|doc| doc.get_name() == name)
            {
                Some(idx) => {
                    self.cached_documents.remove(idx);
                    return Ok(());
                }
                None => println!("Document of name \"{}\" not found", name),
            }
        }

        Ok(())
    }

    pub fn put_document(
        &self,
        id: Option<u64>,
        name: Option<&String>,
        data: &Vec<u8>,
    ) -> Result<u64, String> {
        if id.is_none() && name.is_none() {
            return Err("Both id and name cannot be None".to_string());
        }

        let bytes_to_write = data.iter().count() as u64;
        let document = if id.is_some() {
            let id = id.unwrap();
            match self.get_document_by_id(id) {
                Some(document) => document,
                None => return Err(format!("Document by id \"{}\" does not exist", id)),
            }
        } else if name.is_some() {
            let name = name.unwrap();
            match self.get_document_by_name(name) {
                Some(document) => document,
                None => return Err(format!("Document by name \"{}\" does not exist", name)),
            }
        } else {
            return Err("Document does not exist".to_string());
        };

        let mut stream = document.get_stream();
        stream.write_bytes(data);
        Ok(bytes_to_write)
    }

    pub fn get_document_by_id(&self, id: u64) -> Option<&Document> {
        self.cached_documents.iter().find(|doc| doc.get_id() == id)
    }

    pub fn get_document_by_name(&self, name: &String) -> Option<&Document> {
        self.cached_documents
            .iter()
            .find(|doc| doc.get_name() == name)
    }

    fn serialize_state_and_save(&self, destination: &String) -> Result<bool, String> {
        let yaml = serde_yaml::to_string(self).unwrap();
        let path = Path::new(destination);

        return match write(path, yaml) {
            Ok(_) => {
                println!("Saved Document Manager state");
                Ok(true)
            }
            Err(msg) => {
                eprintln!("Failed to save Document Manager state: {}", msg);
                Err(String::from("Failed to save Document manager state"))
            }
        };
    }

    fn load_and_deserialize_state(source: &String) -> DocumentManager {
        let yaml = fs::read_to_string(source);
        let dm: DocumentManager = match yaml {
            Ok(contents) => serde_yaml::from_str(&contents).unwrap(),
            Err(_) => DocumentManager {
                config_path: source.clone(),
                allowed_directories: Vec::new(),
                cached_documents: Vec::new(),
            },
        };
        dm
    }
}

impl Drop for DocumentManager {
    fn drop(&mut self) {
        match self.serialize_state_and_save(&self.config_path) {
            Ok(_) => {}
            Err(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEMP_BASE_PATH: &str = "temp";
    static TEMP_DOCUMENT_MANAGER_PATH: &str = "temp/document_manager";

    #[test]
    fn document_manager_create_fresh_on_load_if_config_not_found() {
        std::fs::remove_file(TEMP_DOCUMENT_MANAGER_PATH).unwrap();
        {
            let config_path = String::from(TEMP_DOCUMENT_MANAGER_PATH);
            DocumentManager::new(&config_path);
        }

        assert!(
            std::fs::exists(TEMP_DOCUMENT_MANAGER_PATH).unwrap(),
            "Failed to create fresh document manager config"
        );
    }
}
