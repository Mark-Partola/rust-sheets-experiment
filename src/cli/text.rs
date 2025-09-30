use inquire::Text as InquireText;

pub struct Text {}

impl Text {
    pub fn new() -> Self {
        Self {}
    }
    pub fn prompt(&self, prompt: &str) -> Result<String, String> {
        let text = InquireText::new(prompt).prompt();
        match text {
            Ok(text) => return Ok(text),
            Err(_) => return Err("something went wrong".to_string()),
        }
    }
}
