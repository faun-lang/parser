# parser

Parser combinators for [Faun](https://github.com/faun-lang/faun): small
functions that each read a piece of text, combined into a parser for a whole
format, with errors that say what was expected and where.

```ruby
import parser {parse, Input, Parsed}

Point = {x: Int, y: Int}

point : Input -> Parsed(Point)
point(input) -> (
  (x, input) = input.token("(")?.spaces().int()?
  (y, input) = input.spaces().token(",")?.spaces().int()?
  Ok(({x, y}, input.spaces().token(")")?))
)

points : Input -> Parsed(List(Point))
points(input) -> input.many_separated(point, .token(" "))

expect parse("(3, -4) (0,1)", points) == Ok([{x: 3, y: -4}, {x: 0, y: 1}])
expect parse("(3; -4)", point).map_error(.message()) ==
  Error("expected `,` at line 1, column 3")
```

[`examples/point.fn`](examples/point.fn) is this program.
[`examples/calculator.fn`](examples/calculator.fn) has operators, precedence
and names, and [`examples/json.fn`](examples/json.fn) has a choice between
many forms. The [documentation](https://faun-lang.github.io/parser/) lists the
API.

## Decisions

- **A parser is a function, and a sequence is lines of code.** Faun passes
  functions and never stores them, so a parser is not a value to build. `?`
  already stops at the first failure, so there is no operator to learn for
  sequencing, and a step can use what an earlier one read.
- **Skipping returns the input alone.** `token` and `spaces` have no value
  worth naming, so they chain: `input.token("(")?.spaces().int()?`.
- **An input is a value.** An earlier one is still there to parse again,
  which is lookahead, or to report an error at, so neither needs a
  combinator.
- **A choice commits once a parser has read something,** as Elm's and
  Parsec's do. The error is then the mistake inside a group and not that no
  group was found, and no text is read again. `attempt` opts out.
- **An error lists all that could come next.** A repetition that ended says
  what would have continued it, so `[1 2]` expected "`,` or `]`".
- **`rejected` is for text of the right form that is wrong,** such as a name
  with no value. No choice moves on from it, so its message is not lost.
- **State is a parameter.** The calculator passes its bindings to each
  parser that reads them, so the library needs no notion of user state.
- **Text is bytes.** A test is of one byte, and formats that are not UTF-8
  can be parsed too. A column still counts characters.
- **Spaces are never skipped unasked.** Skip them after each token, as the
  examples do, and a parser always starts at something to read.

## Beside Rust's winnow

The time this library takes as a multiple of the time the same grammar takes
with [winnow](https://docs.rs/winnow), so below 1 is faster. The
[benchmarks](https://github.com/faun-lang/benchmarks) repository has the
programs, in `libraries/parser`. Rust is built with link-time optimization.

| Case                | Faun / Rust |
| ------------------- | ----------- |
| Lines of arithmetic | 1.1x        |
| A JSON document     | 1.3x        |

## How to add to your project

Each [release](https://github.com/faun-lang/parser/releases)'s notes give the
line to add to your package's `uses`.

## Releasing

Push a version tag. The release workflow tests the library, bundles it,
publishes the bundle on the tag's release, and publishes the documentation to
GitHub Pages. A breaking change raises the minor version, and anything else the
patch version.

## License

[Zero-Clause BSD](LICENSE), as Faun is.
