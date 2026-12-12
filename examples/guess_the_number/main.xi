Import Standard Library
---
Create a function that takes two numbers, SECRET and GUESS.
    If GUESS is smaller than SECRET, return the text "Too low!".
    If it is larger, return "Too high!".
    If they are equal, return "You got it!".

Example: 50, 20 gives "Too low!".
Example: 50, 70 gives "Too high!".
Example: 50, 50 gives "You got it!".

Create a function called main that takes no arguments.
    Pick a random secret number from 1 to 100.
    Print "I'm thinking of a number from 1 to 100."

    Repeat until the player guesses the number:
        Print "Your guess: " without starting a new line, and read a line from the player.
        If there is no more input, print a new line and "Bye!", and end the program.
        If the line is not a whole number, print "That's not a number." and ask again. It doesn't count as a guess.
        Compare the guess with the secret number using the function above and print the text it returns.

    At the end print "Guesses: " and the number of guesses on the same line.
---
