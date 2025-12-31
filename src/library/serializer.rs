use std::error::Error;

use super::shared_types::Serialize;
struct StringSerializer {
    value: String,
}

impl Serialize<String> for StringSerializer {
    fn serialize(&self) -> Result<String, Box<dyn Error>> {
        return Ok(String::from(&self.value));
    }

    fn from_file(&self, s: &str) -> Result<impl Serialize<String>, Box<dyn Error>> {
        let serializer = StringSerializer { value: s.into() };
        Ok(serializer)
    }
}
