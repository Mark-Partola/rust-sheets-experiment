use inquire::CustomType;

pub struct Number {}

impl Number {
    pub fn new() -> Self {
        Self {}
    }
    pub fn prompt(&self, prompt: &str) -> Result<f32, String> {
        let number = CustomType::new(prompt).prompt();
        match number {
            Ok(number) => return Ok(number),
            Err(_) => return Err("not a number".to_string()),
        }
    }
}
