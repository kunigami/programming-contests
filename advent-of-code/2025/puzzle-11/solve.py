import sys
is_hard = True

def read_input():
    adj = {}
    for l in sys.stdin.readlines():
        lhs, rhs = l.strip('\n').split(':')
        out = [s.strip() for s in rhs.strip().split(' ')]
        adj[lhs] = out
    return adj

def count_path(adj, v, memo=None):
    if memo is None:
        memo = {'out': 1}

    if v not in memo:
        memo[v] = sum(count_path(adj, c, memo) for c in adj[v])
    return memo[v]

def solve_easy():
    return count_path(read_input(), 'you')


def solve_hard():
    adj = read_input()

    t = count_path(adj, 'svr')

    fft = adj['fft']
    adj['fft'] = []
    t -= count_path(adj, 'svr')

    adj['dac'] = []
    t += count_path(adj, 'svr')

    adj['fft'] = fft
    t -= count_path(adj, 'svr')

    return t



print(solve_hard() if is_hard else solve_easy())
