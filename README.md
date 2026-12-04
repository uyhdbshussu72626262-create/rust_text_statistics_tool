# Project info

## program-name

RS-text-tool

## Introduction

A basic CLI-based text statistics tool.
suitable as a reference program for learning
the basics of Rust.

## function

count the number of characters,words,and lines
in the text, as well as the frequency of each
word and the number of unique words

## features

- stop words filter
- calculating program execution time

## Tech Stack

Language : Rust
Build tool : Cargo

## Project structure
```txt
rs_text_statistics
├── Cargo.lock
├── Cargo.toml
├── README.md
├── src
│ ├── data
│ │ ├── mod.rs
│ │ └── stop_words.rs
│ └── main.rs
└── target // .gitignore
```

## Requirements

- Linux / Windows / MacOS
- Cargo
- Rust 1.70

## Installation

- Clone the repository

git clone https:://github.com/

enter the Project directory

- build
  cargo build --realease

- run
  cargo run --realease
