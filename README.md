# parser

Parser combinators for [Faun](https://github.com/faun-lang/faun): small
functions that each read a piece of text, combined into a parser for a whole
format, with errors that give the position and what was expected.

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

Faun can't store functions, so a parser is a function that you call, and you
parse a sequence by calling one after another. `?` stops at the first failure,
and a later step can use a value that an earlier one read.

`token` and `spaces` have no useful value, so they return only the input and you
can chain them: `input.token("(")?.spaces().int()?`.

An input is an ordinary value, so you can keep an earlier one. Use it to look
ahead, by parsing from it again, or to report an error at that position.

Once a parser in a choice has read something, the other alternatives aren't
tried, as in Elm and Parsec. If there is a mistake inside a group, the error is
about that mistake. Use `attempt` to try the other alternatives anyway.

An error lists everything that could have come next. That includes anything that
would have continued a repetition, so for a list of numbers, `[1 2]` gives
"expected `,` or `]`".

Use `rejected` for text that has the right form but is wrong, such as a name
with no value. A choice doesn't try other alternatives after it, so your message
is the one shown, unless the parser is inside `attempt`.

To keep state, pass it as a parameter. The calculator passes its bindings to
each parser that reads them.

Functions such as `take_while` test one byte at a time, so you can also parse
formats that aren't UTF-8. Columns in errors still count characters.

The library only skips spaces when you ask it to. Skip them after each token, as
the examples do, and each parser starts at the next token.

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
