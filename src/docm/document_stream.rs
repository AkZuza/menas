use crate::docm::document::Document;

pub struct DocumentStream<'a> {
    document: &'a Document,
    data: Vec<u8>,
    size: usize,
}

impl<'a> DocumentStream<'a> {
    pub fn create(document: &'a Document) -> DocumentStream<'a> {
        DocumentStream {
            document,
            data: Vec::new(),
            size: 0,
        }
    }

    pub fn read_bytes(&self) -> Vec<u8> {
        self.data.clone()
    }

    pub fn write_bytes(&mut self, data: &Vec<u8>) {
        self.data = data.clone();
    }

    pub fn read_string(&self) -> String {
        let result = String::from_utf8(self.data.clone()).unwrap();
        result
    }

    pub fn write_string(&mut self, text: &String) {
        let result = text.as_bytes();
        self.data = result.to_vec();
    }
}
