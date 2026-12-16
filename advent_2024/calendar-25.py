from itertools import product
from pathlib import Path

raw_locks_and_keys = Path("25.txt").read_text().strip().split("\n\n")

keys = []
locks = []
for raw_lock_or_key in raw_locks_and_keys:
    lines = raw_lock_or_key.split("\n")
    totals = [
        sum(1 for line in lines if line[i] == "#") - 1 for i in range(len(lines[0]))
    ]
    if all(cell == "." for cell in lines[0]):
        keys.append(totals)
    else:
        locks.append(totals)

fits = sum(
    1
    for lock, key in product(locks, keys)
    if all(lock_height + key_height <= 5 for lock_height, key_height in zip(lock, key))
)
print(f"Part 1: there are {fits} ways to fit a key into a lock")
