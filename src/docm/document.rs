use serde::{Deserialize, Serialize};

use crate::docm::document_stream::DocumentStream;

#[derive(Serialize, Deserialize, Debug)]
pub struct Document {
    id: u64,
    name: String,
    abs_path: String,
    size: usize,
}

impl Document {
    pub fn new(id: u64, name: &String, abs_path: &String, size: usize) -> Result<Document, String> {
        let file_path = std::path::Path::new(abs_path);

        if !file_path.is_absolute() {
            return Err("abs_path must be an absolute path to a file".to_string());
        }

        Ok(Document {
            id: 0,
            name: name.clone(),
            abs_path: abs_path.clone(),
            size: size,
        })
    }

    pub fn get_id(&self) -> u64 {
        self.id
    }

    pub fn get_name(&self) -> &String {
        &self.name
    }

    pub fn get_abs_path(&self) -> &String {
        &self.abs_path
    }

    pub fn get_size(&self) -> usize {
        self.size
    }

    pub fn get_stream<'a>(&'a self) -> DocumentStream<'a> {
        DocumentStream::create(self)
    }
}
