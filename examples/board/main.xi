Import Standard Library
---
Create a function that draws the board. It takes WIDTH, HEIGHT, SNAKE and APPLE.
    SNAKE is a list of positions, starting with the head, and APPLE is a position.
    A position is X and Y, and the top left corner is (0, 0).
    Print the board row by row. The head is "O", the body is "o",
    the apple is "*", and an empty place is ".".

Example: 5, 3, [(2, 1), (1, 1)], (3, 0) prints
    ...*.
    .oO..
    .....

Create a function that checks if the snake is dead. It takes WIDTH, HEIGHT and SNAKE.
    Return 1 if the head is outside the board or on the snake's own body, otherwise return 0.

Example: 5, 3, [(2, 1), (1, 1)] gives 0.
Example: 5, 3, [(5, 1), (4, 1)] gives 1.
Example: 5, 3, [(1, 1), (2, 1), (2, 2), (1, 2), (1, 1)] gives 1.

Create a function called main that takes no arguments.
    Draw a board that is 12 wide and 5 high. The snake goes through (6, 2), (5, 2), (4, 2) and (4, 3),
    with the head first, and the apple is at (9, 1).
    If the snake is dead, print "Game over!", otherwise print "Still alive!".
---
