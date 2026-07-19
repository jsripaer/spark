use std::time;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Spark {
    pub title: String,
    pub content: String,
    pub time: time::SystemTime
}

impl Spark {
    pub fn new(title:String, content:String) -> Self {
        Spark {
            title: title,
            content: content,
            time: time::SystemTime::now()
        }
    }

    /// By default, this function sets the time to now
    fn set_time(&mut self) {
        self.time = time::SystemTime::now();
    }

    fn set_title(&mut self, title:String) {
        self.title = title;
    }

    fn set_content(&mut self, content:String) {
        self.content = content;
    }
}