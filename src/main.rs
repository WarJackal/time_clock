use iced::widget::{Column, Text, column, text, text::Catalog, text_input};
use iced::{Fill, Font, Window, window};

fn main() -> iced::Result {
    iced::run(TimeKeeping::update, TimeKeeping::view)
}

#[derive(Debug, Clone)]
enum Message {
    ArrivalChanged(String),
    OverageChanged(String),
    ShiftChanged(String),
    BreakDurChanged(String),
}

#[derive(Default)]
struct TimeKeeping {
    arrival: String,
    overage: String,
    shift: String,
    break_dur: String,
    leave: (i32, i32), // Two numbers for hours and minutes
}

impl TimeKeeping {
    fn update(&mut self, message: Message) {
        match message {
            Message::ArrivalChanged(arrival) => {
                self.arrival = arrival;
                self.calculate_total(); // Re-update total
            }
            Message::OverageChanged(overage) => {
                self.overage = overage;
                self.calculate_total(); // Re-update total
            }
            Message::ShiftChanged(shift) => {
                self.shift = shift;
                self.calculate_total(); // Re-update total
            }
            Message::BreakDurChanged(break_dur) => {
                self.break_dur = break_dur;
                self.calculate_total(); // Re-update total
            }
        }
    }
    fn view(&self) -> Column<'_, Message> {
        // Arrival Prompt
        let arrival = text("Arrival time (HH:MM / :MM / HH.MM):");
        let arrival_input =
            text_input("Input arrival time", &self.arrival).on_input(Message::ArrivalChanged);

        // Overage Prompt
        let overage = text("Time over (HH:MM / :MM / HH.MM)");
        let overage_input =
            text_input("Input time over", &self.overage).on_input(Message::OverageChanged);

        // Shift Length Prompt
        let shift = text("Shift Length (HH:MM / :MM / HH.MM)");
        let shift_input =
            text_input("Input shift length", &self.shift).on_input(Message::ShiftChanged);

        // Break Duration Prompt
        let break_dur = text("Break Duration (HH:MM / MM / HH.MM)");
        let break_dur_input =
            text_input("Input break Duration", &self.break_dur).on_input(Message::BreakDurChanged);

        // Text for leave time
        let leave = text(format!(
            "You leave at {:02}:{:02}",
            self.leave.0, self.leave.1
        ));

        let intro = text("Time Clock Calculator")
            .width(Fill)
            .height(45)
            .size(30)
            .center();

        let interface = column![
            intro,
            arrival,
            arrival_input,
            overage,
            overage_input,
            shift,
            shift_input,
            break_dur,
            break_dur_input,
            leave,
        ];
        interface
    }

    fn convert_human_readable(time: i32) -> (i32, i32) {
        let float_time = time as f64 / 60.0;
        let mut hours = float_time.floor() as i32;
        let minutes = ((float_time - hours as f64) * 60.0_f64.round()) as i32;
        if hours > 12 {
            hours -= 12
        }
        (hours, minutes)
    }
    fn calculate_total(&mut self) {
        // Acquire all the data needed for calculations with a flag for breaks so it can be measured in minutes
        let arrival_mins = Self::convert_to_integer(&self.arrival, false);
        let overage_mins = Self::convert_to_integer(&self.overage, false);
        let shift_mins = Self::convert_to_integer(&self.shift, false);
        let break_dur_mins = Self::convert_to_integer(&self.break_dur, true);

        let total_mins = (arrival_mins + shift_mins + break_dur_mins) - overage_mins; // Calculates the leave time

        self.leave = Self::convert_human_readable(total_mins); // Sets the leave to the human readable format
    }

    fn convert_to_integer(input: &str, break_flag: bool) -> i32 {
        let trimmed = input.trim(); // Removes whitespace to ensure the input contains no empty spaces

        // Checks if there is a colon and does the math to convert it all to minutes
        if trimmed.contains(':') {
            let hours_minutes = input.split(':').collect::<Vec<&str>>();
            let hours = match hours_minutes[0].parse::<i32>() {
                Ok(num) => num,
                Err(_) => 0, // If it's not a number then 0
            };
            let minutes = match hours_minutes[1].parse::<i32>() {
                Ok(num) => num,
                Err(_) => 0, // If it's not a number then 0
            };
            (hours * 60) + minutes

        // Checks if it is in the decimal hours and converts everything into minutes
        } else if trimmed.contains('.') {
            let hours_minutes = match input.parse::<f64>() {
                Ok(num) => num,
                Err(_) => 0.0, // If it's not a number then 0
            };
            let hours = hours_minutes.floor() as i32;
            let minutes = ((hours_minutes - hours as f64) * 60.0_f64.round()) as i32;
            (hours * 60) + minutes

        // Checks if this is for your break (Which is measured in minutes if it contains no ':' or '.')
        } else if break_flag {
            let minutes = match input.parse::<i32>() {
                Ok(num) => num,
                Err(_) => 0, // If it's not a number then 0
            };
            minutes

        // Checks if the input length is greater than 1 and tries to convert it to minutes
        } else if trimmed.len() > 0 {
            let hours = match input.parse::<i32>() {
                Ok(num) => num,
                Err(_) => 0, // If it's not a number then 0
            };
            hours * 60

        // For anything else make it 0 to prevent nothing from being parsed
        } else {
            0
        }
    }
}
