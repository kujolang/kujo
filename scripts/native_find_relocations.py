#!/usr/bin/env python3
"""Attribute Linux x86-64 RELATIVE loader work in a stripped Rust executable."""

import argparse
from bisect import bisect_right
from collections import Counter
import json
from pathlib import Path
import re
import struct
import subprocess


MAP_INPUT = re.compile(
    r"^ +(?:\.[^\s]+ +)?(0x[0-9a-f]+) +(0x[0-9a-f]+) +(.+\.(?:o|a\(.+\)))$"
)
LLD_INPUT = re.compile(
    r"^\s*([\da-f]+)\s+[\da-f]+\s+([\da-f]+)\s+\d+\s+(.+):\(\.[^)]*\)$"
)
RELATIVE = re.compile(r"^([\da-f]+) +[\da-f]+ +R_X86_64_RELATIVE +([\da-f]+)$")
SOURCE = re.compile(rb"[ -~]+\.rs")


def input_sections(linker_map):
    inputs = []
    in_memory_map = False
    for line in linker_map.splitlines():
        if line == "Linker script and memory map":
            in_memory_map = True
        line = line.rstrip()
        match = MAP_INPUT.fullmatch(line) if in_memory_map else LLD_INPUT.fullmatch(line)
        if match is None:
            continue
        address, size, owner = match.groups()
        start, length = int(address, 16), int(size, 16)
        if length:
            # An input contribution may be an archive member or an LTO
            # codegen unit. Keep the member name for attribution.
            inputs.append((start, start + length, owner.rsplit("/", 1)[-1]))
    return sorted(inputs)


def relative_relocations(executable, readelf):
    rows = subprocess.check_output(
        [readelf, "--wide", "--relocs", executable], text=True
    )
    for row in rows.splitlines():
        if match := RELATIVE.fullmatch(row.strip()):
            yield tuple(int(value, 16) for value in match.groups())


def alloc_sections(data):
    if data[:6] != b"\x7fELF\x02\x01" or struct.unpack_from("<H", data, 18)[0] != 62:
        raise ValueError("expected a little-endian x86-64 ELF executable")
    table_offset = struct.unpack_from("<Q", data, 40)[0]
    entry_size, count, names_index = struct.unpack_from("<HHH", data, 58)
    sections = [
        struct.unpack_from("<IIQQQQIIQQ", data, table_offset + index * entry_size)
        for index in range(count)
    ]
    names_offset = sections[names_index][4]
    for name_index, kind, flags, address, offset, size, *_ in sections:
        # TLS template addresses may overlap ordinary mapped sections.
        if flags & 2 and not flags & 0x400 and size:
            start = names_offset + name_index
            name = data[start:data.index(b"\0", start)].decode("ascii")
            yield address, address + size, (name, None if kind == 8 else offset)


class AddressRanges:
    def __init__(self, ranges):
        self.ranges = sorted(ranges)
        self.starts = [start for start, _, _ in self.ranges]

    def containing(self, address):
        index = bisect_right(self.starts, address) - 1
        if index >= 0:
            start, end, item = self.ranges[index]
            if address < end:
                return start, item
        return 0, None


def source_location(data, slot, target):
    # Identify likely Rust source locations through the string slice, line and
    # column stored together in this compiler's x86-64 layout. The section and
    # link-map counts do not depend on this heuristic.
    if slot is None or target is None or slot + 24 > len(data):
        return None
    size, line, column = struct.unpack_from("<QII", data, slot + 8)
    if not (3 <= size <= 1024 and 1 <= line <= 100_000 and 1 <= column <= 4096):
        return None
    path = data[target:target + size]
    if len(path) == size and SOURCE.fullmatch(path):
        filename = path.decode("ascii")
        if filename.startswith("src/"):
            return "kujo/" + filename
        return filename.rsplit("/src/", 1)[0].rsplit("/", 1)[-1]
    return None


def profile(executable, linker_map, readelf):
    data = executable.read_bytes()
    sections = AddressRanges(alloc_sections(data))
    contributions = AddressRanges(input_sections(linker_map.read_text()))
    if not contributions.ranges:
        raise ValueError("no GNU ld or LLD linker map input sections found")
    section_pairs = Counter()
    input_objects = Counter()
    source_locations = Counter()
    destinations = set()

    def locate(address):
        start, section = sections.containing(address)
        if section is None:
            return "<unknown>", None
        name, offset = section
        return name, None if offset is None else offset + address - start

    for destination, addend in relative_relocations(executable, readelf):
        destinations.add(destination // 4096)
        name, slot = locate(destination)
        target_name, target = locate(addend)
        section_pairs[(name, target_name)] += 1
        _, owner = contributions.containing(destination)
        input_objects[owner or "<unattributed>"] += 1
        if name == ".data.rel.ro" and target_name == ".rodata":
            if origin := source_location(data, slot, target):
                source_locations[origin] += 1

    total = sum(section_pairs.values())
    if not total:
        raise ValueError("no R_X86_64_RELATIVE relocations found")
    return {
        "relative_relocations": total,
        "destination_4k_pages": len(destinations),
        "section_pairs": [
            {"destination": pair[0], "target": pair[1], "count": count}
            for pair, count in section_pairs.most_common()
        ],
        "destination_input_objects": dict(input_objects.most_common()),
        "likely_rust_source_locations": dict(source_locations.most_common()),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("linker_map", type=Path)
    parser.add_argument("--readelf", default="readelf")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    result = profile(args.executable, args.linker_map, args.readelf)
    args.output.write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
