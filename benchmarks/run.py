"""Compares the examples with the same grammars in winnow."""

import json
import pathlib
import random
import re
import subprocess
import time

HERE = pathlib.Path(__file__).parent
BUILD = HERE / "build"


def sums(count):
    chance = random.Random(7)

    def written(depth, names):
        if depth == 0 or chance.random() < 0.2:
            return chance.choice([str(chance.randint(0, 99)), *names])
        if chance.random() < 0.3:
            return f"{chance.randint(2, 9)} * ({written(depth - 1, names)})"
        left, right = written(depth - 1, names), written(depth - 1, names)
        shape = chance.choice(["{} {} {}", "({} {} {})"])
        return shape.format(left, chance.choice("+-"), right)

    lines = []
    for _ in range(count):
        line = f"let x = {written(1, [])}; let total = {written(1, ['x'])}; "
        line += written(4, ["x", "total"])
        if chance.random() < 0.01:
            line += chance.choice([" +", ")", " 7", " * * 2", " + unknown"])
        lines.append(line + "\n")
    return "".join(lines)


def document(count):
    chance = random.Random(7)
    return json.dumps(
        [
            {
                "id": index,
                "name": chance.choice(["Ada Lovelace", "Zoë", 'Grace "Amazing" Hopper']),
                "score": round(chance.uniform(-1000, 1000), 3),
                "active": chance.random() < 0.5,
                "manager": None,
                "tags": chance.sample(["red", "green", "blue", "line\nbreak"], 2),
            }
            for index in range(count)
        ],
        ensure_ascii=False,
        indent=1,
    )


def output(command, text):
    return subprocess.run(command, input=text, capture_output=True, check=True).stdout


def instructions(program, text):
    command = ["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null", program]
    done = subprocess.run(command, input=text, capture_output=True, check=True)
    return int(re.search(rb"Collected : (\d+)", done.stderr).group(1))


def seconds(program, text):
    def once():
        start = time.perf_counter()
        output([program], text)
        return time.perf_counter() - start

    return min(once() for _ in range(7))


def main():
    BUILD.mkdir(exist_ok=True)
    manifest = HERE / "rust/Cargo.toml"
    target = ["--target-dir", BUILD / "rust"]
    subprocess.run(["cargo", "build", "-q", "--release", "--manifest-path", manifest, *target], check=True)
    sources = {"calculator": HERE / "calculator.fn", "json": HERE.parent / "examples/json.fn"}
    inputs = {"calculator": sums, "json": document}
    for name, source in sources.items():
        ours, theirs = BUILD / name, BUILD / "rust/release" / name
        subprocess.run(["faun", "build", f"--output={ours}", source], check=True)
        small, large = (inputs[name](count).encode() for count in (2_000, 100_000))
        assert output([ours], large) == output([theirs], large), name
        counts = instructions(ours, small) / instructions(theirs, small)
        times = seconds(ours, large) / seconds(theirs, large)
        print(f"{name}: {counts:.2f} times the instructions, {times:.2f} times the time")


main()
