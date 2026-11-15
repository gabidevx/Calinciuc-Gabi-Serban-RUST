use serde_derive::Deserialize;
use std::fs;

#[derive(Clone, Deserialize)]
struct Student {
    name: String,
    age: i32,
}

fn main() {
    let text = fs::read_to_string("studenti.txt").expect("Failed to read");

    let mut oldest: Option<Student> = None;
    let mut youngest: Option<Student> = None;

    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let student: Student = serde_json::from_str(line).unwrap();

        if oldest.as_ref().is_none_or(|s| student.age > s.age) {
            oldest = Some(student.clone());
        }

        if youngest.as_ref().is_none_or(|s| student.age < s.age) {
            youngest = Some(student);
        }
    }

    if let (Some(o), Some(y)) = (oldest, youngest) {
        println!("Oldest: {} {}", o.name, o.age);
        println!("Youngest: {} {}", y.name, y.age);
    }
}
