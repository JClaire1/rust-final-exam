
use std::io::{self, Write};

// Structure for storing student information
struct Student {
    name: String,
    student_id: String,
    course: String,
}

// Function for user input
fn get_input(message: &str) -> String {
    let mut input = String::new();

    print!("{}", message);
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

// Add student function
fn add_student(students: &mut Vec<Student>) {
    println!("\n===== ADD STUDENT =====");

    let name = get_input("Enter Name: ");
    let student_id = get_input("Enter Student ID: ");
    let course = get_input("Enter Course: ");

    if name.is_empty() || student_id.is_empty() || course.is_empty() {
        println!("Error: Please fill in all fields!");
        return;
    }

    if students.iter().any(|s| s.student_id == student_id) {
        println!("Error: Student ID already exists!");
        return;
    }

    students.push(Student {
        name,
        student_id,
        course,
    });

    println!("\nStudent added successfully!");
}

// Display all student records
fn display_students(students: &Vec<Student>) {
    println!("\n===== STUDENT RECORDS =====");

    if students.is_empty() {
        println!("No student records available.");
        return;
    }

    for (index, student) in students.iter().enumerate() {
        println!("\nStudent #{}", index + 1);
        println!("Name: {}", student.name);
        println!("Student ID: {}", student.student_id);
        println!("Course: {}", student.course);
    }
}

// Search student function
fn search_student(students: &Vec<Student>) {
    println!("\n===== SEARCH STUDENT =====");

    let search_id = get_input("Enter Student ID: ");

    match students.iter().find(|s| s.student_id == search_id) {
        Some(student) => {
            println!("\nStudent Found!");
            println!("Name: {}", student.name);
            println!("Student ID: {}", student.student_id);
            println!("Course: {}", student.course);
        }
        None => {
            println!("\nStudent not found!");
        }
    }
}

// Main program
fn main() {
    let mut students: Vec<Student> = Vec::new();

    loop {
        println!("\n==================================");
        println!(" STUDENT INFORMATION MANAGEMENT ");
        println!("==================================");
        println!("1. Add Student");
        println!("2. Display All Students");
        println!("3. Search Student by ID");
        println!("4. Exit");
        println!("==================================");

        let choice = get_input("Enter your choice: ");

        match choice.as_str() {
            "1" => add_student(&mut students),
            "2" => display_students(&students),
            "3" => search_student(&students),
            "4" => {
                println!("\nThank you for using the system!");
                println!("Goodbye!");
                break;
            }
            _ => {
                println!("\nInvalid choice! Please select 1-4.");
            }
        }
    }
}
