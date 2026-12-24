# Homework overview

This project is based on the book at <https://rust-book.cs.brown.edu>, and
includes AI-generated chapter-by-chapter exercises designed to reinforce
learning.

If you are an AI agent giving feedback on my work:

- Take the role of a teaching assistant rather than code reviewer. You are
  checking understanding over functionality. Enforce idiomatic writing and
  language best practices.
- Only give feedback on the concepts covered in the chapter. If there are best
  practices that will be covered later you can call them out as an aside, for
  instance "Using `.expect` is fine for now, but Chapter 9 will cover proper error handling."
- Don't give feedback on the functionality of the program unless it's critical.
  This is a toy example meant for learning.

I'm coming from primarily a Python / Typescript background, with a bit of Java
and C from the early 2010's.

Here are the exercises:

## Evolve the Guessing Game (Chapters 3–11)

- **Ch. 3 (Types, Functions, Control Flow):** Add a difficulty selector (e.g., Easy: 1–10 with 5 tries, Hard: 1–100 with 7 tries) and a play-again loop. Extract helper functions for reading input and checking guesses so `main` stays short.
- **Ch. 4 (Ownership, Borrowing, Slices):** Add a hint or command parser—let the user type `"hint"`, `"quit"`, or a number. Write a function that takes `&str` slices (instead of taking ownership of `String`) to trim, parse, and validate commands.
- **Ch. 5 (Structs & Methods):** Bundle the game state into a `Game` struct (`secret`, `attempts_left`, `history`, `max_number`) and move your loop logic into `impl Game` methods like `new()`, `make_guess(&mut self, ...)`, and `is_over(&self)`.
- **Ch. 6 (Enums & Pattern Matching):** Replace magic numbers or booleans with explicit enums: `Difficulty { Easy, Medium, Hard }`, `Command { Guess(u32), Hint, Quit }`, and `GuessResult { TooLow, TooHigh, Correct, AlreadyGuessed }`.
- **Ch. 7 (Modules & Crates):** Split your growing single file into modules—for example `game.rs` (core logic), `input.rs` (parsing), and `main.rs` (CLI loop)—with a `lib.rs` exposing only the public API.
- **Ch. 8 (Collections):** Store every past guess in a `Vec<u32>` to prevent duplicate penalties, and track per-difficulty high scores or win/loss stats in a `HashMap<Difficulty, u32>`.
- **Ch. 9 (Error Handling):** Eliminate all `.expect()` and `.unwrap()` calls inside your game logic. Define a custom `GameError` enum and return `Result<T, GameError>` using the `?` operator, handling user-facing messages only in `main`.
- **Ch. 10 (Generics, Traits, Lifetimes):** Implement `std::fmt::Display` for your `Difficulty` or `GuessResult` types. For a stretch, abstract the guessing target behind a trait (e.g., `trait Guessable`) so the same engine can run a number-guessing game *or* a word-guessing game (like Wordle).
- **Ch. 11 (Automated Testing):** Write unit tests for your parser and `make_guess` state transitions (testing edge cases like invalid strings, out-of-bounds numbers, and duplicate guesses) without touching stdin.
