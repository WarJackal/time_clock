pub mod gui;

use std::io;
use iced::widget;
use iced::Element;
use iced::futures::pin_mut;
/*
All code is written by myself any notes I have is there
so I can remember the how and why I did it. This project
is mostly just so I could learn the language, the Iced
Library, and have something I can use.

Notes since my dumbass can't seem to remember:
* Rust ignores whitespace ';' is used to indicate new line
* {} is needed for if statements and functions
*

Documentation used:
https://doc.rust-lang.org/book/ch00-00-introduction.html
https://docs.rs/iced/latest/iced/
 */

fn main() {
    // Arrive time
    println!("What time did you arrive?:  "); // I'm not explaining this line
    let mut arrive_time = String::new(); // Creates new empty string
    io::stdin()
        .read_line(&mut arrive_time) // Reads the line and returns and sets a value (Section 2)
        .expect("Failed to read line"); // Basic error handling (Section 2)

    // Break Duration
    println!("How long was your break?:  ");
    let mut break_time = String::new();
    io::stdin() // Standard library
        .read_line(&mut break_time)
        .expect("Failed to read line");

    // Time_overage
    println!("What is your time overage?:  ");
    let mut time_over = String::new();
    io::stdin()
        .read_line(&mut time_over)
        .expect("Failed to read line");

    // Shift Length
    println!("What is your shift length?:  ");
    let mut shift_length = String::new();
    io::stdin()
        .read_line(&mut shift_length)
        .expect("Failed to read line");

    
    // Assigns variables to the struct to keep it together
    let times = TimeKeeping {
        arrival: contain_check(&arrive_time),
        break_duration: contain_check(&break_time),
        shift_length: contain_check(&shift_length),
        time_overage: contain_check(&time_over),
    };


    // These lines ensure everything is in readable formate before doing math
    let arrived = convert_to_clock(times.arrival.1, times.arrival.2);
    let breaked = convert_to_clock(times.break_duration.1, times.break_duration.2);
    let shift = convert_to_clock(times.shift_length.1, times.shift_length.2);
    let mins_over = convert_to_clock(times.time_overage.1, times.time_overage.2);

    let mut total_minutes = (arrived + breaked + shift) - mins_over;
    let mut extra = 0;

    // If leave time is more than the minutes arrived, break duration,
    // and shift length it will be negative this handles that by adding 60(an hour)
    // Then removing 1 from the "extra" which gets subtracted from the total later
    while total_minutes < 0 {
        total_minutes += 60;
        extra -= 1;
    }

    // This does the opposite sometimes you go over 60 it needs to be able to account for that
    while total_minutes > 60 {
        extra += 1;
        total_minutes -= 60;
    }

    // Adds the hours together and subtracts the hours you are over
    let departure = (times.arrival.0 + times.break_duration.0 + times.shift_length.0 + extra) - times.time_overage.0;

    println!("You leave at {}:{} ", departure, total_minutes); // THE FINALE WE WAITED FOR now for error handeling lmao
}



fn contain_check(ans: &String) -> (i32, i32, bool) {

    if ans.contains(':') { // Accounts for if you use a :
        let (hours, minutes) = ans.trim().split_once(':').unwrap();
        let int_hours = hours.parse::<i32>().unwrap_or(0);
        let int_minutes = minutes.to_string().parse::<i32>().unwrap_or(0);
        (int_hours, int_minutes, false) // false because it was a :

}else if ans.contains('.') { // Accounts for if it has a decimal
        let (hours, minutes) = ans.trim().split_once('.').unwrap();
        let int_hours = hours.parse::<i32>().unwrap_or(0);
        let int_minutes = minutes.to_string().parse::<i32>().unwrap_or(0);
        (int_hours, int_minutes, true)
    }
    else { // Accounts for whole numbers like 10 or 8
    let int_hours = ans.trim().parse::<i32>().unwrap_or(0);
        (int_hours, 0, false) // False because it was a :
    }
}
// Struct to keep all the data in one place
    struct TimeKeeping {
        arrival: (i32, i32, bool),
        break_duration: (i32, i32, bool),
        shift_length: (i32, i32, bool),
        time_overage: (i32, i32, bool),
    }

// Convert the decimal hours into readable times
fn convert_to_clock(minutes: i32, check: bool) -> (i32) {
    if check {
        let clock_minutes: f64 = ((minutes as f64 /100.0) * 60.0).round();
        clock_minutes as i32
    } else {
        minutes
    }
}
