use std::error::Error;

pub trait StorageHelper {
    fn get_value(&self, key: &str) -> Option<String>;
    fn set_value(&self, key: &str, value: String) -> Result<String, Box<dyn Error>>;
}

#[derive(Clone, Copy)]
pub struct FileStoreHelper {}

impl StorageHelper for FileStoreHelper {
    fn get_value(&self, key: &str) -> Option<String> {
        return Some(String::from("Taco"));
    }
    fn set_value(&self, key: &str, value: String) -> Result<String, Box<dyn Error>> {
        return Ok(value);
    }
}
