import get_info

def minute_conversion(hours, whole_hours): # Lets try and only give one input split it and map an array this way the code is simpler
    return int(round((hours - whole_hours) * 60))

def leave_time():
    overage_hours, overage_minutes = get_info.get_overage()
    shift_hours, shift_minutes = get_info.get_shift_length()
    arrival_hours, arrival_minutes = get_info.get_arrival_time()
    break_time = get_info.get_break()

    arrive_time = f'{arrival_hours}:{arrival_minutes}'

    leave_minutes, extra_hours = leave_time_minutes(arrival_minutes, shift_minutes, break_time, overage_minutes)
    leave_hours = leave_time_hours(arrival_hours, shift_hours, extra_hours, overage_hours)
    
    leaving_time = f"{leave_hours:02}:{leave_minutes:02}"
    return leaving_time, overage_hours, overage_minutes, arrive_time


def leave_time_hours(arrival_hours, shift_hours, extra_hours, overage_hours):
    leave_hours = (arrival_hours + shift_hours + extra_hours) - overage_hours
    while leave_hours > 12:
        leave_hours -= 12
    return leave_hours


def leave_time_minutes(arrival_minutes, shift_minutes, break_time, overage_minutes):
    leave_minutes = (arrival_minutes + shift_minutes + break_time) - overage_minutes
    extra_hours = 0
    while leave_minutes > 59:
        extra_hours += 1
        leave_minutes -= 60
    while leave_minutes < 0:
        extra_hours -= 1
        leave_minutes += 60
    return leave_minutes, extra_hours


