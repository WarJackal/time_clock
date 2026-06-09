# This is a simple calculator for the UKG time clock system the system
The system uses decimals, which can be hard to look at, making it hard to determine what time you would hit 40 hours at.

## Overage
Usage is simple, start by inputting how many hours you would be over based on your current shift length. 
Example: 8-hour shifts, UKG says your total hours are 33.27 hours, input would be `1.27`. (Shift length + total hours should always equal 40, subtract the difference.)

## Shift Length
The second input should be the shift length, should be the total number of hours. Examples: `8`, `10`, `16` 
If your shift isn't exactly an hour, you can add minutes by using a colon. Note `8:30` would be seen as 8 hours and 30 minutes. Example inputs: `8:30`, `6:15`, `16:30`

## Arrival time
The third input should be what time you clocked it. Examples: `5:50` , `7:31` , `8:15`

## Break Time
The last input should be the break you took in hours by default. 1 hour = `1` . Examples for minutes: `:30` , `.47`, `:60` , `1.20`

## The differences from main
This branch migrates the whole project to the rust programming language. The idea was to be able to turn this into an executable to distribute to others easier.
Currently this project lacks a gui, you may notice this project contains the Iced library. It's something I have been working diligently to learn in order to finalize the project.

## Is the Python version dead?
Short answer-no, I will be still working on the Python version to make a gui for the app using tkinter, and continuing to fix bugs.
