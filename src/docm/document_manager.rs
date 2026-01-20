use std::{
    fs::{self, write},
    path::Path,
};

use crate::docm::document::Document;
use serde::{Deserialize, Serialize};

static DOCUMENT_MANAGER_PATH: &str = "document_manager.yaml";

#[derive(Serialize, Deserialize, Debug)]
struct DocumentManager {
    allowed_directories: Vec<String>,
    cached_documents: Vec<Document>,
}

impl DocumentManager {
    pub fn new() -> DocumentManager {
        let path: String = DOCUMENT_MANAGER_PATH.to_string();
        DocumentManager::load_and_deserialize_state(&path)
    }

    // TODO
    // get_document
    // put_document
    // create_document
    // delete_document

    fn serialize_state_and_save(&self, destination: &String) -> Result<bool, String> {
        let yaml = serde_yaml::to_string(self).unwrap();
        let path = Path::new(destination);

        write(path, yaml).unwrap();
        Ok(true)
    }

    fn load_and_deserialize_state(source: &String) -> DocumentManager {
        let yaml = fs::read_to_string(source);
        let dm: DocumentManager = match yaml {
            Ok(contents) => serde_yaml::from_str(&contents).unwrap(),
            Err(_) => DocumentManager {
                allowed_directories: Vec::new(),
                cached_documents: Vec::new(),
            },
        };
        dm
    }
}
