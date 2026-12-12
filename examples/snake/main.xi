Import Standard Library
---
// A position is X and Y, and the top left corner of the board is (0, 0).
// SNAKE is a list of positions, starting with the head.

Create a function that draws the board. It takes WIDTH, HEIGHT, SNAKE and the position of the APPLE.
    Print the board row by row, with a frame around it. The head is "O", the body is "o",
    the apple is "*", and an empty place is a space.

Example: 5, 3, [(2, 1), (1, 1)], (3, 0) prints
    +-----+
    |   * |
    | oO  |
    |     |
    +-----+

Create a function that turns the snake. It takes the current DIRECTION and the WANTED direction.
    A direction says how X and Y change in one step.
    Return the wanted direction, unless it points straight back. Then return the current one.

Example: (1, 0), (0, 1) gives (0, 1).
Example: (1, 0), (-1, 0) gives (1, 0).

Create a function that moves the snake. It takes SNAKE, DIRECTION and GROWS.
    Add a new head one step in the given direction. If GROWS is 0, remove the last part of the tail.
    Return the new snake.

Example: [(2, 1), (1, 1)], (1, 0), 0 gives [(3, 1), (2, 1)].
Example: [(2, 1), (1, 1)], (0, 1), 1 gives [(2, 2), (2, 1), (1, 1)].

Create a function that checks if the snake is dead. It takes WIDTH, HEIGHT and SNAKE.
    Return 1 if the head is outside the board or on the snake's own body, otherwise return 0.

Example: 5, 3, [(2, 1), (1, 1)] gives 0.
Example: 5, 3, [(5, 1), (4, 1)] gives 1.
Example: 5, 3, [(1, 1), (2, 1), (2, 2), (1, 2), (1, 1)] gives 1.

Create a function called main that takes no arguments.
    The board is 30 wide and 12 high. The snake starts in the middle, is 3 long and moves right.
    Put the apple in a random empty place. Clear the screen and draw the board.

    Every 120 milliseconds:
        If the player pressed an arrow key, turn the snake that way. If they pressed Q, end the game.
        Move the snake. If its head lands on the apple, it grows and the apple moves to a random empty place.
        If there is no empty place left, print "You win!" and end the game.
        If the snake is dead, end the game without drawing it.
        Draw the board in the same place as before, and "Apples: " with the number of apples eaten below it.

    At the end print "Game over!" below the board.
---
