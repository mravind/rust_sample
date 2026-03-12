# Rust sample program

A small sample demonstrating basic Rust: functions, `Option`, pattern matching, iterators, and CLI args.

## Prerequisites

Install Rust with [rustup](https://rustup.rs):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Build and run

```bash
cargo run
```

With an optional name:

```bash
cargo run -- Alice
```

## Example output

```
Hello, world of Rust!

Sum of [1, 2, 3, 4, 5] = 15
Fibonacci: 
0 1 1 2 3 5 8 13 21 34 

Hello, Alice!
```

## Upload to GitHub

1. **Create a new repository** on GitHub: https://github.com/new  
   - Name it e.g. `rust_sample` (or leave "Initialize with README" unchecked).

2. **Add your GitHub identity** (if not set):
   ```bash
   git config --global user.name "Your Name"
   git config --global user.email "your-email@example.com"
   ```

3. **Add the remote and push** (replace `YOUR_USERNAME` with your GitHub username):
   ```bash
   cd /home/ting/rust_sample
   git remote add origin https://github.com/YOUR_USERNAME/rust_sample.git
   git push -u origin main
   ```
   If you use SSH: `git remote add origin git@github.com:YOUR_USERNAME/rust_sample.git`
