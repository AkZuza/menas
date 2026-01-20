use crate::docm::document::Document;

struct DocumentManager {
    allowed_directories: Vec<String>,
    cached_documents: Vec<Document>,
}

impl DocumentManager {
    pub fn new() -> DocumentManager {
        DocumentManager {
            allowed_directories: Vec::new(),
            cached_documents: Vec::new(),
        }
    }

    // TODO
    // get_document
    // put_document
    // create_document
    // delete_document
}
