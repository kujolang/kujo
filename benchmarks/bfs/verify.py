"""Independent oracle and source assembly. No calls from the timed solver."""

import hashlib
import json
from collections import deque
from pathlib import Path

F = Path("fixtures")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def reference(graph, start, goal):
    parents = {start: start}
    fifo, trace = deque([start]), []
    while fifo:
        v = fifo.popleft()
        trace.append([v, parents[v]])
        if v == goal:
            route = deque([v])
            while route[0] != start:
                route.appendleft(parents[route[0]])
            return trace, list(route)
        for w in graph[v]:
            if w not in parents:
                parents[w] = v
                fifo.append(w)
    return trace, []


def encode(graph, start, goal, count):
    return f"{len(graph)} {start} {goal} {count}\n" + "".join(
        " ".join(map(str, [len(row), *row])) + "\n" for row in graph
    )


def canonical():
    maze = F / "maze.txt"
    assert (
        digest(maze)
        == "fcc33d15f1068fbb2ea99c47276bd0fc0c603ab5694235423430de8ae1636718"
    )
    rows = maze.read_text().splitlines()
    graph = [
        [
            11 * (y + dy) + x + dx
            for dx, dy in [(0, -1), (0, 1), (-1, 0), (1, 0)]
            if rows[2 * y + 1 + dy][2 * x + 1 + dx] == "."
        ]
        for y in range(9)
        for x in range(11)
    ]
    data = encode(graph, 5, 93, 250000)
    assert (
        hashlib.sha256(data.encode()).hexdigest()
        == "d5cbc269cef86d10e8552c54d0c651f52790ca41861a8737bb7f454aa9243bf0"
    )
    trace, path = reference(graph, 5, 93)
    assert len(trace) == 97 and path == [
        5,
        4,
        3,
        2,
        13,
        12,
        11,
        22,
        23,
        34,
        45,
        46,
        35,
        36,
        37,
        38,
        27,
        28,
        29,
        40,
        51,
        52,
        63,
        74,
        73,
        84,
        83,
        82,
        81,
        92,
        93,
    ]
    for name, content in [
        ("input.txt", data),
        ("expected-trace.json", json.dumps(trace) + "\n"),
        ("expected-path.json", json.dumps(path) + "\n"),
    ]:
        file = F / name
        if not file.exists():
            file.write_text(content)
        assert file.read_bytes() == content.encode()
    return graph


def program(track, graph, start, goal, count, warm=1000):
    args = f"graph, blank, {start}, {goal}"
    return (
        Path(f"kujo/{track}.kujo").read_text()
        + f"""
let graph := {graph}
let blank := {[-1] * len(graph)}
print(solve({args}, true))
batch({args}, {warm})
batch({args}, {count})
"""
    )


if __name__ == "__main__":
    print(program("fixed", canonical(), 5, 93, 10, 2))
