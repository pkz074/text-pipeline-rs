# Text Pipeline (Rust CLI)

A small Rust command-line tool that reads text input and applies a sequence of transformations in a pipeline.

---

## Overview

`text-pipeline` allows you to process text line-by-line using composable transformations such as trimming, changing case, adding prefixes/suffixes, and replacing substrings.

The transformations are applied in the order they are provided via CLI arguments.

---

## Example Usage

### Basic pipeline

```bash
printf "  hello\n  rust\n" | cargo run -- trim upper
```

Output:

```
HELLO
RUST
```

---

### Using configurable transforms

```bash
printf "finish resume\napply to jobs\n" | cargo run -- prefix:"TODO: " upper
```

Output:

```
TODO: FINISH RESUME
TODO: APPLY TO JOBS
```

---

### Replace and suffix

```bash
printf "learn rust\n" | cargo run -- replace:rust:Rust suffix:"!"
```

Output:

```
learn Rust!
```

---

## Supported Transformations

* `trim`
  Removes leading and trailing whitespace

* `upper`
  Converts text to uppercase

* `lower`
  Converts text to lowercase

* `prefix:<value>`
  Adds text to the beginning of each line

* `suffix:<value>`
  Adds text to the end of each line

* `replace:<from>:<to>`
  Replaces all occurrences of `<from>` with `<to>`

---

## Error Handling

Invalid commands are handled gracefully:

```bash
cargo run -- banana
```

Output:

```
Error: Unknown transform 'banana'
```

---

## How to Run

Run with stdin:

```bash
printf "your text\n" | cargo run -- <transforms...>
```

Run tests:

```bash
cargo test
```

---

## Project Goals

This project was built to explore and understand core Rust concepts in a practical setting, including:

* Function pointers (`fn`)
* Closures (`Fn`, `FnMut`, `FnOnce`)
* Traits and trait-based design
* Dynamic dispatch (`Box<dyn Trait>`)
* Ownership and borrowing (`String` vs `&str`)
* Error handling with `Result`
* CLI argument parsing
* Composition of behavior at runtime

---

## Design Notes

The pipeline evolved through multiple stages:

1. **Function-based pipeline** using `Vec<fn(...)>`
2. **Closure-based pipeline** allowing captured configuration
3. **Trait-based pipeline** using `Box<dyn Transform>` for extensibility

The final design uses trait objects to allow heterogeneous transformations to be stored and executed dynamically.

---

## Possible Improvements

* Add `--help` command
* Support reading from files
* Support writing to files
* Add regex-based transformations
* Add filtering (e.g., `filter:<word>`)
* Benchmark different pipeline implementations
* Compare static vs dynamic dispatch performance

---

## Summary

This project demonstrates how to build a flexible and extensible text processing pipeline in Rust using idiomatic patterns and strong type guarantees.
