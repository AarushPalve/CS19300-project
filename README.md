# CS19300 project
Contains my personal projects required for Purdue CS 19300 | a command line program to help users learn how to count cards.

### Project Goal
Create a Blackjack simulater/training program that helps people learn how to count cards and practice their skills via the Hi-Lo system
## Tech Stack
* Rust
* Macroquad for GUI
* Git for version control

## MVP Scope
* Full gameplay simulation utilizing a standard 52-card deck.
* Ability to configure and play with a varying number of decks.
* Live updates of the card count using the Hi-Lo counting system (toggelable).
* Some tracker displaying how much of the deck is left 

## Future Plans
* Exercises to help players memorize the count and learn optimal play lines.
* 2d gui
* Tools to simulate betting strategies
* Simulate betting money
* Detailed statistics and progress tracking metrics for user improvement over time.
* Common blackjack side bets including Insurance, Perfect Pairs, and 21+3.
* Display statistical player edge based on the current count.
* Competitive ranking system to compare tracking efficiency and scores with other players worldwide.
###Setup
1. Install Rust:
 - windows: https://rustup.rs/
 - mac/linux: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
2. Intall and clone the repo:
- git clone https://github.com/AarushPalve/CS19300-project.git
- cd CS19300-project
3. Install dependencies:
- cargo add macroquad
- cargo add rand
3. cargo run in the terminal
