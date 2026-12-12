<h1 align="center"><img src="assets/logo.svg" alt="Xion" width="420"></h1>

> User -> LLM -> Bytecode Programming Language

An AI-first programming language, designed for fast development without compromising on performance.

> **Xion is only an idea, and for now just a concept.** It's an experiment to find out whether an LLM can be the compiler, not a language
> you should use for real work. Expect things to break, change or turn out to be wrong.

## The idea

In the 70s and 80s, the shift from writing assembly by hand to using the first interpreters and high-level languages was so huge that
assembly developers were shocked and couldn't believe in it. They were saying things like "that's not gonna work" and "who's going to read
all that machine-generated garbage?"

Now, in the era of LLMs, the same thing is happening again. In just a few months, we've gone from crafting most of our code by hand to
generating it. It's also bringing new people into programming, just like the first interpreters did. Anyone could write code for the C64,
even kids.

So what if, instead of asking AI to generate a whole project that is hard to understand and tough to maintain, we created a programming
language that shrinks the distance between a person and their computer even further? The interpreters of the retro era let everyone create
their own games. Let's make code even more human-readable and, instead of handing it to an interpreter, give it to an LLM that generates
the most optimized bytecode ever created.

AI can now understand bytecode and find the best ways to optimize it, learn the specifics of a CPU in seconds, and work out the best way to
allocate memory on your computer. So why not just write the instructions in a language you can find in any book, and leave the magic to the AI?

Vibe coding may turn out to be just a temporary solution: a stage we need to go through to work out a natural way for programmers and
machines to communicate. LLMs can be very useful here, because they let us discover that language by using it, instead of designing it up
front.

That's the idea behind Xion: write fast, run faster.

### Isn't that just vibe coding?

Writing feels the same: you say what you want in plain language, and an LLM creates the code. The difference is what happens next.

|                           | Vibe coding                                  | Xion                                             |
|---------------------------|----------------------------------------------|--------------------------------------------------|
| What you keep             | the generated code, while the chat is lost   | your own text, `main.xi`                         |
| What you change           | code that you didn't write                   | a sentence in your program                       |
| When something is unclear | the LLM often guesses                        | it should be a compile error with a line number  |
| How you know it works     | you try it out                               | examples are checked every time it compiles      |

In vibe coding, the prompt is disposable. **In Xion, the prompt is the program.**

### Isn't that just Python?

Python didn't win because its programs are fast. It won because people write them faster, and they pay for that with slower programs. Xion
tries to avoid the trade: you write something even simpler than Python, and it still runs as machine code.

There is a price, though. Python code means exactly what it says, while a sentence can mean several things. That's why examples, the lock
file and compile errors for unclear sentences matter more in Xion than the speed of the generated code.

So far, this is a promise and not a proven fact. The longest Xion program, a game of Snake, fits on one page. Nobody knows yet if 50 pages of `.xi`
would stay readable, or turn into the same mess, only in English.

## The specifics

Here's a `main.xi` file that you can run with `xion run main.xi` or compile with `xion compile main.xi`:

```
Import Standard Library.
---
Use files 1.xi, 2.xi // just example files.
---
Create a function that takes two arguments, X and Y.
    Add X to Y and return the result.

Create a function called main that takes no arguments.
    Call the function you've just created with two arguments, X and Y. X is 4, Y is 5.
    Print the value returned by the function.
---
```

Everything after `//` is a comment. Functions can also have examples. They are part of the program, and code that doesn't satisfy them won't compile:

```
Create a function that takes two arguments, X and Y.
    Add X to Y and return the result.

Example: 4, 5 gives 9.
Example: -1, 1 gives 0.
```

There are three kinds of examples, depending on what the function does:

| Example                                   | The function               |
|-------------------------------------------|----------------------------|
| `Example: 4, 5 gives 9.`                  | returns a result           |
| `Example: [3, 1, 2] becomes [1, 2, 3].`   | changes what it was given  |
| `Example: 3 prints "***".`                | prints something           |

Values can be whole numbers, texts, positions such as `(2, 1)`, and lists of numbers or positions. Longer output goes below the example, so
you can simply draw what should appear on the screen:

```
Example: 5, 3, [(2, 1), (1, 1)], (3, 0) prints
    ...*.
    .oO..
    .....
```

## The backend

The LLM is the compiler, and everything around it is there to check its work. That part is written in Rust, with the help of Claude Code:

```
main.xi -> LLM -> WebAssembly text (WAT) -> validation -> examples -> executable
```

| Part            | What it does                                                                                    |
|-----------------|-------------------------------------------------------------------------------------------------|
| **Rust**        | The language everything around the LLM is written in.                                           |
| **Claude**      | The compiler itself: it turns Xion into WebAssembly.                                            |
| **WebAssembly** | The bytecode. It has a text format that LLMs can write, and it can be validated before it runs. |
| **Wasmtime**    | Validates the bytecode and runs it in a sandbox, with no access to the system.                  |

How a program is compiled:

1. Xion reads the skeleton of the program: sections, imports, functions and examples. Mistakes here are reported right away, without
   calling the LLM.
2. The LLM turns the whole program into one WebAssembly module. If a sentence is ambiguous or refers to something that doesn't exist, it
   reports a compile error with the line number instead of guessing.
3. The module is validated and has to pass all the examples. If it doesn't, the error goes back to the LLM, which gets up to three chances
   to fix it.
4. The result is saved in `main.lock.wat`, next to the program. Until the program changes, Xion uses that file and doesn't call the LLM, so
   the program starts in milliseconds and always behaves the same.

`xion compile main.xi` makes an executable called `main`, which you start with `./main`. It contains both the program and Wasmtime, so it
runs on computers without Xion, as long as they have the same system and processor type. With `--wasm` you get a plain `main.wasm` instead.
It also runs in other environments that support WASI, such as Node.js, unless the program reads single keys or waits, because WASI has no
simple way to do that.

To build Xion, you need Rust and the `claude` CLI, logged in:

```
cargo install --path .
xion run examples/hello_world/main.xi
xion run examples/snake/main.xi
```

It works on Linux, and should work on macOS.

The Standard Library can print, read lines and single keys, tell the time, wait and generate random numbers. There's nothing to learn by
heart: you just write "if the player pressed an arrow key" or "every 120 milliseconds".

What's missing: there are no files, network or graphics, and changing one sentence recompiles the whole program, which takes about two
minutes for Snake. Correctness is only as good as the examples. Functions without them are not checked by anything, and Xion warns about them.

## The experiment

Can an LLM generate correct and fast bytecode at all? The code in `experiment/`, written with the help of Claude Code, is a test that
checks exactly that:

1. Every program in `experiment/tasks/` describes one function in plain English and ends with a few examples. The argument types are
   inferred from the examples, and the generated code has to pass them.
2. Claude, called through the `claude` CLI with all tools turned off, compiles the program to WebAssembly. If the module is invalid or
   fails an example, the error goes back to Claude, which gets up to three chances to fix it.
3. Accepted code then faces hidden tests that Claude never sees. They compare it with a reference written in Rust
   (`experiment/baseline/`), which reveals silent bugs: code that passes its examples but is still wrong.
4. Correct code is benchmarked against the same reference, also compiled to WebAssembly.
5. The generated code is saved in `experiment/out/` and reused until the program, the prompt or the model settings change.

To run it, you need Rust with the `wasm32-unknown-unknown` target and the `claude` CLI, logged in:

```
cd experiment
cargo run --release                        # all programs
cargo run --release -- --task sort_list    # just one
cargo run --release -- --rust              # let the LLM write Rust instead of WebAssembly
cargo run --release -- --compare           # time the two against each other
```

### The results

The main run: 20 programs, each compiled once by Claude Opus 5.5 at medium effort, on an AMD Ryzen 7 3700X (December 2026).

- **20 of 20 programs were correct on the first attempt.** No repairs were needed.
- **There were no silent bugs.** All 3,671 hidden test cases passed.
- **The median speedup over the Rust reference was 26x**, counting the 17 programs that run long enough to measure.
- Compiling took 20 minutes of model time in total, worth $2.91 at API list prices.

| Program | LLM (µs) | Reference (µs) | Speedup | What the LLM came up with |
|---|---:|---:|---:|---|
| `collatz` | 0.19 | 42,551 | 223,955x | a table of ready-made answers instead of any calculation |
| `is_prime` | 0.41 | 2,772 | 6,762x | strong probable prime test, exact in the allowed range |
| `count_primes` | 39 | 8,633 | 222x | counts primes without a full sieve |
| `palindrome` | 50 | 5,280 | 105x | SIMD comparison from both ends |
| `caesar` | 46 | 3,649 | 79x | SIMD, 16 letters at a time |
| `edit_distance` | 74 | 4,598 | 62x | bit-parallel algorithm with SIMD |
| `crc32` | 51 | 2,272 | 45x | SIMD polynomial folding, with a self-check at startup |
| `count_words` | 34 | 1,457 | 43x | SIMD, 64 bytes at a time |
| `count_distinct` | 199 | 5,175 | 26x | picks a byte map, a bitmap or a hash table, depending on the data |
| `inversions` | 1,154 | 11,080 | 9.60x | radix sort and counting instead of merge sort |
| `sort_list` | 601 | 2,092 | 3.48x | picks merge, counting or radix sort, depending on the data |
| `sum_list` | 11 | 26 | 2.39x | SIMD |
| `balanced` | 1,077 | 1,898 | 1.76x | SIMD scan that skips everything that is not a bracket |
| `max_subarray` | 58 | 96 | 1.67x | Kadane's algorithm from both ends at once |
| `evaluate` | 566 | 903 | 1.59x | ordinary parser with its own stack |
| `reverse_text` | 24 | 32 | 1.33x | SIMD, 64 bytes per step |
| `longest_increasing` | 2,404 | 2,272 | 0.95x | the same algorithm as the reference |
| `fibonacci` | 0.20 | 0.62 | too short to tell | fast doubling with precomputed tables |
| `parse_number` | 0.20 | 0.24 | too short to tell | ordinary parser |
| `add` | 0.21 | 0.21 | too short to tell | one instruction, nothing to improve |

The `collatz` table came from the model's memory, so it was also checked separately for every N from 1 to 1,000,000. It is correct.

### Bytecode or algorithms?

The reference is plain, simple Rust, while the LLM was told to make its version as fast as it could. So was it the bytecode that won, or just
better algorithms? To find out, the same model got the same 20 programs, the same effort and the same hidden tests, but had to write Rust.
Both versions run as WebAssembly, and SIMD was allowed in both.

|                                | Writes WebAssembly | Writes Rust |
|--------------------------------|-------------------:|------------:|
| Correct on the first attempt   |              20/20 |       20/20 |
| Model time                     |             20 min |      12 min |
| Cost at API list prices        |              $2.91 |       $1.68 |
| Lines of code                  |              2,819 |       2,155 |

The 15 programs that run long enough to compare:

| Program | WebAssembly (µs) | Rust (µs) | Advantage of WebAssembly |
|---|---:|---:|---:|
| `palindrome` | 51 | 1,013 | 19.98x |
| `inversions` | 1,043 | 2,697 | 2.59x |
| `count_words` | 37 | 74 | 1.97x |
| `edit_distance` | 75 | 113 | 1.51x |
| `evaluate` | 553 | 822 | 1.49x |
| `count_distinct` | 196 | 259 | 1.32x |
| `caesar` | 46 | 61 | 1.31x |
| `reverse_text` | 24 | 30 | 1.24x |
| `balanced` | 979 | 1,120 | 1.14x |
| `sum_list` | 9.70 | 9.79 | 1.01x |
| `crc32` | 46 | 47 | 1.01x |
| `sort_list` | 601 | 591 | 0.98x |
| `longest_increasing` | 2,407 | 1,833 | 0.76x |
| `max_subarray` | 58 | 41 | 0.71x |
| `count_primes` | 43 | 29 | 0.68x |

- **It was mostly the algorithms.** Given the same freedom, the LLM's Rust also beat the reference by a wide margin.
- **Writing bytecode directly still came out ahead.** It was over 10% faster in 9 programs, over 10% slower in 3, and about the same in 3. The
  median advantage is 1.24x.
- **`palindrome` is an outlier.** The benchmark text happens to be perfectly symmetric, and only the WebAssembly version has a shortcut for
  that. The average advantage is 1.43x with it and 1.18x without it.
- **Rust was cheaper to generate, but not really more readable.** Fast Rust written by the LLM is full of `unsafe`, pointers and SIMD. In Xion,
  the part meant for people is `main.xi`, not the generated code.

So skipping the high-level language doesn't hurt correctness, and it seems to give somewhat faster code. It's a modest gain, not a
revolution.

### What these results don't prove

- **The difference may be partly luck.** Each program was written once in each language, and the two versions often use different algorithms.
  Several runs are needed to tell a real advantage from a lucky choice.
- **The programs are small and well known.** They are single functions of the kind found in many textbooks. Larger programs with unusual
  logic may go very differently.
- **Nobody is going to read this bytecode.** `sort_list` alone is 322 lines long, so the tests are the only safety net.

## License

Xion is open source, under the [MIT license](LICENSE).
