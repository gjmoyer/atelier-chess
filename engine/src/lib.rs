//! Atelier's native chess engine.
//!
//! This crate contains a self-contained board representation, move generator,
//! evaluation and search. It has no external dependencies and is deliberately
//! independent from the application's display-side rules so the UI can always
//! validate a move before it is animated.

use std::sync::Arc;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

// ------------------------------------------------------------------- types

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

impl Color {
    const fn index(self) -> usize {
        match self {
            Self::White => 0,
            Self::Black => 1,
        }
    }

    const fn opposite(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }

    const fn forward(self) -> i8 {
        match self {
            Self::White => 1,
            Self::Black => -1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl PieceKind {
    const fn index(self) -> usize {
        match self {
            Self::Pawn => 0,
            Self::Knight => 1,
            Self::Bishop => 2,
            Self::Rook => 3,
            Self::Queen => 4,
            Self::King => 5,
        }
    }

    const fn value(self) -> i32 {
        match self {
            Self::Pawn => 100,
            Self::Knight => 320,
            Self::Bishop => 330,
            Self::Rook => 500,
            Self::Queen => 900,
            Self::King => 0,
        }
    }

    const fn promotion_letter(self) -> Option<&'static str> {
        match self {
            Self::Knight => Some("n"),
            Self::Bishop => Some("b"),
            Self::Rook => Some("r"),
            Self::Queen => Some("q"),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub color: Color,
    pub kind: PieceKind,
}

const FLAG_EN_PASSANT: u8 = 1;
const FLAG_CASTLE: u8 = 2;
const FLAG_DOUBLE_PUSH: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    pub promotion: Option<PieceKind>,
    pub flags: u8,
}

impl Move {
    fn new(from: u8, to: u8) -> Self {
        Self {
            from,
            to,
            promotion: None,
            flags: 0,
        }
    }

    fn promotion(from: u8, to: u8, kind: PieceKind) -> Self {
        Self {
            from,
            to,
            promotion: Some(kind),
            flags: 0,
        }
    }

    pub fn uci(self) -> String {
        let files = b"abcdefgh";
        let from = format!(
            "{}{}",
            files[(self.from % 8) as usize] as char,
            self.from / 8 + 1
        );
        let to = format!(
            "{}{}",
            files[(self.to % 8) as usize] as char,
            self.to / 8 + 1
        );
        let mut result = from + &to;
        if let Some(kind) = self.promotion
            && let Some(letter) = kind.promotion_letter()
        {
            result.push_str(letter);
        }
        result
    }

    const fn flag(self, flag: u8) -> bool {
        self.flags & flag != 0
    }
}

struct MoveList {
    moves: [Move; 512],
    len: u16,
}

impl MoveList {
    fn new() -> Self {
        Self {
            moves: [Move::new(0, 0); 512],
            len: 0,
        }
    }

    fn push(&mut self, mv: Move) {
        // 512 exceeds the maximum number of legal moves in any chess
        // position (~218), so truncation is unreachable for legal positions;
        // assert in debug builds so a generator bug surfaces loudly.
        debug_assert!(
            (self.len as usize) < self.moves.len(),
            "move list overflow beyond {} moves",
            self.moves.len()
        );
        if (self.len as usize) < self.moves.len() {
            self.moves[self.len as usize] = mv;
            self.len += 1;
        }
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn len(&self) -> usize {
        self.len as usize
    }

    fn as_slice(&self) -> &[Move] {
        &self.moves[..self.len()]
    }
}

const CASTLE_WHITE_KING: u8 = 1;
const CASTLE_WHITE_QUEEN: u8 = 2;
const CASTLE_BLACK_KING: u8 = 4;
const CASTLE_BLACK_QUEEN: u8 = 8;

const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// Hard safety cap for extension-heavy lines and quiescence.
const MAX_PLY: usize = 128;
const TT_HALFMOVE_MIX: u64 = 0x9E37_79B9_7F4A_7C15;
const TT_MATE_BAND: i32 = 1_000;

fn tt_key(position: &Position) -> u64 {
    position.hash ^ (position.halfmove as u64).wrapping_mul(TT_HALFMOVE_MIX)
}

fn tt_normalize(score: i32, ply: usize) -> i32 {
    if score > MATE_SCORE - TT_MATE_BAND {
        score + ply as i32
    } else if score < -MATE_SCORE + TT_MATE_BAND {
        score - ply as i32
    } else {
        score
    }
}

fn tt_denormalize(score: i32, ply: usize) -> i32 {
    if score > MATE_SCORE - TT_MATE_BAND {
        score - ply as i32
    } else if score < -MATE_SCORE + TT_MATE_BAND {
        score + ply as i32
    } else {
        score
    }
}

// ------------------------------------------------------------------- tables

struct Tables {
    knight: [u64; 64],
    king: [u64; 64],
    pawn: [[u64; 64]; 2],
    rays: [[u64; 64]; 8],
}

// North, north-east, east, south-east, south, south-west, west, north-west.
const DIRECTIONS: [(i8, i8); 8] = [
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];
const RAY_STEPS: [i32; 8] = [8, 9, 1, -7, -8, -9, -1, 7];

static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let mut tables = Tables {
        knight: [0; 64],
        king: [0; 64],
        pawn: [[0; 64]; 2],
        rays: [[0; 64]; 8],
    };
    for square in 0..64u8 {
        let file = (square % 8) as i8;
        let rank = (square / 8) as i8;
        for (df, dr) in [
            (1, 2),
            (2, 1),
            (2, -1),
            (1, -2),
            (-1, -2),
            (-2, -1),
            (-2, 1),
            (-1, 2),
        ] {
            let f = file + df;
            let r = rank + dr;
            if (0..8).contains(&f) && (0..8).contains(&r) {
                tables.knight[square as usize] |= 1u64 << (r as u8 * 8 + f as u8);
            }
        }
        for df in -1i8..=1 {
            for dr in -1i8..=1 {
                if df == 0 && dr == 0 {
                    continue;
                }
                let f = file + df;
                let r = rank + dr;
                if (0..8).contains(&f) && (0..8).contains(&r) {
                    tables.king[square as usize] |= 1u64 << (r as u8 * 8 + f as u8);
                }
            }
        }
        for (color, dr) in [1i8, -1].iter().enumerate() {
            for df in [-1, 1] {
                let f = file + df;
                let r = rank + dr;
                if (0..8).contains(&f) && (0..8).contains(&r) {
                    tables.pawn[color][square as usize] |= 1u64 << (r as u8 * 8 + f as u8);
                }
            }
        }
        for (dir, (df, dr)) in DIRECTIONS.iter().copied().enumerate() {
            let mut f = file + df;
            let mut r = rank + dr;
            while (0..8).contains(&f) && (0..8).contains(&r) {
                tables.rays[dir][square as usize] |= 1u64 << (r as u8 * 8 + f as u8);
                f += df;
                r += dr;
            }
        }
    }
    tables
});

fn ray_attacks(square: u8, direction: usize, occupancy: u64) -> u64 {
    let ray = TABLES.rays[direction][square as usize];
    let blockers = ray & occupancy;
    if blockers == 0 {
        return ray;
    }
    let first_blocker = if RAY_STEPS[direction] > 0 {
        blockers.trailing_zeros() as usize
    } else {
        63 - blockers.leading_zeros() as usize
    };
    ray & !TABLES.rays[direction][first_blocker]
}

fn sliding_attacks(square: u8, occupancy: u64, directions: &[usize]) -> u64 {
    let mut attacks = 0;
    for &direction in directions {
        attacks |= ray_attacks(square, direction, occupancy);
    }
    attacks
}

const ROOK_DIRECTIONS: [usize; 4] = [0, 2, 4, 6];
const BISHOP_DIRECTIONS: [usize; 4] = [1, 3, 5, 7];

// ------------------------------------------------------------------ zobrist

struct Zobrist {
    piece: [[u64; 64]; 12],
    castling: [u64; 16],
    ep: [u64; 64],
    turn: u64,
}

impl Zobrist {
    fn new() -> Self {
        let mut rng = SplitMix64(0x8f3f73b5cf1c9ad7);
        let mut piece = [[0u64; 64]; 12];
        for row in piece.iter_mut() {
            for square in row.iter_mut() {
                *square = rng.next();
            }
        }
        let mut castling = [0u64; 16];
        for entry in &mut castling {
            *entry = rng.next();
        }
        let mut ep = [0u64; 64];
        for entry in &mut ep {
            *entry = rng.next();
        }
        Self {
            piece,
            castling,
            ep,
            turn: rng.next(),
        }
    }
}

static ZOBRIST: LazyLock<Zobrist> = LazyLock::new(Zobrist::new);

struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
}

fn piece_code(color: Color, kind: PieceKind) -> u8 {
    color.index() as u8 * 6 + kind.index() as u8 + 1
}

fn decode_piece(code: u8) -> Option<(Color, PieceKind)> {
    if code == 0 {
        return None;
    }
    let code = code - 1;
    let color = if code < 6 { Color::White } else { Color::Black };
    let kind = match code % 6 {
        0 => PieceKind::Pawn,
        1 => PieceKind::Knight,
        2 => PieceKind::Bishop,
        3 => PieceKind::Rook,
        4 => PieceKind::Queen,
        _ => PieceKind::King,
    };
    Some((color, kind))
}

#[derive(Clone, Copy)]
struct Undo {
    captured: u8,
    moved: u8,
    castling: u8,
    ep: Option<u8>,
    halfmove: u16,
    fullmove: u16,
    hash: u64,
    king_sq: [u8; 2],
}

// ------------------------------------------------------------------ position

#[derive(Clone)]
pub struct Position {
    pub turn: Color,
    pub castling: u8,
    pub ep: Option<u8>,
    pub halfmove: u16,
    pub fullmove: u16,
    mailbox: [u8; 64],
    colors: [u64; 2],
    pieces: [[u64; 6]; 2],
    king_sq: [u8; 2],
    hash: u64,
}

impl Position {
    pub fn start() -> Self {
        Self::from_fen(START_FEN).expect("start FEN is valid")
    }

    pub fn from_fen(fen: &str) -> Result<Self, String> {
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.len() < 4 {
            return Err("FEN needs at least four fields".into());
        }
        let mut position = Self {
            turn: Color::White,
            castling: 0,
            ep: None,
            halfmove: 0,
            fullmove: 1,
            mailbox: [0; 64],
            colors: [0; 2],
            pieces: [[0; 6]; 2],
            king_sq: [0; 2],
            hash: 0,
        };

        let mut rank: i32 = 7;
        let mut file: i32 = 0;
        for ch in fields[0].chars() {
            match ch {
                '/' => {
                    if file != 8 {
                        return Err("FEN rank is not eight squares".into());
                    }
                    rank -= 1;
                    if rank < 0 {
                        return Err("FEN has too many ranks".into());
                    }
                    file = 0;
                }
                '1'..='8' => {
                    file += ch.to_digit(10).unwrap() as i32;
                    if file > 8 {
                        return Err("FEN rank is not eight squares".into());
                    }
                }
                _ => {
                    let color = if ch.is_ascii_uppercase() {
                        Color::White
                    } else {
                        Color::Black
                    };
                    let kind = match ch.to_ascii_lowercase() {
                        'p' => PieceKind::Pawn,
                        'n' => PieceKind::Knight,
                        'b' => PieceKind::Bishop,
                        'r' => PieceKind::Rook,
                        'q' => PieceKind::Queen,
                        'k' => PieceKind::King,
                        _ => return Err(format!("invalid FEN piece '{ch}'")),
                    };
                    if !(0..8).contains(&file) || !(0..8).contains(&rank) {
                        return Err("FEN piece outside board".into());
                    }
                    position.put_piece((rank * 8 + file) as u8, color, kind);
                    file += 1;
                }
            }
        }
        if rank != 0 || file != 8 {
            return Err("FEN board has wrong shape".into());
        }

        position.turn = match fields[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err("invalid FEN side to move".into()),
        };

        if fields[2] != "-" {
            for ch in fields[2].chars() {
                position.castling |= match ch {
                    'K' => CASTLE_WHITE_KING,
                    'Q' => CASTLE_WHITE_QUEEN,
                    'k' => CASTLE_BLACK_KING,
                    'q' => CASTLE_BLACK_QUEEN,
                    _ => return Err("invalid FEN castling field".into()),
                };
            }
        }

        if fields[3] != "-" {
            let bytes = fields[3].as_bytes();
            if bytes.len() != 2
                || !(b'a'..=b'h').contains(&bytes[0])
                || !(b'1'..=b'8').contains(&bytes[1])
            {
                return Err("invalid FEN en passant square".into());
            }
            position.ep = Some((bytes[1] - b'1') * 8 + (bytes[0] - b'a'));
        }

        position.halfmove = fields.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        position.fullmove = fields.get(5).and_then(|s| s.parse().ok()).unwrap_or(1);
        position.hash = 0;
        for square in 0..64u8 {
            if let Some((color, kind)) = decode_piece(position.mailbox[square as usize]) {
                position.hash ^= ZOBRIST.piece[color.index() * 6 + kind.index()][square as usize];
            }
        }
        position.hash ^= ZOBRIST.castling[position.castling as usize];
        if let Some(ep) = position.ep {
            position.hash ^= ZOBRIST.ep[ep as usize];
        }
        if position.turn == Color::Black {
            position.hash ^= ZOBRIST.turn;
        }
        position.validate_fen()?;
        Ok(position)
    }

    fn validate_fen(&self) -> Result<(), String> {
        if self.pieces[0][PieceKind::King.index()].count_ones() != 1
            || self.pieces[1][PieceKind::King.index()].count_ones() != 1
        {
            return Err("each side must have exactly one king".into());
        }

        for square in 0..64u8 {
            let Some(piece) = self.piece_at(square) else {
                continue;
            };
            if piece.kind == PieceKind::Pawn && !(8..56).contains(&square) {
                return Err("pawn on the first or eighth rank".into());
            }
        }

        let home = |color: Color, file: u8, kind: PieceKind| {
            let rank = if color == Color::White { 0 } else { 7 };
            self.piece_at(rank * 8 + file) == Some(Piece { color, kind })
        };
        if self.castling & CASTLE_WHITE_KING != 0
            && !(home(Color::White, 4, PieceKind::King) && home(Color::White, 7, PieceKind::Rook))
        {
            return Err("white kingside castling right needs Ke1 and Rh1".into());
        }
        if self.castling & CASTLE_WHITE_QUEEN != 0
            && !(home(Color::White, 4, PieceKind::King) && home(Color::White, 0, PieceKind::Rook))
        {
            return Err("white queenside castling right needs Ke1 and Ra1".into());
        }
        if self.castling & CASTLE_BLACK_KING != 0
            && !(home(Color::Black, 4, PieceKind::King) && home(Color::Black, 7, PieceKind::Rook))
        {
            return Err("black kingside castling right needs Ke8 and Rh8".into());
        }
        if self.castling & CASTLE_BLACK_QUEEN != 0
            && !(home(Color::Black, 4, PieceKind::King) && home(Color::Black, 0, PieceKind::Rook))
        {
            return Err("black queenside castling right needs Ke8 and Ra8".into());
        }

        if let Some(ep) = self.ep {
            let rank = ep / 8;
            let expected_rank = if self.turn == Color::White { 5 } else { 2 };
            if rank != expected_rank {
                return Err("en passant square is on the wrong rank".into());
            }
            if self.piece_at(ep).is_some() {
                return Err("en passant target square is occupied".into());
            }
            let pawn_square = if self.turn == Color::White {
                ep.wrapping_sub(8)
            } else {
                ep.wrapping_add(8)
            };
            let pawn = self.piece_at(pawn_square);
            if pawn
                != Some(Piece {
                    color: self.turn.opposite(),
                    kind: PieceKind::Pawn,
                })
            {
                return Err("en passant square has no double-pushed pawn".into());
            }
        }

        if self.in_check(self.turn.opposite()) {
            return Err("the side that just moved is in check".into());
        }
        Ok(())
    }

    fn put_piece(&mut self, square: u8, color: Color, kind: PieceKind) {
        let code = piece_code(color, kind);
        self.mailbox[square as usize] = code;
        self.colors[color.index()] |= 1u64 << square;
        self.pieces[color.index()][kind.index()] |= 1u64 << square;
        self.hash ^= ZOBRIST.piece[color.index() * 6 + kind.index()][square as usize];
        if kind == PieceKind::King {
            self.king_sq[color.index()] = square;
        }
    }

    fn take_piece(&mut self, square: u8) -> u8 {
        let code = self.mailbox[square as usize];
        if code == 0 {
            return 0;
        }
        if let Some((color, kind)) = decode_piece(code) {
            self.mailbox[square as usize] = 0;
            self.colors[color.index()] &= !(1u64 << square);
            self.pieces[color.index()][kind.index()] &= !(1u64 << square);
            self.hash ^= ZOBRIST.piece[color.index() * 6 + kind.index()][square as usize];
        }
        code
    }

    pub fn piece_at(&self, square: u8) -> Option<Piece> {
        decode_piece(self.mailbox[square as usize]).map(|(color, kind)| Piece { color, kind })
    }

    fn occupancy(&self) -> u64 {
        self.colors[0] | self.colors[1]
    }

    pub fn is_in_check(&self) -> bool {
        self.in_check(self.turn)
    }

    pub fn insufficient_material(&self) -> bool {
        let pawns =
            self.pieces[0][PieceKind::Pawn.index()] | self.pieces[1][PieceKind::Pawn.index()];
        let rooks =
            self.pieces[0][PieceKind::Rook.index()] | self.pieces[1][PieceKind::Rook.index()];
        let queens =
            self.pieces[0][PieceKind::Queen.index()] | self.pieces[1][PieceKind::Queen.index()];
        if pawns | rooks | queens != 0 {
            return false;
        }
        let knights =
            self.pieces[0][PieceKind::Knight.index()] | self.pieces[1][PieceKind::Knight.index()];
        let bishops =
            self.pieces[0][PieceKind::Bishop.index()] | self.pieces[1][PieceKind::Bishop.index()];
        let minors = knights.count_ones() + bishops.count_ones();
        match minors {
            0 | 1 => true,
            2 if knights == 0 => {
                let first = bishops.trailing_zeros() as u8;
                let rest = bishops & (bishops - 1);
                let second = rest.trailing_zeros() as u8;
                let light = |sq: u8| ((sq % 8) + (sq / 8)) % 2 == 1;
                light(first) == light(second)
            }
            _ => false,
        }
    }

    /// A canonical key for repetition detection. En passant is included only
    /// when the side to move actually has a pawn able to capture.
    pub fn repetition_key(&self) -> u64 {
        const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
        const FNV_PRIME: u64 = 1099511628211;
        let mut hash = FNV_OFFSET;
        for &code in &self.mailbox {
            hash ^= code as u64;
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        hash ^= match self.turn {
            Color::White => 0,
            Color::Black => 1,
        };
        hash = hash.wrapping_mul(FNV_PRIME);
        hash ^= self.castling as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
        if self.has_en_passant_capture() {
            hash ^= self.ep.unwrap_or(0) as u64 + 1;
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        hash
    }

    fn has_en_passant_capture(&self) -> bool {
        let Some(ep) = self.ep else {
            return false;
        };
        let target_rank = ep / 8;
        let (pawn_rank, color) = match self.turn {
            Color::White => (4, Color::White),
            Color::Black => (3, Color::Black),
        };
        if target_rank != if self.turn == Color::White { 5 } else { 2 } {
            return false;
        }
        let file = ep % 8;
        for df in [-1i8, 1] {
            let file = file as i8 + df;
            if !(0..8).contains(&file) {
                continue;
            }
            let square = pawn_rank * 8 + file as u8;
            if self.piece_at(square)
                != Some(Piece {
                    color,
                    kind: PieceKind::Pawn,
                })
            {
                continue;
            }
            // A pinned pawn cannot legally capture en passant, so it must not
            // make two otherwise identical positions look different.
            let mut copy = self.clone();
            copy.make_move(Move {
                from: square,
                to: ep,
                promotion: None,
                flags: FLAG_EN_PASSANT,
            });
            if !copy.in_check(color) {
                return true;
            }
        }
        false
    }

    fn in_check(&self, color: Color) -> bool {
        self.is_attacked(self.king_sq[color.index()], color.opposite())
    }

    pub fn is_attacked(&self, square: u8, by: Color) -> bool {
        let occupancy = self.occupancy();
        let pawns = self.pieces[by.index()][PieceKind::Pawn.index()];
        if TABLES.pawn[by.opposite().index()][square as usize] & pawns != 0 {
            return true;
        }
        if TABLES.knight[square as usize] & self.pieces[by.index()][PieceKind::Knight.index()] != 0
        {
            return true;
        }
        if TABLES.king[square as usize] & self.pieces[by.index()][PieceKind::King.index()] != 0 {
            return true;
        }
        let rooks_queens = self.pieces[by.index()][PieceKind::Rook.index()]
            | self.pieces[by.index()][PieceKind::Queen.index()];
        let bishops_queens = self.pieces[by.index()][PieceKind::Bishop.index()]
            | self.pieces[by.index()][PieceKind::Queen.index()];
        if sliding_attacks(square, occupancy, &ROOK_DIRECTIONS) & rooks_queens != 0 {
            return true;
        }
        if sliding_attacks(square, occupancy, &BISHOP_DIRECTIONS) & bishops_queens != 0 {
            return true;
        }
        false
    }

    fn generate_pseudo(&self, list: &mut MoveList) {
        let us = self.turn;
        let them = us.opposite();
        let own = self.colors[us.index()];
        let enemy = self.colors[them.index()];
        let occupancy = own | enemy;
        let forward = us.forward();
        let start_rank = if us == Color::White { 1 } else { 6 };
        let promotion_rank = if us == Color::White { 7 } else { 0 };

        let mut pawns = self.pieces[us.index()][PieceKind::Pawn.index()];
        while pawns != 0 {
            let square = pawns.trailing_zeros() as u8;
            pawns &= pawns - 1;
            let file = (square % 8) as i8;
            let rank = (square / 8) as i8;
            let one_rank = rank + forward;
            if (0..8).contains(&one_rank) {
                let one = (one_rank * 8) as u8 + file as u8;
                if occupancy & (1u64 << one) == 0 {
                    if one_rank == promotion_rank {
                        for kind in [
                            PieceKind::Queen,
                            PieceKind::Rook,
                            PieceKind::Bishop,
                            PieceKind::Knight,
                        ] {
                            list.push(Move::promotion(square, one, kind));
                        }
                    } else {
                        list.push(Move::new(square, one));
                        if rank == start_rank {
                            let two = (rank + forward * 2) * 8 + file;
                            if occupancy & (1u64 << two as u8) == 0 {
                                let mut mv = Move::new(square, two as u8);
                                mv.flags |= FLAG_DOUBLE_PUSH;
                                list.push(mv);
                            }
                        }
                    }
                }
                for df in [-1i8, 1] {
                    let f = file + df;
                    if !(0..8).contains(&f) {
                        continue;
                    }
                    let to = (one_rank * 8 + f) as u8;
                    let target = 1u64 << to;
                    let is_ep = self.ep == Some(to);
                    if enemy & target != 0 || is_ep {
                        if one_rank == promotion_rank {
                            for kind in [
                                PieceKind::Queen,
                                PieceKind::Rook,
                                PieceKind::Bishop,
                                PieceKind::Knight,
                            ] {
                                list.push(Move::promotion(square, to, kind));
                            }
                        } else {
                            let mut mv = Move::new(square, to);
                            if is_ep {
                                mv.flags |= FLAG_EN_PASSANT;
                            }
                            list.push(mv);
                        }
                    }
                }
            }
        }

        let mut knights = self.pieces[us.index()][PieceKind::Knight.index()];
        while knights != 0 {
            let from = knights.trailing_zeros() as u8;
            knights &= knights - 1;
            let mut targets = TABLES.knight[from as usize] & !own;
            while targets != 0 {
                let to = targets.trailing_zeros() as u8;
                targets &= targets - 1;
                if decode_piece(self.mailbox[to as usize])
                    .is_some_and(|(color, kind)| color == them && kind == PieceKind::King)
                {
                    continue;
                }
                list.push(Move::new(from, to));
            }
        }

        for (kind, directions) in [
            (PieceKind::Bishop, BISHOP_DIRECTIONS.as_slice()),
            (PieceKind::Rook, ROOK_DIRECTIONS.as_slice()),
        ] {
            let mut pieces = self.pieces[us.index()][kind.index()];
            while pieces != 0 {
                let from = pieces.trailing_zeros() as u8;
                pieces &= pieces - 1;
                let mut targets = sliding_attacks(from, occupancy, directions) & !own;
                while targets != 0 {
                    let to = targets.trailing_zeros() as u8;
                    targets &= targets - 1;
                    if decode_piece(self.mailbox[to as usize])
                        .is_some_and(|(color, kind)| color == them && kind == PieceKind::King)
                    {
                        continue;
                    }
                    list.push(Move::new(from, to));
                }
            }
        }

        let mut queens = self.pieces[us.index()][PieceKind::Queen.index()];
        while queens != 0 {
            let from = queens.trailing_zeros() as u8;
            queens &= queens - 1;
            let mut targets = sliding_attacks(from, occupancy, &BISHOP_DIRECTIONS)
                | sliding_attacks(from, occupancy, &ROOK_DIRECTIONS);
            targets &= !own;
            while targets != 0 {
                let to = targets.trailing_zeros() as u8;
                targets &= targets - 1;
                if decode_piece(self.mailbox[to as usize])
                    .is_some_and(|(color, kind)| color == them && kind == PieceKind::King)
                {
                    continue;
                }
                list.push(Move::new(from, to));
            }
        }

        let mut kings = self.pieces[us.index()][PieceKind::King.index()];
        while kings != 0 {
            let from = kings.trailing_zeros() as u8;
            kings &= kings - 1;
            let mut targets = TABLES.king[from as usize] & !own;
            while targets != 0 {
                let to = targets.trailing_zeros() as u8;
                targets &= targets - 1;
                list.push(Move::new(from, to));
            }
        }

        self.generate_castles(list);
    }

    fn generate_castles(&self, list: &mut MoveList) {
        let us = self.turn;
        let them = us.opposite();
        let home = if us == Color::White { 0 } else { 7 };
        let e = home * 8 + 4;
        if self.king_sq[us.index()] != e || self.in_check(us) {
            return;
        }
        let (king_flag, queen_flag) = if us == Color::White {
            (CASTLE_WHITE_KING, CASTLE_WHITE_QUEEN)
        } else {
            (CASTLE_BLACK_KING, CASTLE_BLACK_QUEEN)
        };
        if self.castling & king_flag != 0 {
            let rook = home * 8 + 7;
            if self.piece_at(rook)
                == Some(Piece {
                    color: us,
                    kind: PieceKind::Rook,
                })
                && self.mailbox[(home * 8 + 5) as usize] == 0
                && self.mailbox[(home * 8 + 6) as usize] == 0
                && !self.is_attacked(home * 8 + 5, them)
                && !self.is_attacked(home * 8 + 6, them)
            {
                let mut mv = Move::new(e, home * 8 + 6);
                mv.flags |= FLAG_CASTLE;
                list.push(mv);
            }
        }
        if self.castling & queen_flag != 0 {
            let rook = home * 8;
            if self.piece_at(rook)
                == Some(Piece {
                    color: us,
                    kind: PieceKind::Rook,
                })
                && self.mailbox[(home * 8 + 1) as usize] == 0
                && self.mailbox[(home * 8 + 2) as usize] == 0
                && self.mailbox[(home * 8 + 3) as usize] == 0
                && !self.is_attacked(home * 8 + 2, them)
                && !self.is_attacked(home * 8 + 3, them)
            {
                let mut mv = Move::new(e, home * 8 + 2);
                mv.flags |= FLAG_CASTLE;
                list.push(mv);
            }
        }
    }

    pub(crate) fn make_move(&mut self, mv: Move) -> Undo {
        let undo = Undo {
            captured: 0,
            moved: 0,
            castling: self.castling,
            ep: self.ep,
            halfmove: self.halfmove,
            fullmove: self.fullmove,
            hash: self.hash,
            king_sq: self.king_sq,
        };
        let mover = self.turn;
        let _mover_index = mover.index();
        let piece = self.piece_at(mv.from).expect("make_move from empty square");
        let moved = piece_code(mover, piece.kind);
        let capture_square = if mv.flag(FLAG_EN_PASSANT) {
            (mv.to as i8 - mover.forward() * 8) as u8
        } else {
            mv.to
        };
        let captured = self.mailbox[capture_square as usize];

        self.hash ^= ZOBRIST.castling[self.castling as usize];
        if let Some(ep) = self.ep {
            self.hash ^= ZOBRIST.ep[ep as usize];
        }

        if captured != 0 {
            self.take_piece(capture_square);
        }
        self.take_piece(mv.from);
        let promotion = mv.promotion;
        if let Some(kind) = promotion {
            self.put_piece(mv.to, mover, kind);
        } else {
            self.put_piece(mv.to, mover, piece.kind);
        }

        if mv.flag(FLAG_CASTLE) {
            let (rook_from, rook_to) = if mv.to % 8 == 6 {
                (mv.from + 3, mv.from + 1)
            } else {
                (mv.from - 4, mv.from - 1)
            };
            let rook = self.take_piece(rook_from);
            if decode_piece(rook).is_some() {
                self.put_piece(rook_to, mover, PieceKind::Rook);
            }
        }

        if piece.kind == PieceKind::King {
            self.castling &= match mover {
                Color::White => !(CASTLE_WHITE_KING | CASTLE_WHITE_QUEEN),
                Color::Black => !(CASTLE_BLACK_KING | CASTLE_BLACK_QUEEN),
            };
        }
        if piece.kind == PieceKind::Rook {
            match mv.from {
                0 => self.castling &= !CASTLE_WHITE_QUEEN,
                7 => self.castling &= !CASTLE_WHITE_KING,
                56 => self.castling &= !CASTLE_BLACK_QUEEN,
                63 => self.castling &= !CASTLE_BLACK_KING,
                _ => {}
            }
        }
        match capture_square {
            0 => self.castling &= !CASTLE_WHITE_QUEEN,
            7 => self.castling &= !CASTLE_WHITE_KING,
            56 => self.castling &= !CASTLE_BLACK_QUEEN,
            63 => self.castling &= !CASTLE_BLACK_KING,
            _ => {}
        }

        self.ep = if mv.flag(FLAG_DOUBLE_PUSH) {
            Some((mv.from as i8 + mover.forward() * 8) as u8)
        } else {
            None
        };
        self.hash ^= ZOBRIST.castling[self.castling as usize];
        if let Some(ep) = self.ep {
            self.hash ^= ZOBRIST.ep[ep as usize];
        }

        if piece.kind == PieceKind::Pawn || captured != 0 {
            self.halfmove = 0;
        } else {
            self.halfmove = self.halfmove.saturating_add(1);
        }
        if mover == Color::Black {
            self.fullmove = self.fullmove.saturating_add(1);
        }
        self.turn = mover.opposite();
        self.hash ^= ZOBRIST.turn;
        Undo {
            captured,
            moved,
            ..undo
        }
    }

    /// Undo the most recent move. The caller must pass the same move and the
    /// `Undo` returned by `make_move`.
    pub(crate) fn unmake_move(&mut self, mv: Move, undo: Undo) {
        let mover = self.turn.opposite();
        // Remove the piece that now sits on the destination square.
        let _ = self.take_piece(mv.to);
        if let Some((_, kind)) = decode_piece(undo.moved) {
            self.put_piece(mv.from, mover, kind);
        }
        if mv.flag(FLAG_CASTLE) {
            let (rook_from, rook_to) = if mv.to % 8 == 6 {
                (mv.from + 3, mv.from + 1)
            } else {
                (mv.from - 4, mv.from - 1)
            };
            let rook = self.take_piece(rook_to);
            if let Some((rook_color, rook_kind)) = decode_piece(rook) {
                self.put_piece(rook_from, rook_color, rook_kind);
            }
        }
        if undo.captured != 0 {
            let capture_square = if mv.flag(FLAG_EN_PASSANT) {
                (mv.to as i8 - mover.forward() * 8) as u8
            } else {
                mv.to
            };
            if let Some((color, kind)) = decode_piece(undo.captured) {
                self.put_piece(capture_square, color, kind);
            }
        }
        self.castling = undo.castling;
        self.ep = undo.ep;
        self.halfmove = undo.halfmove;
        self.fullmove = undo.fullmove;
        self.king_sq = undo.king_sq;
        self.turn = mover;
        self.hash = undo.hash;
    }

    pub(crate) fn legal_moves(&mut self) -> MoveList {
        let mover = self.turn;
        let mut pseudo = MoveList::new();
        self.generate_pseudo(&mut pseudo);
        let mut legal = MoveList::new();
        for &mv in pseudo.as_slice() {
            let undo = self.make_move(mv);
            if !self.in_check(mover) {
                legal.push(mv);
            }
            self.unmake_move(mv, undo);
        }
        legal
    }

    #[cfg(test)]
    fn recompute_hash(&self) -> u64 {
        let mut hash = 0;
        for square in 0..64u8 {
            if let Some((color, kind)) = decode_piece(self.mailbox[square as usize]) {
                hash ^= ZOBRIST.piece[color.index() * 6 + kind.index()][square as usize];
            }
        }
        hash ^= ZOBRIST.castling[self.castling as usize];
        if let Some(ep) = self.ep {
            hash ^= ZOBRIST.ep[ep as usize];
        }
        if self.turn == Color::Black {
            hash ^= ZOBRIST.turn;
        }
        hash
    }

    pub fn perft(&mut self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let moves = self.legal_moves();
        if depth == 1 {
            return moves.len() as u64;
        }
        let mut nodes = 0;
        for &mv in moves.as_slice() {
            let undo = self.make_move(mv);
            nodes += self.perft(depth - 1);
            self.unmake_move(mv, undo);
        }
        nodes
    }
}

// ------------------------------------------------------------------- levels

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Studio,
    Club,
    Master,
}

impl Level {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Studio => "Studio",
            Self::Club => "Club",
            Self::Master => "Master",
        }
    }

    pub const fn blurb(self) -> &'static str {
        match self {
            Self::Studio => "A forgiving, human-feeling game",
            Self::Club => "Sharp enough to punish loose pieces",
            Self::Master => "The full weight of the atelier",
        }
    }

    fn settings(self) -> SearchSettings {
        match self {
            Self::Studio => SearchSettings {
                max_depth: 2,
                time_ms: 160,
                node_limit: 60_000,
                sample_margin: 140,
                sample_count: 5,
                quiescence: false,
            },
            Self::Club => SearchSettings {
                max_depth: 4,
                time_ms: 650,
                node_limit: 500_000,
                sample_margin: 28,
                sample_count: 2,
                quiescence: true,
            },
            Self::Master => SearchSettings {
                max_depth: 7,
                time_ms: 1_800,
                node_limit: 2_500_000,
                sample_margin: 0,
                sample_count: 1,
                quiescence: true,
            },
        }
    }
}

#[derive(Clone, Copy)]
struct SearchSettings {
    max_depth: u32,
    time_ms: u64,
    node_limit: u64,
    sample_margin: i32,
    sample_count: usize,
    quiescence: bool,
}

// --------------------------------------------------------------- evaluation

const MATE_SCORE: i32 = 30_000;

const PHASE_WEIGHT: [i32; 6] = [0, 1, 1, 2, 4, 0];

fn sq(file: i32, rank: i32) -> i32 {
    rank * 8 + file
}

fn center_distance(square: u8, color: Color) -> i32 {
    let file = (square % 8) as i32;
    // Mirror the rank for Black so the measure is colour-relative;
    // otherwise Black's home-rank pieces are systematically scored as
    // further from the centre than White's.
    let rank = pawn_advance(square, color);
    (file - 3).abs() + (rank - 3).abs()
}

fn pawn_advance(square: u8, color: Color) -> i32 {
    let rank = (square / 8) as i32;
    if color == Color::White {
        rank
    } else {
        7 - rank
    }
}

fn evaluate(position: &Position) -> i32 {
    let mut mg = 0;
    let mut eg = 0;
    let mut phase = 0;
    let occupancy = position.occupancy();

    for color in [Color::White, Color::Black] {
        let sign = if color == Color::White { 1 } else { -1 };
        let mut color_mg = 0;
        let mut color_eg = 0;
        let pawns = position.pieces[color.index()][PieceKind::Pawn.index()];
        let enemy_pawns = position.pieces[color.opposite().index()][PieceKind::Pawn.index()];
        let mut pawn_files = [0u8; 8];

        let mut pieces = pawns;
        while pieces != 0 {
            let square = pieces.trailing_zeros() as u8;
            pieces &= pieces - 1;
            let file = (square % 8) as usize;
            pawn_files[file] += 1;
            let advance = pawn_advance(square, color);
            color_mg += 100 + advance * 7;
            color_eg += 100 + advance * 12;
        }
        for file in 0..8 {
            if pawn_files[file] > 1 {
                let doubled = (pawn_files[file] - 1) as i32;
                color_mg -= doubled * 12;
                color_eg -= doubled * 18;
            }
            let adjacent =
                (file > 0 && pawn_files[file - 1] > 0) || (file < 7 && pawn_files[file + 1] > 0);
            if pawn_files[file] > 0 && !adjacent {
                color_mg -= 10;
                color_eg -= 14;
            }
        }

        // Passed pawns: no enemy pawn on this or adjacent files ahead.
        let mut passed = pawns;
        while passed != 0 {
            let square = passed.trailing_zeros() as u8;
            passed &= passed - 1;
            let file = (square % 8) as i32;
            let rank = (square / 8) as i32;
            let direction = color.forward() as i32;
            let mut blocked = false;
            for df in -1..=1 {
                let f = file + df;
                if !(0..8).contains(&f) {
                    continue;
                }
                let mut r = rank + direction;
                while (0..8).contains(&r) {
                    if enemy_pawns & (1u64 << sq(f, r)) != 0 {
                        blocked = true;
                        break;
                    }
                    r += direction;
                }
            }
            if !blocked {
                let advance = pawn_advance(square, color);
                color_mg += 8 + advance * 5;
                color_eg += 14 + advance * 10;
            }
        }

        let mut knights = position.pieces[color.index()][PieceKind::Knight.index()];
        while knights != 0 {
            let square = knights.trailing_zeros() as u8;
            knights &= knights - 1;
            let central = 5 - center_distance(square, color);
            color_mg += 320 + central * 7;
            color_eg += 320 + central * 4;
            phase += PHASE_WEIGHT[PieceKind::Knight.index()];
        }

        let bishops = position.pieces[color.index()][PieceKind::Bishop.index()];
        if bishops.count_ones() >= 2 {
            color_mg += 24;
            color_eg += 34;
        }
        let mut bishop_pieces = bishops;
        while bishop_pieces != 0 {
            let square = bishop_pieces.trailing_zeros() as u8;
            bishop_pieces &= bishop_pieces - 1;
            let central = 5 - center_distance(square, color);
            color_mg += 330 + central * 5;
            color_eg += 330 + central * 6;
            phase += PHASE_WEIGHT[PieceKind::Bishop.index()];
        }

        let rooks = position.pieces[color.index()][PieceKind::Rook.index()];
        let mut rook_pieces = rooks;
        while rook_pieces != 0 {
            let square = rook_pieces.trailing_zeros() as u8;
            rook_pieces &= rook_pieces - 1;
            let central = 5 - center_distance(square, color);
            color_mg += 500 + central * 3;
            color_eg += 500 + central * 3;
            let file = (square % 8) as usize;
            if pawn_files[file] == 0 {
                color_mg += 11;
                color_eg += 18;
            }
            phase += PHASE_WEIGHT[PieceKind::Rook.index()];
        }

        let mut queens = position.pieces[color.index()][PieceKind::Queen.index()];
        while queens != 0 {
            let square = queens.trailing_zeros() as u8;
            queens &= queens - 1;
            let central = 5 - center_distance(square, color);
            color_mg += 900 + central * 2;
            color_eg += 900 + central * 2;
            phase += PHASE_WEIGHT[PieceKind::Queen.index()];
        }

        // Mobility: pseudo-legal destinations for the sliding and leaping
        // pieces (pawn moves are already rewarded by advancement above).
        {
            let own = position.colors[color.index()];
            let mut mobility: i32 = 0;
            let mut mob_knights = position.pieces[color.index()][PieceKind::Knight.index()];
            while mob_knights != 0 {
                let square = mob_knights.trailing_zeros() as u8;
                mob_knights &= mob_knights - 1;
                mobility += (TABLES.knight[square as usize] & !own).count_ones() as i32;
            }
            let mut mob_bishops = position.pieces[color.index()][PieceKind::Bishop.index()];
            while mob_bishops != 0 {
                let square = mob_bishops.trailing_zeros() as u8;
                mob_bishops &= mob_bishops - 1;
                let attacks = sliding_attacks(square, occupancy, &BISHOP_DIRECTIONS) & !own;
                mobility += attacks.count_ones() as i32;
            }
            let mut mob_rooks = position.pieces[color.index()][PieceKind::Rook.index()];
            while mob_rooks != 0 {
                let square = mob_rooks.trailing_zeros() as u8;
                mob_rooks &= mob_rooks - 1;
                let attacks = sliding_attacks(square, occupancy, &ROOK_DIRECTIONS) & !own;
                mobility += attacks.count_ones() as i32;
            }
            let mut mob_queens = position.pieces[color.index()][PieceKind::Queen.index()];
            while mob_queens != 0 {
                let square = mob_queens.trailing_zeros() as u8;
                mob_queens &= mob_queens - 1;
                let attacks = (sliding_attacks(square, occupancy, &BISHOP_DIRECTIONS)
                    | sliding_attacks(square, occupancy, &ROOK_DIRECTIONS))
                    & !own;
                mobility += attacks.count_ones() as i32;
            }
            color_mg += mobility * 2;
            color_eg += mobility * 3;
        }

        let king = position.king_sq[color.index()];
        let king_file = (king % 8) as i32;
        let king_rank = (king / 8) as i32;
        let home_rank = if color == Color::White { 0 } else { 7 };
        let castled = (king_file <= 2 || king_file >= 6) && king_rank == home_rank;
        color_mg += if castled {
            30
        } else {
            -king_file.abs().min(3) * 3
        };
        color_eg += 20 - center_distance(king, color) * 4;
        let shield = if color == Color::White { 1 } else { -1 };
        for df in -1..=1 {
            let file = king_file + df;
            if (0..8).contains(&file) {
                let rank = home_rank + shield;
                if pawns & (1u64 << sq(file, rank)) != 0 {
                    color_mg += 6;
                }
            }
        }

        mg += color_mg * sign;
        eg += color_eg * sign;
    }

    let phase = phase.clamp(0, 24);
    let blended = (mg * phase + eg * (24 - phase)) / 24;
    let white_score = if position.turn == Color::White {
        blended
    } else {
        -blended
    };
    white_score + 8
}

// -------------------------------------------------------------------- search

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy)]
struct Entry {
    key: u64,
    depth: u16,
    score: i32,
    boundary: Bound,
    best: Option<Move>,
}

struct TranspositionTable {
    entries: Vec<Entry>,
}

impl TranspositionTable {
    fn new() -> Self {
        Self {
            entries: vec![
                Entry {
                    key: 0,
                    depth: 0,
                    score: 0,
                    boundary: Bound::Exact,
                    best: None,
                };
                1 << 18
            ],
        }
    }

    fn index(&self, key: u64) -> usize {
        (key as usize) & (self.entries.len() - 1)
    }

    fn store(&mut self, key: u64, depth: u16, score: i32, boundary: Bound, best: Option<Move>) {
        let index = self.index(key);
        let entry = &mut self.entries[index];
        if depth >= entry.depth || entry.key != key {
            *entry = Entry {
                key,
                depth,
                score,
                boundary,
                best,
            };
        }
    }

    fn probe(&self, key: u64) -> Option<Entry> {
        let entry = self.entries[self.index(key)];
        (entry.key == key).then_some(entry)
    }
}

struct Searcher {
    tt: TranspositionTable,
    killers: [[Option<Move>; 2]; 64],
    history: [[i32; 64]; 64],
    nodes: u64,
    deadline: Instant,
    node_limit: u64,
    cancelled: Arc<AtomicBool>,
    quiescence: bool,
    rng: SplitMix64,
    path: Vec<u64>,
}

pub struct SearchResult {
    pub best_move: Option<String>,
    pub score: i32,
    pub depth: u32,
    pub nodes: u64,
    pub elapsed_ms: u64,
}

struct ScoredMove {
    mv: Move,
    score: i32,
    exact: bool,
}

impl Searcher {
    fn new(
        settings: SearchSettings,
        cancelled: Arc<AtomicBool>,
        seed: u64,
        path: Vec<u64>,
    ) -> Self {
        Self {
            tt: TranspositionTable::new(),
            killers: [[None; 2]; 64],
            history: [[0; 64]; 64],
            nodes: 0,
            deadline: Instant::now() + Duration::from_millis(settings.time_ms),
            node_limit: settings.node_limit,
            cancelled,
            quiescence: settings.quiescence,
            rng: SplitMix64(seed),
            path,
        }
    }

    fn out_of_time(&mut self) -> bool {
        self.nodes += 1;
        if self.cancelled.load(Ordering::Relaxed) || self.nodes >= self.node_limit {
            return true;
        }
        if self.nodes.is_multiple_of(1024) && Instant::now() >= self.deadline {
            return true;
        }
        false
    }

    fn move_score(&self, mv: Move, position: &Position, tt_move: Option<Move>, ply: usize) -> i32 {
        if Some(mv) == tt_move {
            return 1_000_000;
        }
        if let Some(piece) = position.piece_at(mv.to)
            && piece.kind != PieceKind::King
        {
            return 10_000 + piece.kind.value();
        }
        if mv.flag(FLAG_EN_PASSANT) {
            return 10_000 + PieceKind::Pawn.value();
        }
        if let Some(promotion) = mv.promotion {
            return 8_000 + promotion.value();
        }
        if let Some(killer) = self.killers[ply.min(63)][0]
            && killer == mv
        {
            return 5_000;
        }
        if let Some(killer) = self.killers[ply.min(63)][1]
            && killer == mv
        {
            return 4_000;
        }
        self.history[mv.from as usize][mv.to as usize]
    }

    fn order_moves(
        &self,
        moves: &mut MoveList,
        position: &Position,
        tt_move: Option<Move>,
        ply: usize,
    ) {
        let len = moves.len();
        let mut scores = [0i32; 512];
        for i in 0..len {
            scores[i] = self.move_score(moves.moves[i], position, tt_move, ply);
        }
        for i in 1..len {
            let move_i = moves.moves[i];
            let score_i = scores[i];
            let mut j = i;
            while j > 0 && scores[j - 1] < score_i {
                moves.moves[j] = moves.moves[j - 1];
                scores[j] = scores[j - 1];
                j -= 1;
            }
            moves.moves[j] = move_i;
            scores[j] = score_i;
        }
    }

    fn report_cutoff(&mut self, mv: Move, ply: usize) {
        let ply = ply.min(63);
        if self.killers[ply][0] != Some(mv) {
            self.killers[ply][1] = self.killers[ply][0];
            self.killers[ply][0] = Some(mv);
        }
        let entry = &mut self.history[mv.from as usize][mv.to as usize];
        *entry = entry.saturating_add(1);
    }

    fn make(&mut self, position: &mut Position, mv: Move) -> Undo {
        let undo = position.make_move(mv);
        self.path.push(position.repetition_key());
        undo
    }

    fn unmake(&mut self, position: &mut Position, mv: Move, undo: Undo) {
        self.path.pop();
        position.unmake_move(mv, undo);
    }

    fn is_repetition(&self, position: &Position) -> bool {
        if position.halfmove < 8 {
            return false;
        }
        let Some(&key) = self.path.last() else {
            return false;
        };
        let window = (position.halfmove as usize + 1).min(self.path.len());
        self.path[self.path.len() - window..]
            .iter()
            .filter(|&&seen| seen == key)
            .count()
            >= 3
    }

    fn quiescence(
        &mut self,
        position: &mut Position,
        mut alpha: i32,
        beta: i32,
        ply: usize,
    ) -> i32 {
        if self.out_of_time() {
            return 0;
        }
        if ply >= MAX_PLY {
            return evaluate(position);
        }

        let in_check = position.is_in_check();
        if self.is_repetition(position) {
            if in_check && position.legal_moves().is_empty() {
                return -MATE_SCORE + ply as i32;
            }
            return 0;
        }
        if in_check {
            let mut moves = position.legal_moves();
            if moves.is_empty() {
                return -MATE_SCORE + ply as i32;
            }
            if position.halfmove >= 100 || position.insufficient_material() {
                return 0;
            }
            self.order_moves(&mut moves, position, None, ply);
            for &mv in moves.as_slice() {
                let undo = self.make(position, mv);
                let score = -self.quiescence(position, -beta, -alpha, ply + 1);
                self.unmake(position, mv, undo);
                if score >= beta {
                    return score;
                }
                if score > alpha {
                    alpha = score;
                }
            }
            return alpha;
        }

        if position.halfmove >= 100 || position.insufficient_material() {
            return 0;
        }

        let stand_pat = evaluate(position);
        if stand_pat >= beta {
            return stand_pat;
        }
        if stand_pat > alpha {
            alpha = stand_pat;
        }
        if !self.quiescence {
            return alpha;
        }

        let them = position.turn.opposite();
        let opponent_pieces = position.colors[them.index()];
        let ep = position.ep;
        let mut pseudo = MoveList::new();
        position.generate_pseudo(&mut pseudo);
        let mut moves = MoveList::new();
        for &mv in pseudo.as_slice() {
            let is_capture = mv.flag(FLAG_EN_PASSANT)
                || opponent_pieces & (1u64 << mv.to) != 0
                || ep == Some(mv.to);
            if is_capture || mv.promotion.is_some() {
                moves.push(mv);
            }
        }
        self.order_moves(&mut moves, position, None, ply);

        for &mv in moves.as_slice() {
            let mover = position.turn;
            let undo = self.make(position, mv);
            if position.in_check(mover) {
                self.unmake(position, mv, undo);
                continue;
            }
            let score = -self.quiescence(position, -beta, -alpha, ply + 1);
            self.unmake(position, mv, undo);
            if score >= beta {
                return score;
            }
            if score > alpha {
                alpha = score;
            }
        }
        alpha
    }

    fn negamax(
        &mut self,
        position: &mut Position,
        mut depth: i32,
        mut alpha: i32,
        beta: i32,
        ply: usize,
    ) -> i32 {
        if self.out_of_time() {
            return 0;
        }
        if ply >= MAX_PLY {
            return evaluate(position);
        }

        let in_check = position.is_in_check();
        if self.is_repetition(position) {
            if in_check && position.legal_moves().is_empty() {
                return -MATE_SCORE + ply as i32;
            }
            return 0;
        }
        if position.halfmove >= 100 || position.insufficient_material() {
            if in_check && position.legal_moves().is_empty() {
                return -MATE_SCORE + ply as i32;
            }
            return 0;
        }

        let hash = tt_key(position);
        let tt = self.tt.probe(hash);
        let tt_move = tt.and_then(|entry| entry.best);
        if let Some(mut entry) = tt {
            entry.score = tt_denormalize(entry.score, ply);
            if entry.depth as i32 >= depth {
                match entry.boundary {
                    Bound::Exact => return entry.score,
                    Bound::Lower if entry.score >= beta => return entry.score,
                    Bound::Upper if entry.score <= alpha => return entry.score,
                    _ => {}
                }
            }
        }

        if in_check {
            depth += 1;
        }
        if depth <= 0 {
            return self.quiescence(position, alpha, beta, ply);
        }

        let mut moves = position.legal_moves();
        if moves.is_empty() {
            return if in_check {
                -MATE_SCORE + ply as i32
            } else {
                0
            };
        }
        self.order_moves(&mut moves, position, tt_move, ply);

        let original_alpha = alpha;
        let mut best_score = -MATE_SCORE;
        let mut best_move = None;
        let mut legal_seen = 0;
        for &mv in moves.as_slice() {
            let undo = self.make(position, mv);
            legal_seen += 1;
            let score = if legal_seen == 1 {
                -self.negamax(position, depth - 1, -beta, -alpha, ply + 1)
            } else {
                let mut score = -self.negamax(position, depth - 1, -alpha - 1, -alpha, ply + 1);
                if score > alpha && score < beta {
                    score = -self.negamax(position, depth - 1, -beta, -alpha, ply + 1);
                }
                score
            };
            self.unmake(position, mv, undo);
            if self.cancelled.load(Ordering::Relaxed) {
                return 0;
            }
            if score > best_score {
                best_score = score;
            }
            if score >= beta {
                self.report_cutoff(mv, ply);
                self.tt.store(
                    hash,
                    depth as u16,
                    tt_normalize(score, ply),
                    Bound::Lower,
                    Some(mv),
                );
                return score;
            }
            if score > alpha {
                alpha = score;
                best_move = Some(mv);
            }
        }
        let boundary = if best_score > original_alpha {
            Bound::Exact
        } else {
            Bound::Upper
        };
        self.tt.store(
            hash,
            depth as u16,
            tt_normalize(best_score, ply),
            boundary,
            best_move,
        );
        best_score
    }

    fn choose_root_move(
        &mut self,
        moves: &mut [ScoredMove],
        settings: SearchSettings,
    ) -> Option<Move> {
        if moves.is_empty() {
            return None;
        }
        moves.sort_by_key(|entry| std::cmp::Reverse(entry.score));
        let best_score = moves[0].score;
        let margin = settings.sample_margin.max(0);
        let candidates: Vec<&ScoredMove> = moves
            .iter()
            .filter(|entry| best_score - entry.score <= margin)
            .take(settings.sample_count.max(1))
            .collect();
        if candidates.len() <= 1 || margin == 0 {
            return Some(moves[0].mv);
        }
        // A slight preference for better moves, with a little room for the
        // occasional human-shaped choice at the lower levels.
        let total: usize = (1..=candidates.len()).sum();
        let mut pick = (self.rng.next() as usize) % total.max(1);
        for (index, candidate) in candidates.iter().enumerate() {
            let weight = candidates.len() - index;
            if pick < weight {
                return Some(candidate.mv);
            }
            pick -= weight;
        }
        Some(candidates[0].mv)
    }

    fn root(
        &mut self,
        position: &mut Position,
        settings: SearchSettings,
    ) -> (Option<Move>, i32, u32) {
        let mut best_move = None;
        let mut best_score = 0;
        let mut completed_depth = 0;

        for depth in 1..=settings.max_depth {
            if self.cancelled.load(Ordering::Relaxed) {
                break;
            }
            let mut moves = position.legal_moves();
            if moves.is_empty() {
                break;
            }
            let root_tt = self.tt.probe(tt_key(position)).and_then(|entry| entry.best);
            self.order_moves(&mut moves, position, root_tt, 0);
            let mut scored = Vec::with_capacity(moves.len());
            let mut alpha = -MATE_SCORE;
            let beta = MATE_SCORE;
            let mut exact_best = None;
            let mut aborted = false;
            for &mv in moves.as_slice() {
                let previous_alpha = alpha;
                let undo = self.make(position, mv);
                let score = -self.negamax(position, depth as i32 - 1, -beta, -alpha, 1);
                self.unmake(position, mv, undo);
                if self.nodes >= self.node_limit
                    || self.cancelled.load(Ordering::Relaxed)
                    || Instant::now() >= self.deadline
                {
                    aborted = true;
                    break;
                }
                scored.push(ScoredMove {
                    mv,
                    score,
                    exact: score > previous_alpha,
                });
                if score > alpha {
                    alpha = score;
                    exact_best = Some(mv);
                }
            }
            if aborted {
                break;
            }

            // Fail-soft alpha-beta returns upper bounds for moves that never
            // raise alpha. For levels that sample near-best moves, re-search
            // any possibly-close move with a full window so the margin is real.
            let margin = settings.sample_margin.max(0);
            if margin > 0 {
                // `alpha` is the exact best score: only moves that raised the
                // running root alpha were exact. Every non-exact score is an
                // upper bound, so this threshold safely catches all possible
                // candidates within the sampling margin.
                let bound = alpha;
                for entry in &mut scored {
                    if entry.exact || entry.score + margin < bound {
                        continue;
                    }
                    let undo = self.make(position, entry.mv);
                    let exact =
                        -self.negamax(position, depth as i32 - 1, -MATE_SCORE, MATE_SCORE, 1);
                    self.unmake(position, entry.mv, undo);
                    if self.nodes >= self.node_limit
                        || self.cancelled.load(Ordering::Relaxed)
                        || Instant::now() >= self.deadline
                    {
                        aborted = true;
                        break;
                    }
                    entry.score = exact;
                    entry.exact = true;
                }
            }
            if aborted {
                break;
            }
            if scored.is_empty() {
                break;
            }
            best_score = if margin > 0 {
                scored
                    .iter()
                    .map(|entry| entry.score)
                    .max()
                    .unwrap_or(alpha)
            } else {
                alpha
            };
            if margin == 0 {
                if let Some(choice) = exact_best {
                    best_move = Some(choice);
                    completed_depth = depth;
                }
            } else {
                scored.sort_by_key(|entry| std::cmp::Reverse(entry.score));
                if let Some(choice) = self.choose_root_move(&mut scored, settings) {
                    best_move = Some(choice);
                    completed_depth = depth;
                }
            }
            if best_score.abs() > MATE_SCORE - 100 {
                break;
            }
            if Instant::now() >= self.deadline {
                break;
            }
        }
        (best_move, best_score, completed_depth)
    }
}

// -------------------------------------------------------------------- API

pub fn search(fen: &str, level: Level, cancelled: Arc<AtomicBool>) -> SearchResult {
    search_with_history(fen, &[], level, cancelled)
}

/// Search with the game's prior repetition keys. `history` should end with the
/// current position; if it does not, the current key is appended.
pub fn search_with_history(
    fen: &str,
    history: &[u64],
    level: Level,
    cancelled: Arc<AtomicBool>,
) -> SearchResult {
    let started = Instant::now();
    let mut position = match Position::from_fen(fen) {
        Ok(position) => position,
        Err(_) => {
            return SearchResult {
                best_move: None,
                score: 0,
                depth: 0,
                nodes: 0,
                elapsed_ms: 0,
            };
        }
    };
    let settings = level.settings();
    let time_seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0);
    let seed = time_seed
        ^ (std::process::id() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ fen.bytes().fold(0u64, |hash, byte| {
            hash.wrapping_mul(1099511628211).wrapping_add(byte as u64)
        });
    let root_key = position.repetition_key();
    let mut path = history.to_vec();
    if path.last() != Some(&root_key) {
        path.push(root_key);
    }
    let mut searcher = Searcher::new(settings, cancelled, seed, path);
    let (best_move, score, depth) = searcher.root(&mut position, settings);
    SearchResult {
        best_move: best_move.map(Move::uci),
        score,
        depth,
        nodes: searcher.nodes,
        elapsed_ms: started.elapsed().as_millis() as u64,
    }
}

/// Canonical repetition key for a FEN position.
pub fn repetition_key(fen: &str) -> Result<u64, String> {
    Position::from_fen(fen).map(|position| position.repetition_key())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_position_perft() {
        let mut position = Position::start();
        assert_eq!(position.perft(1), 20);
        assert_eq!(position.perft(2), 400);
        assert_eq!(position.perft(3), 8_902);
        assert_eq!(position.perft(4), 197_281);
    }

    #[test]
    fn perft_reference_positions() {
        // Standard reference suite (chessprogramming wiki): position 3 is the
        // en-passant/pin torture test, position 4 covers castling and
        // promotions in a dense setting. Expected values are depths 1..=3,
        // with depth 4 for positions 3 and 4.
        let cases: &[(&str, [u64; 4])] = &[
            (
                "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
                [14, 191, 2812, 43238],
            ),
            (
                "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
                [6, 264, 9467, 422333],
            ),
            (
                "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
                [44, 1486, 62379, 0],
            ),
            (
                "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
                [46, 2079, 89890, 0],
            ),
        ];
        for (fen, expected) in cases {
            let mut position = Position::from_fen(fen).unwrap();
            for (depth, want) in expected.iter().enumerate() {
                if *want == 0 {
                    continue;
                }
                assert_eq!(
                    position.perft(depth as u32 + 1),
                    *want,
                    "{fen} depth {}",
                    depth + 1
                );
            }
        }
    }

    #[test]
    fn incremental_hash_matches_board() {
        let mut position = Position::start();
        assert_eq!(position.hash, position.recompute_hash());
        let mut made = Vec::new();
        for uci in [
            "e2e4", "e7e5", "g1f3", "b8c6", "f1b5", "a7a6", "b5a4", "g8f6",
        ] {
            let mv = position
                .legal_moves()
                .as_slice()
                .iter()
                .copied()
                .find(|mv| mv.uci() == uci)
                .unwrap_or_else(|| panic!("missing {uci}"));
            let undo = position.make_move(mv);
            assert_eq!(position.hash, position.recompute_hash(), "after {uci}");
            made.push((mv, undo));
        }
        for (mv, undo) in made.into_iter().rev() {
            position.unmake_move(mv, undo);
            assert_eq!(
                position.hash,
                position.recompute_hash(),
                "undo {}",
                mv.uci()
            );
        }
        assert_eq!(position.hash, Position::start().hash);
    }

    #[test]
    fn kiwipete_perft() {
        let mut position = Position::from_fen(
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        )
        .unwrap();
        assert_eq!(position.perft(1), 48);
        assert_eq!(position.perft(2), 2_039);
        assert_eq!(position.perft(3), 97_862);
    }

    #[test]
    fn en_passant_is_generated() {
        let mut position = Position::from_fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
        let moves = position.legal_moves();
        assert!(
            moves
                .as_slice()
                .iter()
                .any(|mv| mv.uci() == "e5d6" && mv.flag(FLAG_EN_PASSANT))
        );
    }

    #[test]
    fn promotion_and_castling_are_generated() {
        let mut position = Position::from_fen("r3k2r/8/8/8/8/8/4P3/R3K2R w KQkq - 0 1").unwrap();
        let moves = position.legal_moves();
        assert!(moves.as_slice().iter().any(|mv| mv.uci() == "e1g1"));
        assert!(moves.as_slice().iter().any(|mv| mv.uci() == "e1c1"));

        let mut promo = Position::from_fen("8/4P3/8/8/8/8/8/4K2k w - - 0 1").unwrap();
        let moves = promo.legal_moves();
        assert!(moves.as_slice().iter().any(|mv| mv.uci() == "e7e8q"));
    }

    #[test]
    fn finds_back_rank_mate() {
        let result = search(
            "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1",
            Level::Master,
            Arc::new(AtomicBool::new(false)),
        );
        assert_eq!(result.best_move.as_deref(), Some("a1a8"));
    }

    #[test]
    fn every_level_returns_a_legal_move() {
        for level in [Level::Studio, Level::Club, Level::Master] {
            let result = search(
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
                level,
                Arc::new(AtomicBool::new(false)),
            );
            let result_move = result.best_move.expect("engine should find a move");
            let mut position = Position::start();
            let legal = position
                .legal_moves()
                .as_slice()
                .iter()
                .any(|mv| mv.uci() == result_move);
            assert!(legal, "{level:?} returned illegal move {result_move}");
        }
    }

    #[test]
    fn finds_queen_mate() {
        let result = search(
            "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 1",
            Level::Master,
            Arc::new(AtomicBool::new(false)),
        );
        assert_eq!(result.best_move.as_deref(), Some("f3f7"));
    }

    #[test]
    fn takes_a_free_queen() {
        let result = search(
            "4k3/8/8/8/8/8/4q3/4K2R w - - 0 1",
            Level::Club,
            Arc::new(AtomicBool::new(false)),
        );
        assert_eq!(result.best_move.as_deref(), Some("e1e2"));
    }

    #[test]
    fn cancellation_is_respected() {
        let cancelled = Arc::new(AtomicBool::new(true));
        let result = search(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            Level::Master,
            cancelled,
        );
        assert!(result.best_move.is_none());
    }

    #[test]
    fn mate_in_one_is_not_sampled_away() {
        let fen = "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 1";
        for level in [Level::Studio, Level::Club] {
            for _ in 0..6 {
                let result = search(fen, level, Arc::new(AtomicBool::new(false)));
                let uci = result.best_move.expect("the engine finds a move");
                let mut position = Position::from_fen(fen).unwrap();
                let mv = position
                    .legal_moves()
                    .as_slice()
                    .iter()
                    .copied()
                    .find(|mv| mv.uci() == uci)
                    .expect("the engine move is legal");
                position.make_move(mv);
                assert!(
                    position.is_in_check() && position.legal_moves().is_empty(),
                    "{level:?} chose {uci}, which is not mate"
                );
            }
        }
    }

    #[test]
    fn quiescence_sees_checkmate_and_draws() {
        let settings = Level::Club.settings();
        let cancel = Arc::new(AtomicBool::new(false));
        let mut searcher = Searcher::new(settings, cancel, 7, Vec::new());

        let mut mate =
            Position::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3")
                .unwrap();
        searcher.path = vec![mate.repetition_key()];
        assert_eq!(
            searcher.quiescence(&mut mate, -MATE_SCORE, MATE_SCORE, 0),
            -MATE_SCORE
        );

        let mut fifty = Position::from_fen("7k/8/8/8/8/8/8/K5R1 w - - 100 80").unwrap();
        searcher.path = vec![fifty.repetition_key()];
        assert_eq!(
            searcher.quiescence(&mut fifty, -MATE_SCORE, MATE_SCORE, 0),
            0
        );

        let mut bare = Position::from_fen("7k/8/8/8/8/8/8/KB6 w - - 0 1").unwrap();
        searcher.path = vec![bare.repetition_key()];
        assert_eq!(
            searcher.quiescence(&mut bare, -MATE_SCORE, MATE_SCORE, 0),
            0
        );
    }

    #[test]
    fn finds_horizon_checkmate() {
        let result = search(
            "r1bq2rk/pp3pbp/2p1p1pQ/7P/3P4/2PB1N2/PP3PPR/2KR4 w - - 0 1",
            Level::Club,
            Arc::new(AtomicBool::new(false)),
        );
        assert_eq!(result.best_move.as_deref(), Some("h6h7"));
        assert!(result.score > MATE_SCORE - 100);
    }

    #[test]
    fn symmetric_position_evaluates_to_tempo_only() {
        // Material, placement and mobility are identical for both sides in
        // the start position, so the only asymmetry left is the tempo bonus.
        assert_eq!(evaluate(&Position::start()), 8);
    }

    #[test]
    fn tempo_favors_the_side_to_move() {
        let white = Position::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
        let black = Position::from_fen("4k3/8/8/8/8/8/4P3/4K3 b - - 0 1").unwrap();
        assert_eq!(evaluate(&white) + evaluate(&black), 16);
    }

    #[test]
    fn repetition_key_canonicalizes_en_passant() {
        let no_capture_ep =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1")
                .unwrap();
        let no_ep =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1")
                .unwrap();
        assert_eq!(no_capture_ep.repetition_key(), no_ep.repetition_key());

        let capture_ep = Position::from_fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
        let capture_no_ep = Position::from_fen("4k3/8/8/3pP3/8/8/8/4K3 w - - 0 1").unwrap();
        assert_ne!(capture_ep.repetition_key(), capture_no_ep.repetition_key());
    }

    #[test]
    fn invalid_fens_are_rejected() {
        for fen in [
            "8/8/8/8/8/8/8/8 w - - 0 1",
            "4k3/8/8/8/8/8/8/3KK3 w - - 0 1",
            "4P2k/8/8/8/8/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/8/4K3 w - e3 0 1",
            "4k3/8/8/8/8/8/8/4K3 w KQ - 0 1",
            "4k2R/8/8/8/8/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/8/4K3 w - d6 0 1",
            "88888888/8/8/8/8/8/8/4K2k w - - 0 1",
            "8/8/8/8/8/8/8/8/8/4K2k w - - 0 1",
        ] {
            assert!(
                Position::from_fen(fen).is_err(),
                "accepted invalid FEN {fen}"
            );
        }
    }
}
