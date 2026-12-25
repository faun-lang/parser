# Benchmarks

The two [examples](../examples) against the same grammars written with
[winnow](https://docs.rs/winnow), Rust's fast combinator library. Both sides
build the same values and report what was expected and where.

- `calculator` evaluates a file of lines, one in a hundred of them wrong.
- `json` parses a document into a tree and counts its values.

`python3 run.py` makes the inputs, checks that both print the same and writes
the ratios of their instructions and times. It needs `faun`, `cargo` and
`valgrind`.
