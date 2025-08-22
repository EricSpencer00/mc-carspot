# Parking Spot Online Optimization Simulation (Rust)

This project simulates the online parking spot selection problem with switching costs, inspired by real-world street parking dynamics. It allows you to experiment with different policies (e.g., threshold, always stay, always move) and observe their performance over time.

## Problem Description
- You park your car on a street with multiple spots at varying distances.
- Over time, closer spots may become available, but moving your car incurs a cost.
- The goal is to minimize your total cost, which is a combination of walking distance and moving effort, over a time series of parking events.

## Features
- Configurable number of spots, walking cost, and move cost
- Randomized spot availability (using `rand`)
- Pluggable policies (threshold, always stay, always move)
- Cost tracking and summary output

## Getting Started

1. **Build and run:**
   ```sh
   cargo run --release
   ```

2. **Modify parameters:**
   Edit `src/main.rs` to change simulation parameters or policies.

## Extending
- Add new policies (e.g., dynamic programming, RL)
- Add statistics or plots (export CSV for Python plotting)
- Model more realistic spot availability

## References
- Online optimization with switching costs
- Metrical task systems, k-server problem
- Threshold policies for online decision making

---

Rust crates used:
- `rand` for randomness

---

*Created for studying online decision problems in parking scenarios.*
