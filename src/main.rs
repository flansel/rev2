mod build;
mod attack_boards;

use std::arch::x86_64::_tzcnt_u64;
use std::cmp::PartialEq;
use std::fmt::{Debug, Display, Formatter, Write};
use std::future::pending;
use std::mem;
use std::net::{TcpStream};
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Index, IndexMut, Not};
use std::process::exit;
use std::thread::sleep;
use std::time::Duration;
use std::vec::IntoIter;
use structopt::StructOpt;
use strum::{EnumCount, IntoEnumIterator};
use strum_macros::{EnumCount as EnumCountMacro, EnumIter, FromRepr, Display, EnumString};
use crate::attack_boards::{ATTACK_BOARDS, BETWEEN_BOARDS, RANK_BOARDS};
use crate::Color::{White, Black};
use crate::Direction::{East, North, South, West};
use crate::MoveType::{Capture, DoublePawnMove, EnPassant, Normal, Promotion, ShortCastle, LongCastle};
use crate::Piece::{Bishop, Empty, King, Knight, Pawn, Queen, Rook};


pub const RANKS : u8 = 8;
pub const FILES : u8 = 8;

#[derive(Debug, StructOpt)]
pub struct Opt {
    // #[structopt(short, long)]
    // port : u32
}

#[derive(Copy, Clone, Default, Debug, PartialEq, PartialOrd, EnumCountMacro, EnumIter, FromRepr)]
pub enum Color {
    #[default]
    White,
    Black,
}

impl Color {
    #[inline]
    pub fn pawn_direction(&self) -> Direction {
        match self {
            White => North,
            Black => South,
        }
    }
}

impl<T> Index<Color> for [T] {
    type Output = T;

    fn index(&self, index: Color) -> &Self::Output {
        &self[index as usize]
    }
}

impl<T> IndexMut<Color> for [T] {
    fn index_mut(&mut self, index: Color) -> &mut Self::Output {
        &mut self[index as usize]
    }
}

impl Not for Color {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            White => Black,
            Black => White,
        }
    }
}

#[derive(Copy, Clone, Debug, EnumCountMacro, EnumIter, FromRepr)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl<T> Index<PieceType> for [T] {
    type Output = T;

    fn index(&self, index: PieceType) -> &Self::Output {
        &self[index as usize]
    }
}

impl<T> IndexMut<PieceType> for [T] {
    fn index_mut(&mut self, index: PieceType) -> &mut Self::Output {
        &mut self[index as usize]
    }
}

#[repr(u8)]
#[derive(Copy, Clone, Debug, Default, PartialOrd, PartialEq)]
pub enum Piece {
    #[default]
    Empty,
    Pawn(Color),
    Knight(Color),
    Bishop(Color),
    Rook(Color),
    Queen(Color),
    King(Color),
}

impl Piece {
    #[inline]
    fn get_piece_character_code(&self) -> Option<char> {
        match self {
            Empty => None,
            Pawn(White)   => Some('P'),
            Knight(White) => Some('N'),
            Bishop(White) => Some('B'),
            Rook(White)   => Some('R'),
            Queen(White)  => Some('Q'),
            King(White)   => Some('K'),
            Pawn(Black)   => Some('p'),
            Knight(Black) => Some('n'),
            Bishop(Black) => Some('b'),
            Rook(Black)   => Some('r'),
            Queen(Black)  => Some('q'),
            King(Black)   => Some('k')
        }
    }

    #[inline]
    fn from_char(c: char) -> Option<Self> {
        match c {
            'P' => Some(Pawn(White)),
            'N' => Some(Knight(White)),
            'B' => Some(Bishop(White)),
            'R' => Some(Rook(White)),
            'Q' => Some(Queen(White)),
            'K' => Some(King(White)),
            'p' => Some(Pawn(Black)),
            'n' => Some(Knight(Black)),
            'b' => Some(Bishop(Black)),
            'r' => Some(Rook(Black)),
            'q' => Some(Queen(Black)),
            'k' => Some(King(Black)),
            _ => None
        }
    }

    #[inline]
    fn from_parts(typ: PieceType, col: Color) -> Self {
        match typ {
            PieceType::Pawn => Pawn(col),
            PieceType::Knight => Knight(col),
            PieceType::Bishop => Bishop(col),
            PieceType::Rook => Rook(col),
            PieceType::Queen => Queen(col),
            PieceType::King => King(col)
        }
    }

    #[inline]
    fn get_type(&self) -> PieceType {
        match self {
            Empty => panic!(),
            Pawn(_) => PieceType::Pawn,
            Knight(_) => PieceType::Knight,
            Bishop(_) => PieceType::Bishop,
            Rook(_) => PieceType::Rook,
            Queen(_) => PieceType::Queen,
            King(_) => PieceType::King
        }
    }

    #[inline]
    fn get_color(&self) -> Color {
        match self {
            Empty => panic!(),
            Pawn(c) => *c,
            Knight(c) => *c,
            Bishop(c) => *c,
            Rook(c) => *c,
            Queen(c) => *c,
            King(c) => *c
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum Direction {
    North,
    South,
    East,
    West
}

impl Not for Direction {
    type Output = Direction;

    fn not(self) -> Self::Output {
        match self {
            North => South,
            South => North,
            East => West,
            West => East
        }
    }
}

pub const SQUARE_NAMES : [&'static str; 64] = [
    "a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1",
    "a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2",
    "a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3",
    "a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4",
    "a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5",
    "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6",
    "a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7",
    "a8", "b8", "c8", "d8", "e8", "f8", "g8", "h8",
];

// TODO Look into making this NonZero<u8> or NonMax<u8>
#[derive(Clone, Copy)]
pub struct Square(u8);

impl<T> Index<Square> for [T] {
    type Output = T;

    fn index(&self, index: Square) -> &Self::Output {
        &self[index.0 as usize]
    }
}

impl Debug for Square {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(SQUARE_NAMES[self.0 as usize])
    }
}

impl Display for Square {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(SQUARE_NAMES[self.0 as usize])
    }
}

impl Square {
    #[inline]
    pub fn rank(&self) -> u8 {
        self.0 / RANKS
    }

    #[inline]
    pub fn file(&self) -> u8 {
        self.0 % RANKS
    }

    #[inline]
    pub fn shifted(&self, direction: Direction, amt: u8) -> Self {
        match direction {
            North => Square(self.0 + (FILES * amt)),
            South => Square(self.0 - (FILES * amt)),
            _ => panic!()
        }
    }

    #[inline]
    pub fn new(rank: u8, file: u8) -> Self {
        Square(rank * RANKS + file)
    }
}

impl Into<Bitboard> for Square {
    fn into(self) -> Bitboard {
        Bitboard(1 << self.0 as u64)
    }
}

#[derive(Default, Debug, Copy, Clone)]
pub struct Bitboard(u64);

impl Bitboard {
    #[inline]
    pub fn set(&mut self, sq: Square) {
        *self |= sq.into();
    }

    #[inline]
    pub fn unset(&mut self, sq: Square) {
        *self &= !<Square as Into<Bitboard>>::into(sq.into())
    }

    #[inline]
    pub  fn get(&self, sq: Square) -> Bitboard {
        *self & sq.into()
    }

    #[inline]
    pub fn square_is_occupied(&self, sq : Square) -> bool {
        !(*self & sq.into()).empty()
    }

    #[inline]
    pub fn empty(&self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub  fn shifted(&self, direction: Direction, amt: u8) -> Self {
        match direction {
            North => Bitboard(self.0 << (amt * 8) as u64),
            South => Bitboard(self.0 >> (amt * 8) as u64),
            _ => panic!()
        }
    }

    pub fn from_predicate<F: Fn(Piece) -> bool>(board: &BoardArray<Piece>, pred: F) -> Self {
        let mut ret = Bitboard::default();
        for (idx, piece) in board.0.iter().enumerate() {
            if pred(*piece) {
                ret.set(Square(idx as u8));
            }
        }

        ret
    }
}

pub struct BitboardIterator(u64);
impl Iterator for BitboardIterator {
    type Item = Square;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }

        let ret = Square(unsafe { _tzcnt_u64(self.0) as u8});
        self.0 &= self.0 - 1;
        Some(ret)
    }
}

impl IntoIterator for &Bitboard {
    type Item = Square;
    type IntoIter = BitboardIterator;

    fn into_iter(self) -> Self::IntoIter {
        BitboardIterator(self.0)
    }
}

impl BitAnd for Bitboard {
    type Output = Bitboard;

    fn bitand(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 & rhs.0)
    }
}

impl BitAndAssign for Bitboard {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl BitOr for Bitboard {
    type Output = Bitboard;

    fn bitor(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 | rhs.0)
    }
}

impl BitOrAssign for Bitboard {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0
    }
}

impl Not for Bitboard {
    type Output = Bitboard;

    fn not(self) -> Self::Output {
        Bitboard(!self.0)
    }
}

impl Display for Bitboard {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut repr = String::new();
        for rank in (0..8).rev() {
            for file in 0..8 {
                repr.push(match self.square_is_occupied(Square(rank * 8 + file)) {
                    true => '1',
                    false => '0'
                })
            }

            if rank > 0 {
                repr.push('\n');
            }
        }
        f.write_str(&repr)
    }
}

#[derive(Copy, Clone, Debug)]
enum MoveType {
    Normal,
    Capture(Piece),
    Promotion(Piece),
    DoublePawnMove,
    EnPassant,
    ShortCastle,
    LongCastle,
}

#[derive(Copy, Clone, Debug)]
struct Move {
    orig: Square,
    dest: Square,
    move_type: MoveType,
}

impl Move {
    fn new(orig: Square, dest: Square, typ: MoveType) -> Move {
        Move {
            orig,
            dest,
            move_type: typ,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct BoardArray<T>(pub [T; 64]);

impl<T: Default + Copy + Clone> Default for BoardArray<T> {
    fn default() -> Self {
        BoardArray([T::default(); 64])
    }
}

impl<T> Index<Square> for BoardArray<T> {
    type Output = T;

    fn index(&self, index: Square) -> &Self::Output {
        &self.0[index.0 as usize]
    }
}

impl<T> IndexMut<Square> for BoardArray<T> {
    fn index_mut(&mut self, index: Square) -> &mut Self::Output {
        &mut self.0[index.0 as usize]
    }
}

impl<T: Display> Display for BoardArray<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut repr = String::new();

        for (r, rank) in self.0.chunks(FILES as usize).rev().enumerate() {
            for data in rank {
                write!(repr, "{}", data)?;
            }

            if r < 7 {
                repr.push('\n')
            }
        }

        f.write_str(&repr)
    }
}

// impl<T> IntoIterator for BoardArray<T> {
//     type Item = T;
//     type IntoIter = <[T;64] as IntoIterator>::IntoIter;
//
//     fn into_iter(self) -> Self::IntoIter {
//         self.0.into_iter()
//     }
// }

#[derive(Clone, Debug, Default)]
struct BoardState {
    board : BoardArray<Piece>,
    to_move : Color,
    move_count : u32,
    fifty_move_count : u32,

    color_boards : [Bitboard; Color::COUNT],
    piece_boards : [[Bitboard; PieceType::COUNT]; Color::COUNT],
    ply_buffer : Vec<PlyInfo>,

    ep_count : u32,
    capture_count : u32,
}

impl BoardState {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn from_fen(fen: &str) -> Self {
        let segments = fen.split(' ').collect::<Vec<&str>>();
        if segments.len() != 6 {
            return BoardState::new();
        }

        let ranks = segments[0].split('/').collect::<Vec<&str>>();
        let mut r = 7;
        let mut f = 0;
        let mut board : BoardState = BoardState::new();

        for rank in ranks {
            for piece in rank.chars() {
                match Piece::from_char(piece) {
                    None => { f += piece.to_digit(10).unwrap() as u8 }
                    Some(p) => {board.board[Square::new(r, f)] = p; f += 1}
                }
            }

            if r > 0 {
                r -= 1;
            }
            f = 0;
        }

        for color in Color::iter() {
            board.color_boards[color] =
                Bitboard::from_predicate(&board.board, |p:Piece| {p != Empty && p.get_color() == color});
            for typ in PieceType::iter() {
                board.piece_boards[color][typ] =
                    Bitboard::from_predicate(&board.board, |p:Piece| {p == Piece::from_parts(typ, color)});
            }
        }

        board.ply_buffer.push(PlyInfo{
            en_passant: None,
        });

        board
    }

    pub fn get_fen(&self) -> String {
        let mut empty_streak = 0;
        let mut fen = String::new();

        for rank in (0..8).rev() {
            for file in 0..8 {
                if let Some(character_code) = self.board[Square::new(rank, file)].get_piece_character_code() {
                    if empty_streak != 0 {
                        fen += empty_streak.to_string().as_str();
                        empty_streak = 0;
                    }
                    fen.push(character_code);
                } else {
                    empty_streak += 1;
                }
            }

            if empty_streak != 0 {
                fen += empty_streak.to_string().as_str();
                empty_streak = 0;
            }

            if rank > 0 {
                fen.push('/');
            }
        }

        fen + " w KQkq - 0 1"
    }

    #[inline]
    fn starting_rank(color: Color) -> usize {
        match color {
            White => 1,
            Black => 6,
        }
    }

    #[inline]
    fn promotion_rank(color: Color) -> usize {
        match color {
            White => 0,
            Black => 7,
        }
    }

    fn king_square(color: Color) -> Square {
        todo!()
    }

    fn kingside_rook_square(color: Color) -> Square {
        todo!()
    }

    fn queenside_rook_square(color: Color) -> Square {
        todo!()
    }

    pub fn generate_moves(&self) -> Vec<Move> {
        let mut move_list = Vec::new();
        let us = self.to_move;
        let them = !self.to_move;
        let pawn_direction = self.to_move.pawn_direction();
        let occupied = self.color_boards[White] | self.color_boards[Black];

        let single_movers = self.piece_boards[us][PieceType::Pawn].shifted(pawn_direction, 1) & !occupied;
        let double_movers = (single_movers & (RANK_BOARDS[BoardState::starting_rank(us)]
                                        .shifted(pawn_direction, 1)) & !occupied)
                                        .shifted(pawn_direction, 1) & !occupied;

        for sq in (single_movers & !RANK_BOARDS[BoardState::promotion_rank(us)]).into_iter() {
            move_list.push(Move::new(sq.shifted(!pawn_direction, 1), sq, Normal));
        }

        for sq in double_movers.into_iter() {
            move_list.push(Move::new(sq.shifted(!pawn_direction, 2), sq, DoublePawnMove));
        }

        for sq in (single_movers & RANK_BOARDS[BoardState::promotion_rank(us)]).into_iter() {
            for promotion in PieceType::iter().skip(1) {
                move_list.push(Move::new(sq.shifted(!pawn_direction, 1), sq, Promotion(
                    Piece::from_parts(promotion, us)
                )));
            }
        }

        if let Some(ep) = self.ply_buffer.last().unwrap().en_passant {
            for orig in (self.piece_boards[us][PieceType::Pawn] & ATTACK_BOARDS[!us][PieceType::Pawn][ep]).into_iter() {
                move_list.push(Move::new(orig, ep, EnPassant));
            }
        }

        for orig in self.piece_boards[us][PieceType::Pawn].into_iter() {
            for dest in ATTACK_BOARDS[us][PieceType::Pawn][orig].into_iter() {
                if self.color_boards[them].square_is_occupied(dest) {
                    move_list.push(Move::new(orig, dest, Capture(self.board[dest])));
                }
            }
        }

        for typ in PieceType::iter().skip(1) {
            for orig in self.piece_boards[us][typ].into_iter() {
                for dest in ATTACK_BOARDS[us][typ][orig].into_iter() {
                    if (occupied & BETWEEN_BOARDS[orig][dest]).empty() && !self.color_boards[us].square_is_occupied(dest) {
                        move_list.push(Move::new(orig, dest,match self.board[dest] {
                            Empty => Normal,
                            piece => Capture(piece)
                        }));
                    }
                }
            }
        }

        move_list
    }

    #[inline]
    fn set_square(&mut self, sq: Square, piece: Piece) {
        self.board[sq] = piece;
        self.color_boards[piece.get_color()].set(sq);
        self.piece_boards[piece.get_color()][piece.get_type()].set(sq);
    }

    #[inline]
    fn unset_square(&mut self, sq: Square) {
        self.color_boards[self.board[sq].get_color()].unset(sq);
        self.piece_boards[self.board[sq].get_color()][self.board[sq].get_type()].unset(sq);
        self.board[sq] = Empty;
    }

    pub fn make_move(&mut self, mv: &Move) {
        let mut ply = self.ply_buffer[self.ply_buffer.len() - 1];
        ply.en_passant = None;

        match mv.move_type {
            Normal => {
                self.set_square(mv.dest, self.board[mv.orig]);
                self.unset_square(mv.orig);
            }
            Capture(_) => {
                self.unset_square(mv.dest);
                self.set_square(mv.dest, self.board[mv.orig]);
                self.unset_square(mv.orig);
            }
            Promotion(_) => {}
            DoublePawnMove => {
                self.set_square(mv.dest, self.board[mv.orig]);
                self.unset_square(mv.orig);
                ply.en_passant = Some(mv.dest.shifted(Color::pawn_direction(&!self.to_move), 1));
            }
            EnPassant => {
                self.set_square(mv.dest, Pawn(self.to_move));
                self.unset_square(mv.orig);
                self.unset_square(mv.dest.shifted(Color::pawn_direction(&!self.to_move), 1));
            }
            ShortCastle => {}
            LongCastle => {}
        }

        self.ply_buffer.push(ply);
        self.to_move = !self.to_move;
        self.move_count += 1
    }

    pub fn unmake_move(&mut self, mv: &Move) {
        self.ply_buffer.pop();
        self.to_move = !self.to_move;

        match mv.move_type {
            Normal => {
                self.set_square(mv.orig, self.board[mv.dest]);
                self.unset_square(mv.dest);
            },
            Capture(piece) => {
                self.set_square(mv.orig, self.board[mv.dest]);
                self.unset_square(mv.dest);
                self.set_square(mv.dest, piece);
            }
            Promotion(_) => {}
            DoublePawnMove => {
                self.set_square(mv.orig, self.board[mv.dest]);
                self.unset_square(mv.dest);
            }
            EnPassant => {
                self.set_square(mv.orig, Pawn(self.to_move));
                self.set_square(mv.dest.shifted(Color::pawn_direction(&!self.to_move), 1), Pawn(!self.to_move));
                self.unset_square(mv.dest);
            }
            ShortCastle => {}
            LongCastle => {}
        }

        self.move_count -= 1
    }

    pub fn is_in_check(&self, color: Color) -> bool {
        debug_assert!(!self.piece_boards[color][PieceType::King].empty());
        let king = self.piece_boards[color][PieceType::King].into_iter().next().unwrap();
        let occupied = self.color_boards[White] | self.color_boards[Black];

        for typ in PieceType::iter() {
            for dest in (ATTACK_BOARDS[color][typ][king] & self.piece_boards[!color][typ]).into_iter() {
                if (BETWEEN_BOARDS[king][dest] & occupied).empty() {
                    return true;
                }
            }
        }
        false
    }

    fn valid_state(&self) -> Result<(), String> {
        for (idx, piece) in self.board.0.iter().enumerate() {
            if *piece == Empty { continue; }

            let sq = Square(idx as u8);
            if !self.color_boards[piece.get_color()].square_is_occupied(sq) {
                return Err(format!("{} is {:?} on board not occupied in color board", sq, self.board[sq]));
            }

            if !self.piece_boards[piece.get_color()][piece.get_type()].square_is_occupied(sq) {
                return Err(format!("{} is {:?} on board not occupied in piece board", sq, self.board[sq]));
            }
        }
        Ok(())
    }
}

impl Display for BoardState {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut repr = String::new();

        for (r, rank) in self.board.0.chunks(FILES as usize).rev().enumerate() {
            for piece in rank {
                repr.push(match piece {
                    Empty => 'x',
                    _ => piece.get_piece_character_code().unwrap()
                });
            }

            if r < 7 {
                repr.push('\n')
            }
        }

        f.write_str(&repr)
    }
}

#[derive(Copy, Clone, Debug, Default)]
struct PlyInfo {
    en_passant: Option<Square>,
}

#[derive(Debug)]
struct Rev {
    stats_reporter_stream: Option<TcpStream>,
    board: BoardState,
}

impl Rev {
    fn new(options : Opt) -> Rev {
        Rev {
            stats_reporter_stream: None, //Some(TcpStream::connect(format!("127.0.0.1:{}", options.port)).unwrap()),
            board: BoardState::new(),
        }
    }

    // fn push_data_tcp(&self, data : &str) {
    //     self.stats_reporter_stream.as_ref().unwrap().write_all(data.as_bytes());
    // }

    pub fn perft(&mut self, depth : u64) -> u64 {
        if depth == 0 {
            return 1;
        }

        let move_list =  self.board.generate_moves();
        let mut count = 0;

        for m in move_list {
            self.board.make_move(&m);
            if !self.board.is_in_check(!self.board.to_move) {
                // if depth == 1 {
                //     match m.move_type {
                //         Capture(_) => { self.board.capture_count += 1 }
                //         EnPassant => {
                //             self.board.ep_count += 1;
                //             self.board.capture_count += 1;
                //         }
                //         _ => ()
                //     }
                // }
                let nodes = self.perft(depth - 1);
                count += nodes;
                if depth == 7 {
                    println!("{:?}: {}", m, nodes);
                }
            }
            self.board.unmake_move(&m);
        }

        count
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn perft_one() {
        let mut rev = Rev::new(Opt::from_args());
        rev.board = BoardState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(rev.perft(1), 20);
    }

    #[test]
    fn perft_two() {
        let mut rev = Rev::new(Opt::from_args());
        rev.board = BoardState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(rev.perft(2), 400);
    }

    #[test]
    fn perft_three() {
        let mut rev = Rev::new(Opt::from_args());
        rev.board = BoardState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(rev.perft(3), 8902);
    }

    #[test]
    fn perft_four() {
        let mut rev = Rev::new(Opt::from_args());
        rev.board = BoardState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(rev.perft(4), 197281);
    }

    #[test]
    fn perft_five() {
        let mut rev = Rev::new(Opt::from_args());
        rev.board = BoardState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(rev.perft(5), 4865609);
    }

    #[test]
    fn perft_six() {
        let mut rev = Rev::new(Opt::from_args());
        rev.board = BoardState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(rev.perft(6), 119060324);
    }

    #[test]
    fn perft_seven() {
        let mut rev = Rev::new(Opt::from_args());
        rev.board = BoardState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(rev.perft(7), 3195901860);
    }
}

fn main() -> () {
    let mut rev = Rev::new(Opt::from_args());
    rev.board = BoardState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w  - 0 1");

    let depth = 7;
    println!("perft({}): {} Captures:{} EP:{}", depth, rev.perft(depth), rev.board.capture_count, rev.board.ep_count);
}