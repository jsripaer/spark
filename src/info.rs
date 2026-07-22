use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Spark {
    pub title: String,
    pub content: String,
    pub time: String
}

impl Spark {
    pub fn new(title: String, content: String) -> Self {
        let now = chrono::Local::now();
        Spark {
            title,
            content,
            time: now.format("%Y-%m-%d-%H:%M").to_string(),
        }
    }

    /// By default, this function sets the time to now
    fn set_time(&mut self) {
        let now = chrono::Local::now();
        self.time = now.format("%Y-%m-%d-%H:%M").to_string();
    }

    fn set_title(&mut self, title: String) {
        self.title = title;
    }

    fn set_content(&mut self, content: String) {
        self.content = content;
    }
}