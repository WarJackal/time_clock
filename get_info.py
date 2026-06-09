import math
import calculate

def get_overage():
    """
    This function finds out how many hours you worked
    over your scheduled shift.
    """    
    while True:
        input_hours = input("Enter decimal hours over (HH.MM): ")
        try:
            hours_float = float(input_hours)
            if int(hours_float) < 0:
                print("Overage cannot be negative. Please enter a valid time.")
                continue
            hours = int(math.floor(hours_float))
            minutes = calculate.minute_conversion(hours_float, hours)
            return hours, minutes
        except ValueError:
            print("Invalid input format. Please enter in HH.MM format.")
            return None, None

def get_shift_length():
    """
    This function finds out how long your shift was.
    """
    while True:
        shift_length = input("How long is your shift (8:30, 10 hours)? ")

        try:
            if ":" in shift_length:
                shift_hours, shift_minutes = shift_length.split(":")
            else:
                shift_hours, shift_minutes = shift_length, "00"

            hours = int(shift_hours)
            minutes = int(shift_minutes)

            if int(shift_hours) < 0 or int(shift_minutes) < 0:
                print("Shift length cannot be negative. Please enter a valid time.")
                continue

            return int(hours), int(minutes)
        except ValueError:
            print("Invalid input. Please enter a valid time (8:30, 10): ")


def get_arrival_time():
    """
    This function finds out what time you clocked in for the day.
    """
    while True:
        arrival_time = input("What time did you arrive at work? (HH:MM): ")

        try:
            parts = arrival_time.split(':')
            if len(parts) != 2 or len(parts[1]) != 2:
                raise ValueError("Invalid time format. Please enter in HH:MM format.")

            arrival_hours, arrival_minutes = map(int, parts)

            return arrival_hours, arrival_minutes
        
        except ValueError:
            print("Invalid time format. Please enter in HH:MM format.")

def get_break():
    """
    This function finds out how long/ if you took a break.
    """

    while True:
        try:
            break_time = input("How long was your break? (Minutes): ")

            if int(break_time) < 0:
                print("Break time cannot be negative. Please enter a valid time.")
                continue
            
            return int(break_time)
        
        except ValueError:
            print("Invalid input. Please enter a valid positive integer.")
        return None