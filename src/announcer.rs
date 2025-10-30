use crate::counter::{DisplayableCounter};

#[derive(Default, Debug)]
pub struct Announcer {
    data: Vec<String>,
}

impl Announcer {
    pub fn new() -> Self {
        Announcer { data: Vec::new() }
    }

    pub fn prepare_announcement(&mut self, counter: DisplayableCounter) -> () {
        if counter.lines.gt(&0) {
            self.add_to_announcement(counter.lines.to_string());
        }
        if counter.words.gt(&0) {
            self.add_to_announcement(counter.words.to_string());
        }
        if counter.bytes.gt(&0) {
            self.add_to_announcement(counter.bytes.to_string());
        }
        if let Some(chars) = counter.chars {
            self.add_to_announcement(chars.to_string());
        }
    }

    fn add_to_announcement(&mut self, value: impl ToString) -> () {
        self.data.push(value.to_string());
    }

    pub fn announce(mut self, file_name: Option<&str>) -> () {
        if let Some(data) = file_name {
            self.data.push(data.to_string())
        }
        println!("{}", self.data.join(" "));
    }
}
