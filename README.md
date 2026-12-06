# rust-cli-tools - Linux CLI Tools in Rust

A collection of classic Linux command-line utilities reimplemented from scratch in Rust. 

Each utility is built in two distinct phases:
1. **Base Version:** Core functionality working end-to-end using minimal dependencies (`std::env::args`, basic I/O, happy-path execution).
2. **Final Version:** Production-grade CLI behavior including proper flag/argument parsing (`clap`), custom error handling and exit codes (`0`, `1`, `2`), `stdin` pipe support, `BrokenPipe` handling, non-UTF-8 byte safety, and buffered I/O optimizations (`BufReader` / `BufWriter`).

---

## Implementation Progress

### Tier 1: Stream & Text Filters
| Command | Base Version | Final Version |
| :--- | :---: | :---: |
| `cat` | [ ] | [ ] |
| `head` | [ ] | [ ] |
| `tail` | [ ] | [ ] |
| `wc` | [x] | [ ] |
| `tac` | [ ] | [ ] |
| `nl` | [ ] | [ ] |
| `tee` | [ ] | [ ] |

### Tier 2: Search & Text Transformation
| Command | Base Version | Final Version |
| :--- | :---: | :---: |
| `grep` | [ ] | [ ] |
| `cut` | [ ] | [ ] |
| `tr` | [ ] | [ ] |
| `uniq` | [ ] | [ ] |
| `sort` | [ ] | [ ] |
| `paste` | [ ] | [ ] |
| `comm` | [ ] | [ ] |

### Tier 3: Filesystem & Metadata
| Command | Base Version | Final Version |
| :--- | :---: | :---: |
| `ls` | [ ] | [ ] |
| `find` | [ ] | [ ] |
| `du` | [ ] | [ ] |
| `tree` | [ ] | [ ] |
| `stat` | [ ] | [ ] |
| `cp` | [ ] | [ ] |
| `mv` | [ ] | [ ] |
| `rm` | [ ] | [ ] |
| `mkdir` | [ ] | [ ] |
| `touch` | [ ] | [ ] |

### Tier 4: Process & System Inspection
| Command | Base Version | Final Version |
| :--- | :---: | :---: |
| `ps` | [ ] | [ ] |
| `kill` | [ ] | [ ] |
| `watch` | [ ] | [ ] |
| `which` | [ ] | [ ] |
| `env` | [ ] | [ ] |
| `uptime` | [ ] | [ ] |

---

## Project Structure

Each tool can live as an independent binary target inside `src/bin/`:

```text
rcoreutils/
├── Cargo.toml
├── README.md
└── src/
    └── bin/
        ├── cat.rs
        ├── wc.rs
        ├── grep.rs
        └── ls.rs
```

### Running a Specific Utility

```bash
# Run a tool directly via Cargo
cargo run --bin wc -- -l README.md

# Build optimized release binaries
cargo build --release
./target/release/wc -l README.md
```

---

## Definition of Done

- [x] **Base Version:** Core logic works on standard valid file inputs and prints expected output to `stdout`.
- [ ] **Final Version Checklist:**
  - [ ] Accepts input from both file paths and `stdin` (`-` or no file args) for pipeline compatibility (`cat file | tool`).
  - [ ] Supports standard short and long CLI flags (`--help`, `--version`, tool-specific flags).
  - [ ] Returns POSIX-compliant exit codes (`0` success, `1` operational/no-match, `2` usage/I/O error) and prints diagnostics to `stderr`.
  - [ ] Handles `io::ErrorKind::BrokenPipe` gracefully without panicking when piped into `head` or `less`.
  - [ ] Uses `BufReader` and `BufWriter` with locked `stdin`/`stdout` handles for high-throughput I/O.
  - [ ] Handles non-UTF-8 file paths (`OsStr`) and raw byte streams safely where applicable.
