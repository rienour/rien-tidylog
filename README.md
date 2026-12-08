# Rien Tidylog

This is a project for creating a basic logging application focused on improving my basic Rust understanding, prioritizing the standard library.

## Motivation and Goals

This project is to create a non-tutorial, problem solving solution to focus on working in Rust with something that could be practical in some form for utilization.

Some primary goals:

- Work in a unfamiliar medium from majority of professional experience
- Getting more familiar with the modularization with Cargo
- Improve working with the `Result` type over unwrapping constantly
- Solve problems commonly relied on through external dependencies

## Prerequisites

The only prerequisite to run the project is the common tool chain for [Rust](https://rust-lang.org/) through Cargo.

## Takeaways

- Implementing good error logic earlier will benefit debugging, notably during refactors and larger additions
- Keeping more minimal inputs for more "external" facing aspects, similar to the `impl AsRef<str>` researched for handling more general inputs than strings
- Investigating implementing a registry over the match statements could help with scalability/expandability; however, the current implementation is suitable for basic individual use

## Future Considerations

- Look at handling single file operations when a multiple applications can interact with the same file
- Creating a multi-create repository for different aspects to increase the flexibility of the individual components
- Introduce crates to help improve some of the data presentation, notably related to the timestamps

## AI (LLM) Disclosure

For this project LLMs were used solely for code reviews to help find new ways to implement things I didn't immediately see when working on the implementation reading documentation or Stack Overflow posts. While it would be significantly faster to allow an LLM to implement the application or write code, the priority is challenging myself to refine the skills in the language to prepare working with LLMs on Rust code in the future.

LLMs were never presented the entire code base and only were provided with particular functions worked on to prevent giving more information than desired for the reviews. ChatGPT was the only LLM utilized in the browser. The LLM had no file system access.
