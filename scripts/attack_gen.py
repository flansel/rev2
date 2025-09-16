from typing import Callable
import argparse

parser = argparse.ArgumentParser()
parser.add_argument('--template', required=True)
parser.add_argument('--output', required=True)

args = parser.parse_args()

def white_pawn_attack(rank:int, file:int, attack_rank:int, attack_file:int) -> bool:
    return attack_rank == rank + 1 and abs(file - attack_file) == 1

def black_pawn_attack(rank:int, file:int, attack_rank:int, attack_file:int) -> bool:
    return attack_rank == rank - 1 and abs(file - attack_file) == 1

def knight_attack(rank:int, file:int, attack_rank:int, attack_file:int) -> bool:
    return ((abs(rank - attack_rank) == 2 and abs(file - attack_file) == 1) or
            (abs(rank - attack_rank) == 1 and abs(file - attack_file) == 2))

def bishop_attack(rank:int, file:int, attack_rank:int, attack_file:int) -> bool:
    return abs(rank - attack_rank) == abs(file - attack_file)

def rook_attack(rank:int, file:int, attack_rank:int, attack_file:int) -> bool:
    return (rank == attack_rank) != (file == attack_file)

def queen_attack(rank:int, file:int, attack_rank:int, attack_file:int) -> bool:
    return bishop_attack(rank, file, attack_rank, attack_file) or rook_attack(rank, file, attack_rank, attack_file)

def king_attack(rank:int, file:int, attack_rank:int, attack_file:int) -> bool:
    return abs(rank - attack_rank) <= 1 and abs(file - attack_file) <= 1

def generate_attack_boards(predicate:Callable[[int, int, int, int], bool]) -> list[int]:
    ret = [0 for _ in range(64)]
    for start in range(64):
        for attack in range(64):
            if start == attack:
                continue
            if predicate(start // 8, start % 8, attack // 8, attack % 8):
                ret[start] |= 1 << attack
    return ret

def generate_rank_boards() -> str:
    return serialize([0xff << (rank * 8) for rank in range(8)])

def generate_file_boards() -> str:
    ret = [0 for _ in range(8)]
    for file in range(8):
        for i in range(64):
            if i % 8 == file:
                ret[file] |= 1 << i
    return serialize(ret)


def check_between(a:int, b:int, middle:int) -> bool:
    return (a < middle < b) or (b < middle < a)

def between(rank:int, file:int, start_rank:int, start_file:int, end_rank:int, end_file:int) -> bool:
    return ((rank == start_rank and rank == end_rank and check_between(start_file, end_file, file)) or
            (file == start_file and file == end_file and check_between(start_rank, end_rank, rank)) or
            (check_between(start_rank, end_rank, rank) and check_between(start_file, end_file, file) and abs(rank - start_rank) == abs(file - start_file)))

def generate_between_boards() -> str:
    boards = [[0 for _ in range(64)] for _ in range(64)]
    for start in range(64):
        for end in range(64):
            if start == end:
                continue
            for index in range(64):
                if between(index // 8, index % 8, start // 8, start % 8, end // 8, end % 8):
                    boards[start][end] |= 1 << index
    return '[' + ',\n'.join(serialize(lst) for lst in boards) + ']'

def serialize(lst:list[int]) -> str:
    return '[' + ','.join(['Bitboard(%s)' % hex(i) for i in lst]) + ']'

if __name__ == "__main__":
    template = str(open(args.template, 'r').read())
    f = open(args.output, 'w')

    template = template.replace('__WHITE_PAWN_ATTACK__', serialize(generate_attack_boards(white_pawn_attack)))
    template = template.replace('__BLACK_PAWN_ATTACK__', serialize(generate_attack_boards(black_pawn_attack)))
    template = template.replace('__KNIGHT_ATTACK__', serialize(generate_attack_boards(knight_attack)))
    template = template.replace('__BISHOP_ATTACK__', serialize(generate_attack_boards(bishop_attack)))
    template = template.replace('__ROOK_ATTACK__', serialize(generate_attack_boards(rook_attack)))
    template = template.replace('__QUEEN_ATTACK__', serialize(generate_attack_boards(queen_attack)))
    template = template.replace('__KING_ATTACK__', serialize(generate_attack_boards(king_attack)))
    template = template.replace('__RANKS__', generate_rank_boards())
    template = template.replace('__FILES__', generate_file_boards())
    template = template.replace('__BETWEEN__', generate_between_boards())

    f.write(template)
    f.close()