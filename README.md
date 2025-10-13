[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/A2XMx1Wt)
# Online Poker in Rust

## Description

This project implements a simplified online version of **Texas Hold’em poker** entirely in **Rust**, featuring a **command-line interface (CLI)** for both the server and player clients. If time permits, I will attempt to create a simple web UI. The goal is to build a small but complete multiplayer system where multiple users can connect to a shared server, join a virtual table, and play interactive rounds of poker in real time.

The game architecture cleanly separates the **core game logic** — including deck management, dealing, hand evaluation, and betting flow — from the **network layer**, which uses asynchronous Rust (`tokio`) to manage multiple TCP connections concurrently. Each player interacts through a text-based CLI (for now) that displays their cards, turn options, and round results, providing a simple yet fully interactive experience.

This project demonstrates **modular system design**, **concurrent networking**, and **idiomatic Rust programming** practices. It serves as a practical example of how distributed multiplayer games can be implemented efficiently using Rust’s strong safety guarantees and asynchronous runtime.

## Installation

TODO: how to compile and install your project. This can be a trivial `cargo` command, but you may provide additional setup instructions, if needed. The goal here is to make sure that the instructor can compile/install and setup your project.

## How to use

TODO: describe how to use you project after compilation, installation and setup. Show some example use-cases if these are relevant.
