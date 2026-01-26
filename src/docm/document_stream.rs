use std::io::{Read, Write};

use crate::docm::document::Document;

pub struct DocumentStream<'a> {
    document: &'a Document,
    data: Vec<u8>,
    size: usize,
    dirty: bool,
}

impl<'a> DocumentStream<'a> {
    pub fn create(document: &'a Document) -> DocumentStream<'a> {
        let file_path = document.get_abs_path();
        let mut file = match std::fs::File::open(file_path) {
            Ok(file) => file,
            Err(_) => std::fs::File::create(file_path).unwrap(),
        };
        let mut data: Vec<u8> = Vec::new();
        let size = file.read_to_end(&mut data).unwrap();

        DocumentStream {
            document,
            data: data,
            size: size,
            dirty: false,
        }
    }

    pub fn read_bytes(&self) -> Vec<u8> {
        self.data.clone()
    }

    pub fn write_bytes(&mut self, data: &Vec<u8>) {
        self.data = data.clone();
        self.size = self.data.iter().count();
        self.dirty = true
    }

    pub fn read_string(&self) -> String {
        let result = String::from_utf8(self.data.clone()).unwrap();
        result
    }

    pub fn write_string(&mut self, text: &String) {
        let result = text.as_bytes();
        self.data = result.to_vec();
        self.size = self.data.iter().count();
        self.dirty = true
    }

    pub fn get_size(&self) -> usize {
        self.size
    }
}

impl<'a> Drop for DocumentStream<'a> {
    fn drop(&mut self) {
        if !self.dirty {
            return;
        }

        let mut file = match std::fs::File::create(self.document.get_abs_path()) {
            Ok(file) => file,
            Err(msg) => panic!("Failed to open file: {}", msg),
        };

        match file.write(&self.data) {
            Ok(bytes_written) => {
                assert_eq!(
                    bytes_written, self.size,
                    "Bytes written and actual data size is not equal, bytes_written: {}, actual_bytes: {}",
                    bytes_written, self.size
                );
            }
            Err(msg) => panic!("Failed to write data into file: {}", msg),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn get_temp_directory_path() -> PathBuf {
        let mut cur_dir = std::env::current_dir().unwrap();
        cur_dir.push("temp");
        cur_dir
    }

    fn create_empty_file_document() -> Result<Document, String> {
        let temp_dir = get_temp_directory_path();
        let empty_file = temp_dir.join("empty_file.txt");

        Document::new(
            0,
            &"Empty File".to_string(),
            &empty_file.to_str().unwrap().to_string(),
            0,
        )
    }

    fn create_not_empty_file_document() -> Result<Document, String> {
        let temp_dir = get_temp_directory_path();
        let not_empty_file = temp_dir.join("not_empty_file.txt");

        Document::new(
            0,
            &"Not empty File".to_string(),
            &not_empty_file.to_str().unwrap().to_string(),
            0,
        )
    }

    fn create_no_file_document() -> Result<Document, String> {
        let temp_dir = get_temp_directory_path();
        let uncreated_file = temp_dir.join("unmade_file.txt");

        Document::new(
            0,
            &"Does not point to a file".to_string(),
            &uncreated_file.to_str().unwrap().to_string(),
            0,
        )
    }

    #[test]
    fn empty_file_should_give_empty_data_vec() {
        let doc = create_empty_file_document().unwrap();
        let stream = doc.get_stream();

        let contents = stream.read_bytes();
        assert!(
            contents.is_empty(),
            "empty_file.txt should give 0 bytes of data"
        );
    }

    #[test]
    fn not_empty_file_should_have_data() {
        let doc = create_not_empty_file_document().unwrap();
        let stream = doc.get_stream();
        let contents = stream.read_bytes();
        assert!(
            !contents.is_empty(),
            "not_empty_file.txt should not be empty"
        );
    }

    #[test]
    #[should_panic]
    fn panic_on_writing_to_non_existent_file_when_going_out_of_scope() {
        let document = create_no_file_document().unwrap();
        let file_path = document.get_abs_path();

        std::fs::remove_file(file_path).unwrap();

        {
            let mut stream = document.get_stream();
            stream.write_string(&"hello World".to_string());
        }
    }

    #[test]
    fn writing_to_and_then_reading_from_save_file_should_be_same() {
        let temp_dir = get_temp_directory_path();
        let test_file_path = temp_dir.join("test.txt");
        let test_content = String::from("Hello this is test content that should match");
        let file_path = test_file_path.to_str().unwrap().to_string();

        let document = match Document::new(0, &"Test File".to_string(), &file_path, 0) {
            Ok(document) => document,
            Err(msg) => panic!("Failed to create test document: {}", msg),
        };

        {
            let mut stream = document.get_stream();
            stream.write_string(&test_content);
        }

        {
            let stream = document.get_stream();
            let result_content = stream.read_string();

            assert_eq!(
                result_content, test_content,
                "Write operation then subsequent read operation did not yeild same content"
            );
        }
    }
}
