use std::fs;

#[derive(Clone)]
struct Student {
    nume: String,
    nr_telefon: String,
    varsta: i32,
}

fn main() {
    let text = fs::read_to_string("studenti.txt").expect("Failed to read");

    let mut oldest: Option<Student> = None;
    let mut youngest: Option<Student> = None;

    for line in text.lines() {
        let mut parts = line.split(',');

        let student = Student {
            nume: parts.next().unwrap().to_string(),
            nr_telefon: parts.next().unwrap().to_string(),
            varsta: parts.next().unwrap().parse().unwrap(),
        };

        if oldest.is_none() {
            oldest = Some(Student {
                nume: student.nume.clone(),
                nr_telefon: student.nr_telefon.clone(),
                varsta: student.varsta,
            });
            youngest = Some(student);
            continue;
        }

        if student.varsta > oldest.as_ref().unwrap().varsta {
            oldest = Some(Student {
                nume: student.nume.clone(),
                nr_telefon: student.nr_telefon.clone(),
                varsta: student.varsta,
            });
        }

        if student.varsta < youngest.as_ref().unwrap().varsta {
            youngest = Some(student);
        }
    }

    if let (Some(o), Some(y)) = (oldest, youngest) {
        println!("Oldest: {} {}", o.nume, o.varsta);
        println!("Youngest: {} {}", y.nume, y.varsta);
    }
}
