use std::error::Error;

pub trait Serialize<T> {
    fn serialize(&self) -> Result<String, Box<dyn Error>>;
    fn from_file(&self, file_data: &str) -> Result<impl Serialize<T>, Box<dyn Error>>;
}

pub enum TerminalMessage {
    Put(String, String),
    Get(String),
    Close,
    Error(String),
}

fn taco() -> String {
    return "taco".into();
}
