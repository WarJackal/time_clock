# GUI Time Clock Calculator
## What is it?
This is a calculator that was designed to be used with the UKG time clock system to ensure you never go over 40 hours.

## What is different about this branch
This branch has less confusing logic behind the code better notes and most importantly a GUI.

## How does it work?
Simple so glad you asked let's start with the basics. Firstly you will want to have you time system pulled up.

### Arrival Time
This is simply the time you arrived. You can input it as a whole number for or with a colon. 
Whole numbers should be pretty simple if you type `6` the system would assume you arrived at 6am. If you type `6:37` then
the system will assume you arrived at 6:37 (simple so far).

### Time Over
This one is where things get a little trickier. If you know how many minutes over you can input just the minutes, by prefixing it
with a colon like `:35` this will read as 35 minutes. You can also input whole numbers an input of `1` would be read as 1 hour. In the
UKG system it will give you a number under calc details like `33.36` if you have an 8 hour shift your input would be `1.36` (Shift length + total hours = 40 subtract what's left.

### Shift Length
This is simply how long your shift is, if it's an 8 hour scheduled shift you can insert `8`. If the shift is 6 hours and 45 minutes you can insert it
as `6:45`. You can also use decimals like `8.5` for an 8 hour and 30 minute shift- but that gets confusing and I don't recommend it. If you shift is
less than an hour first of all I have many questions, but second you can input it with a prefix of `:` such as `:45` for a 45 minute shift.

### Break Duration
This one is measured in **minutes** be default. This is the only one measured in minutes if you break was 33 minutes you would input `33`, if
your break was 1 hour you would input `60`. This also accepts decimals UKG will also tell you how long your break was in a decimal for example 0.65
the input would simply be of course `.65` or `0.65`. If your break is longer than an hour you can input it either in minutes like `90` (for 90 minutes,
with a decimal like this `1.27` (for 1 hour and .27 minutes), or with a colon like `1:31` (for 1 hour and 31 minutes).

## Are the cli versions dead?
Going forward I will only be updating the GUI version as of this time. I will be making a Python GUI version eventually as well. 

## Future plans
I plan on cleaning up the GUI to make it look at least a little cleaner, setting minimum, and maximum sizes.
*I have no plans for a mobile app at this time.*
