from collections import defaultdict

is_hard = True
import sys


def read_input():
    lines = sys.stdin.readlines()

    data = []
    for l in lines:
        parts = l.rstrip("\n").split(" ")
        goal = [(0 if x == "." else 1) for x in parts[0][1:-1]]
        tiles = []
        for t in parts[1:-1]:
            tiles.append([int(x) for x in t[1:-1].split(",")])

        cost = [int(x) for x in parts[-1][1:-1].split(",")]
        data.append((goal, tiles, cost))
    return data


def rec(goal, tiles, dep, sol):
    if goal == sol:
        return 0

    if dep == len(tiles):
        return 10000000

    l = rec(goal, tiles, dep + 1, sol)
    r = rec(goal, tiles, dep + 1, sol ^ tiles[dep]) + 1

    return min(l, r)


def all_even(goal):
    return all(v % 2 == 0 for v in goal)

def rec_hard(goal, tiles, dep):
    b = 10000000
    if any(v < 0 for v in goal):
        return b

    if sum(goal) == 0:
        return 0

    if dep == len(tiles):
        if all_even(goal):
            for i in range(len(goal)):
                goal[i] //= 2

            # reduce the problem
            r = rec_hard(goal, tiles, dep=0)

            for i in range(len(goal)):
                goal[i] *= 2

            b = r * 2
    else:

        for p in tiles[dep]:
            goal[p] -= 1

        l = rec_hard(goal, tiles, dep + 1) + 1

        for p in tiles[dep]:
            goal[p] += 1

        r = rec_hard(goal, tiles, dep + 1)
        b = min(l, r)

    return b

def tile_to_int(tile):
    r = 0
    for p in tile:
        r += 2 << p
    return r


def solve_one_easy(goal, tiles):
    '''
    Key idea of the solution is that it's never worth
    pressing a button more than once. So we just need to find
    a subset of the buttons to press, which can be done in O(2^n).

    n is pretty small (n <= 10) so it's fast enough.
    '''
    igoal = 0
    for x in goal[::-1]:
        igoal += x
        igoal *= 2
    itiles = [tile_to_int(t) for t in tiles]
    return rec(igoal, itiles, 0, 0)


def solve_easy():
    data = read_input()
    t = 0
    for goal, tiles, cost in data:
        t += solve_one_easy(goal, tiles)
    return t


def solve_one_hard(obj, coef):
    '''
    Beautiful solution from Reddit:
    https://www.reddit.com/r/adventofcode/comments/1pk87hl/2025_day_10_part_2_bifurcate_your_way_to_victory/
    '''
    return rec_hard(obj, coef, dep=0)


def solve_hard():
    data = read_input()

    t = 0
    for _, tiles, goal in data:
        t += solve_one_hard(goal, tiles)

    return t


print(solve_hard() if is_hard else solve_easy())
