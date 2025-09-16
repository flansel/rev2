use strum::EnumCount;
use crate::Bitboard;
use crate::PieceType;
use crate::Color;

const WHITE_PAWN_ATTACK : [Bitboard; 64] = __WHITE_PAWN_ATTACK__;
const BLACK_PAWN_ATTACK : [Bitboard; 64] = __BLACK_PAWN_ATTACK__;
const KNIGHT_ATTACK     : [Bitboard; 64] = __KNIGHT_ATTACK__;
const BISHOP_ATTACK     : [Bitboard; 64] = __BISHOP_ATTACK__;
const ROOK_ATTACK       : [Bitboard; 64] = __ROOK_ATTACK__;
const QUEEN_ATTACK      : [Bitboard; 64] = __QUEEN_ATTACK__;
const KING_ATTACK       : [Bitboard; 64] = __KING_ATTACK__;

pub const RANK_BOARDS    : [Bitboard; 8] = __RANKS__;
pub const FILE_BOARDS    : [Bitboard; 8] = __FILES__;
pub const BETWEEN_BOARDS : [[Bitboard; 64]; 64] = __BETWEEN__;
pub const ATTACK_BOARDS  : [[&[Bitboard]; PieceType::COUNT]; Color::COUNT] = [[&WHITE_PAWN_ATTACK, &KNIGHT_ATTACK, &BISHOP_ATTACK, &ROOK_ATTACK, &QUEEN_ATTACK, &KING_ATTACK],
                                                                             [&BLACK_PAWN_ATTACK, &KNIGHT_ATTACK, &BISHOP_ATTACK, &ROOK_ATTACK, &QUEEN_ATTACK, &KING_ATTACK]];

