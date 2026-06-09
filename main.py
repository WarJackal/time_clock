import os
import calculate
import get_info
from datetime import date

TODAY = date.today()

def main():
    print("Thank you for using the time calculator!")
    leave_time, overage_hours, overage_minutes, arrive_time = calculate.leave_time()
    print("You will be leaving at:", leave_time)
    print(
        f"""
Email for today:
On {TODAY}, I have an overage of {overage_hours} hours and {overage_minutes} minutes, and arrived at {arrive_time}.
"""
    )
main()
