"""Carries data/selection.bin and data/neutral.bin over to a regenerated data/blocks.bin.

usage: python3 tools/remap-tables.py <previous blocks.bin>
Run after gen-blocks.mjs when the palette changes but the BDS shape read and the Java sources of
acacia-registry's gen.mjs are not at hand. A state keeps its previous rows by name|props; a state
whose key is new takes the first previous state of the same block (neutral marked INEXACT), and a
new block takes air's neutral state (INEXACT) and a full cube for selection.
Prints the blocks that were filled this way: regenerate both tables from their sources to replace them.
"""
import os
import struct
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(HERE, "..", "data")
INEXACT = 4


def state_keys(b):
    assert b[:4] == b"BWB3", "blocks.bin: bad magic"
    p = 4
    p += 1 + 4 * b[p]
    (n,) = struct.unpack_from("<I", b, p)
    p += 4
    strings = []
    for _ in range(n):
        (ln,) = struct.unpack_from("<H", b, p)
        p += 2
        strings.append(b[p:p + ln].decode())
        p += ln
    (n,) = struct.unpack_from("<I", b, p)
    p += 4
    for _ in range(n):
        p += 1 + 24 * b[p]
    (n,) = struct.unpack_from("<H", b, p)
    p += 2 + 7 * n
    (n,) = struct.unpack_from("<I", b, p)
    p += 4
    keys = []
    for _ in range(n):
        name, props = struct.unpack_from("<HH", b, p)
        p += 17
        keys.append(f"{strings[name]}|{strings[props]}")
    return keys


def source(old_keys, new_keys):
    at = {key: i for i, key in enumerate(old_keys)}
    first = {}
    for i, key in enumerate(old_keys):
        first.setdefault(key.split("|")[0], i)
    filled = Counter()
    picks = []
    for key in new_keys:
        name = key.split("|")[0]
        if key in at:
            picks.append((at[key], False))
        else:
            filled[name] += 1
            picks.append((first.get(name), True))
    return picks, filled


def selection(picks):
    path = os.path.join(DATA, "selection.bin")
    s = open(path, "rb").read()
    assert s[:4] == b"BSL2", "selection.bin: bad magic"
    (n,) = struct.unpack_from("<I", s, 4)
    p = 8
    table = []
    for _ in range(n):
        count = s[p]
        table.append(s[p:p + 1 + 24 * count])
        p += 1 + 24 * count
    (m,) = struct.unpack_from("<I", s, p)
    rows = [struct.unpack_from("<HB", s, p + 4 + 3 * i) for i in range(m)]
    cube = struct.pack("<B6f", 1, 0, 0, 0, 1, 1, 1)
    if cube not in table:
        table.append(cube)
    out = bytearray(b"BSL2") + struct.pack("<I", len(table)) + b"".join(table)
    out += struct.pack("<I", len(picks))
    for old, _ in picks:
        out += struct.pack("<HB", *(rows[old] if old is not None else (table.index(cube), 0)))
    open(path, "wb").write(out)


def neutral(picks, old_keys, new_keys):
    path = os.path.join(DATA, "neutral.bin")
    s = open(path, "rb").read()
    assert s[:4] == b"ANB1", "neutral.bin: bad magic"
    (n,) = struct.unpack_from("<I", s, 4)
    to_neutral = [struct.unpack_from("<IB", s, 8 + 5 * i) for i in range(n)]
    at = 8 + 5 * n
    (m,) = struct.unpack_from("<I", s, at)
    from_neutral = [struct.unpack_from("<I", s, at + 4 + 4 * i)[0] for i in range(m)]
    air = to_neutral[old_keys.index("minecraft:air|")][0]
    new_at = {key: i for i, key in enumerate(new_keys)}
    out = bytearray(b"ANB1") + struct.pack("<I", len(picks))
    for old, is_filled in picks:
        state, flags = to_neutral[old] if old is not None else (air, 0)
        out += struct.pack("<IB", state, flags | (INEXACT if is_filled else 0))
    out += struct.pack("<I", m)
    for runtime in from_neutral:
        out += struct.pack("<I", new_at.get(old_keys[runtime], new_at["minecraft:air|"]))
    open(path, "wb").write(out)


def main():
    old_keys = state_keys(open(sys.argv[1], "rb").read())
    new_keys = state_keys(open(os.path.join(DATA, "blocks.bin"), "rb").read())
    picks, filled = source(old_keys, new_keys)
    selection(picks)
    neutral(picks, old_keys, new_keys)
    print(f"{len(new_keys)} states, {sum(filled.values())} filled: {dict(filled)}")


if __name__ == "__main__":
    main()
