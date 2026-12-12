//! A small, complete chess rules engine.
//!
//! The board uses the usual 0..64 indexing: a1 = 0, h1 = 7, a8 = 56, h8 = 63.
//! It supports every rule needed by the atelier: castling, en passant,
//! promotion, checks, checkmates, stalemates and the common draw conditions.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub const fn opposite(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }

    pub const fn forward(self) -> i8 {
        match self {
            Self::White => 1,
            Self::Black => -1,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::White => "White",
            Self::Black => "Black",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl Kind {
    pub const fn letter(self) -> &'static str {
        match self {
            Self::Pawn => "",
            Self::Knight => "N",
            Self::Bishop => "B",
            Self::Rook => "R",
            Self::Queen => "Q",
            Self::King => "K",
        }
    }

    pub const fn value(self) -> i32 {
        match self {
            Self::Pawn => 1,
            Self::Knight | Self::Bishop => 3,
            Self::Rook => 5,
            Self::Queen => 9,
            Self::King => 0,
        }
    }

    pub const fn glyph(self) -> char {
        match self {
            Self::Pawn => '\u{265f}',
            Self::Knight => '\u{265e}',
            Self::Bishop => '\u{265d}',
            Self::Rook => '\u{265c}',
            Self::Queen => '\u{265b}',
            Self::King => '\u{265a}',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Piece {
    pub color: Color,
    pub kind: Kind,
}

impl Piece {
    pub const fn new(color: Color, kind: Kind) -> Self {
        Self { color, kind }
    }

    pub fn glyph(self) -> char {
        // White pieces use the outlined glyphs, black pieces the filled ones.
        match (self.color, self.kind) {
            (Color::White, Kind::King) => '\u{2654}',
            (Color::White, Kind::Queen) => '\u{2655}',
            (Color::White, Kind::Rook) => '\u{2656}',
            (Color::White, Kind::Bishop) => '\u{2657}',
            (Color::White, Kind::Knight) => '\u{2658}',
            (Color::White, Kind::Pawn) => '\u{2659}',
            (Color::Black, kind) => kind.glyph(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Square(pub u8);

impl Square {
    pub const fn new(file: u8, rank: u8) -> Self {
        Self(rank * 8 + file)
    }

    pub const fn from_index(index: u8) -> Self {
        Self(index)
    }

    pub const fn index(self) -> usize {
        self.0 as usize
    }

    pub const fn file(self) -> u8 {
        self.0 % 8
    }

    pub const fn rank(self) -> u8 {
        self.0 / 8
    }

    pub fn name(self) -> String {
        format!("{}{}", (b'a' + self.file()) as char, self.rank() + 1)
    }

    pub fn is_light(self) -> bool {
        (self.file() + self.rank()) % 2 == 1
    }

    pub fn offset(self, df: i8, dr: i8) -> Option<Self> {
        let file = self.file() as i8 + df;
        let rank = self.rank() as i8 + dr;
        if (0..8).contains(&file) && (0..8).contains(&rank) {
            Some(Self::new(file as u8, rank as u8))
        } else {
            None
        }
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name())
    }
}

pub const A1: Square = Square(0);
pub const E1: Square = Square::new(4, 0);
pub const H1: Square = Square::new(7, 0);
pub const A8: Square = Square::new(0, 7);
pub const E8: Square = Square::new(4, 7);
pub const H8: Square = Square::new(7, 7);

pub const CASTLE_WHITE_KING: u8 = 1;
pub const CASTLE_WHITE_QUEEN: u8 = 2;
pub const CASTLE_BLACK_KING: u8 = 4;
pub const CASTLE_BLACK_QUEEN: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promotion: Option<Kind>,
    pub castle: bool,
    pub en_passant: bool,
    pub double_push: bool,
}

impl Move {
    pub const fn normal(from: Square, to: Square) -> Self {
        Self {
            from,
            to,
            promotion: None,
            castle: false,
            en_passant: false,
            double_push: false,
        }
    }

    pub fn is_capture(self, position: &Position) -> bool {
        self.en_passant || position.piece_at(self.to).is_some()
    }

    #[allow(dead_code)]
    pub fn uci(self) -> String {
        let mut out = format!("{}{}", self.from.name(), self.to.name());
        if let Some(kind) = self.promotion {
            out.push(kind.letter().to_ascii_lowercase().chars().next().unwrap());
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawReason {
    Stalemate,
    InsufficientMaterial,
    FiftyMoves,
    ThreefoldRepetition,
}

impl DrawReason {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Stalemate => "Stalemate",
            Self::InsufficientMaterial => "Insufficient material",
            Self::FiftyMoves => "Fifty-move rule",
            Self::ThreefoldRepetition => "Threefold repetition",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameStatus {
    Active,
    Check,
    Checkmate { winner: Color },
    Draw(DrawReason),
}

impl GameStatus {
    pub const fn is_over(self) -> bool {
        matches!(self, Self::Checkmate { .. } | Self::Draw(_))
    }
}

#[derive(Clone, Debug)]
pub struct Position {
    board: [Option<Piece>; 64],
    pub turn: Color,
    pub castling: u8,
    pub en_passant: Option<Square>,
    pub halfmove_clock: u32,
    pub fullmove_number: u32,
}

impl Default for Position {
    fn default() -> Self {
        Self::initial()
    }
}

impl Position {
    pub fn initial() -> Self {
        let mut board = [None; 64];
        let back_rank = [
            Kind::Rook,
            Kind::Knight,
            Kind::Bishop,
            Kind::Queen,
            Kind::King,
            Kind::Bishop,
            Kind::Knight,
            Kind::Rook,
        ];
        for (file, kind) in back_rank.into_iter().enumerate() {
            board[Square::new(file as u8, 0).index()] = Some(Piece::new(Color::White, kind));
            board[Square::new(file as u8, 7).index()] = Some(Piece::new(Color::Black, kind));
            board[Square::new(file as u8, 1).index()] = Some(Piece::new(Color::White, Kind::Pawn));
            board[Square::new(file as u8, 6).index()] = Some(Piece::new(Color::Black, Kind::Pawn));
        }
        Self {
            board,
            turn: Color::White,
            castling: CASTLE_WHITE_KING
                | CASTLE_WHITE_QUEEN
                | CASTLE_BLACK_KING
                | CASTLE_BLACK_QUEEN,
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
        }
    }

    #[allow(dead_code)]
    pub fn from_fen(fen: &str) -> Result<Self, String> {
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.len() < 4 {
            return Err("FEN needs at least 4 fields".into());
        }
        let mut board = [None; 64];
        let mut rank: i32 = 7;
        let mut file: i32 = 0;
        for ch in fields[0].chars() {
            match ch {
                '/' => {
                    if file != 8 {
                        return Err("rank is not 8 squares long".into());
                    }
                    rank -= 1;
                    if rank < 0 {
                        return Err("too many ranks".into());
                    }
                    file = 0;
                }
                '1'..='8' => {
                    file += ch.to_digit(10).unwrap() as i32;
                    if file > 8 {
                        return Err("rank is not 8 squares long".into());
                    }
                }
                _ => {
                    let color = if ch.is_ascii_uppercase() {
                        Color::White
                    } else {
                        Color::Black
                    };
                    let kind = match ch.to_ascii_lowercase() {
                        'p' => Kind::Pawn,
                        'n' => Kind::Knight,
                        'b' => Kind::Bishop,
                        'r' => Kind::Rook,
                        'q' => Kind::Queen,
                        'k' => Kind::King,
                        _ => return Err(format!("invalid piece '{ch}'")),
                    };
                    if !(0..8).contains(&file) || !(0..8).contains(&rank) {
                        return Err("piece outside board".into());
                    }
                    board[Square::new(file as u8, rank as u8).index()] =
                        Some(Piece::new(color, kind));
                    file += 1;
                }
            }
        }
        if file != 8 || rank != 0 {
            return Err("bad rank count".into());
        }
        let turn = match fields[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err("bad side to move".into()),
        };
        let mut castling = 0;
        if fields[2] != "-" {
            for ch in fields[2].chars() {
                castling |= match ch {
                    'K' => CASTLE_WHITE_KING,
                    'Q' => CASTLE_WHITE_QUEEN,
                    'k' => CASTLE_BLACK_KING,
                    'q' => CASTLE_BLACK_QUEEN,
                    _ => return Err("bad castling flags".into()),
                };
            }
        }
        let en_passant = if fields[3] == "-" {
            None
        } else {
            let bytes = fields[3].as_bytes();
            if bytes.len() != 2
                || !(b'a'..=b'h').contains(&bytes[0])
                || !(b'1'..=b'8').contains(&bytes[1])
            {
                return Err("bad en passant square".into());
            }
            Some(Square::new(bytes[0] - b'a', bytes[1] - b'1'))
        };
        let halfmove_clock = fields.get(4).and_then(|v| v.parse().ok()).unwrap_or(0);
        let fullmove_number = fields.get(5).and_then(|v| v.parse().ok()).unwrap_or(1);
        let position = Self {
            board,
            turn,
            castling,
            en_passant,
            halfmove_clock,
            fullmove_number,
        };
        position.validate_fen()?;
        Ok(position)
    }

    fn validate_fen(&self) -> Result<(), String> {
        let mut kings = [0u8; 2];
        for square in (0u8..64).map(Square) {
            let Some(piece) = self.piece_at(square) else {
                continue;
            };
            if piece.kind == Kind::King {
                kings[if piece.color == Color::White { 0 } else { 1 }] += 1;
            }
            if piece.kind == Kind::Pawn && (square.rank() == 0 || square.rank() == 7) {
                return Err("pawn on the first or eighth rank".into());
            }
        }
        if kings != [1, 1] {
            return Err("each side must have exactly one king".into());
        }

        let home = |color: Color, file: u8, kind: Kind| {
            let rank = if color == Color::White { 0 } else { 7 };
            Some(Piece::new(color, kind)) == self.piece_at(Square::new(file, rank))
        };
        if self.castling & CASTLE_WHITE_KING != 0
            && !(home(Color::White, 4, Kind::King) && home(Color::White, 7, Kind::Rook))
        {
            return Err("white kingside castling right needs Ke1 and Rh1".into());
        }
        if self.castling & CASTLE_WHITE_QUEEN != 0
            && !(home(Color::White, 4, Kind::King) && home(Color::White, 0, Kind::Rook))
        {
            return Err("white queenside castling right needs Ke1 and Ra1".into());
        }
        if self.castling & CASTLE_BLACK_KING != 0
            && !(home(Color::Black, 4, Kind::King) && home(Color::Black, 7, Kind::Rook))
        {
            return Err("black kingside castling right needs Ke8 and Rh8".into());
        }
        if self.castling & CASTLE_BLACK_QUEEN != 0
            && !(home(Color::Black, 4, Kind::King) && home(Color::Black, 0, Kind::Rook))
        {
            return Err("black queenside castling right needs Ke8 and Ra8".into());
        }

        if let Some(ep) = self.en_passant {
            let expected_rank = if self.turn == Color::White { 5 } else { 2 };
            if ep.rank() != expected_rank {
                return Err("en passant square is on the wrong rank".into());
            }
            if self.piece_at(ep).is_some() {
                return Err("en passant target square is occupied".into());
            }
            let pawn_rank = if self.turn == Color::White { 4 } else { 3 };
            let pawn = self.piece_at(Square::new(ep.file(), pawn_rank));
            if pawn != Some(Piece::new(self.turn.opposite(), Kind::Pawn)) {
                return Err("en passant square has no double-pushed pawn".into());
            }
        }

        if self.is_in_check(self.turn.opposite()) {
            return Err("the side that just moved is in check".into());
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub fn to_fen(&self) -> String {
        let mut placement = String::new();
        for rank in (0..8).rev() {
            let mut empty = 0;
            for file in 0..8 {
                match self.piece_at(Square::new(file, rank)) {
                    Some(piece) => {
                        if empty > 0 {
                            placement.push_str(&empty.to_string());
                            empty = 0;
                        }
                        let ch = match piece.kind {
                            Kind::Pawn => 'p',
                            Kind::Knight => 'n',
                            Kind::Bishop => 'b',
                            Kind::Rook => 'r',
                            Kind::Queen => 'q',
                            Kind::King => 'k',
                        };
                        placement.push(if piece.color == Color::White {
                            ch.to_ascii_uppercase()
                        } else {
                            ch
                        });
                    }
                    None => empty += 1,
                }
            }
            if empty > 0 {
                placement.push_str(&empty.to_string());
            }
            if rank > 0 {
                placement.push('/');
            }
        }
        let mut castling = String::new();
        if self.castling & CASTLE_WHITE_KING != 0 {
            castling.push('K');
        }
        if self.castling & CASTLE_WHITE_QUEEN != 0 {
            castling.push('Q');
        }
        if self.castling & CASTLE_BLACK_KING != 0 {
            castling.push('k');
        }
        if self.castling & CASTLE_BLACK_QUEEN != 0 {
            castling.push('q');
        }
        if castling.is_empty() {
            castling.push('-');
        }
        format!(
            "{} {} {} {} {} {}",
            placement,
            if self.turn == Color::White { "w" } else { "b" },
            castling,
            self.en_passant
                .map(Square::name)
                .unwrap_or_else(|| "-".into()),
            self.halfmove_clock,
            self.fullmove_number
        )
    }

    pub fn piece_at(&self, square: Square) -> Option<Piece> {
        self.board[square.index()]
    }

    pub fn set_piece(&mut self, square: Square, piece: Option<Piece>) {
        self.board[square.index()] = piece;
    }

    pub fn king_square(&self, color: Color) -> Option<Square> {
        self.board.iter().enumerate().find_map(|(index, slot)| {
            slot.filter(|p| p.color == color && p.kind == Kind::King)
                .map(|_| Square::from_index(index as u8))
        })
    }

    pub fn is_in_check(&self, color: Color) -> bool {
        self.king_square(color)
            .is_some_and(|king| self.is_attacked(king, color.opposite()))
    }

    pub fn is_attacked(&self, square: Square, by: Color) -> bool {
        let file = square.file() as i8;
        let rank = square.rank() as i8;

        // Pawns (look backwards from the target to where an attacker would stand).
        let pawn_rank = rank - by.forward();
        for df in [-1i8, 1] {
            let f = file + df;
            if (0..8).contains(&f)
                && (0..8).contains(&pawn_rank)
                && let Some(piece) = self.piece_at(Square::new(f as u8, pawn_rank as u8))
                && piece.color == by
                && piece.kind == Kind::Pawn
            {
                return true;
            }
        }

        // Knights.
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
            if (0..8).contains(&f)
                && (0..8).contains(&r)
                && let Some(piece) = self.piece_at(Square::new(f as u8, r as u8))
                && piece.color == by
                && piece.kind == Kind::Knight
            {
                return true;
            }
        }

        // Adjacent kings.
        for df in -1i8..=1 {
            for dr in -1i8..=1 {
                if df == 0 && dr == 0 {
                    continue;
                }
                let f = file + df;
                let r = rank + dr;
                if (0..8).contains(&f)
                    && (0..8).contains(&r)
                    && let Some(piece) = self.piece_at(Square::new(f as u8, r as u8))
                    && piece.color == by
                    && piece.kind == Kind::King
                {
                    return true;
                }
            }
        }

        // Sliding pieces.
        let rays = [
            (1, 0, Kind::Rook),
            (-1, 0, Kind::Rook),
            (0, 1, Kind::Rook),
            (0, -1, Kind::Rook),
            (1, 1, Kind::Bishop),
            (1, -1, Kind::Bishop),
            (-1, 1, Kind::Bishop),
            (-1, -1, Kind::Bishop),
        ];
        for (df, dr, kind) in rays {
            let mut f = file + df;
            let mut r = rank + dr;
            while (0..8).contains(&f) && (0..8).contains(&r) {
                if let Some(piece) = self.piece_at(Square::new(f as u8, r as u8)) {
                    if piece.color == by && (piece.kind == kind || piece.kind == Kind::Queen) {
                        return true;
                    }
                    break;
                }
                f += df;
                r += dr;
            }
        }

        false
    }

    fn pseudo_moves(&self, color: Color) -> Vec<Move> {
        let mut moves = Vec::with_capacity(64);
        for from in (0u8..64).map(Square) {
            let Some(piece) = self.piece_at(from) else {
                continue;
            };
            if piece.color != color {
                continue;
            }
            match piece.kind {
                Kind::Pawn => self.pawn_moves(from, piece, &mut moves),
                Kind::Knight => {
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
                        if let Some(to) = from.offset(df, dr)
                            && self.piece_at(to).is_none_or(|other| other.color != color)
                        {
                            moves.push(Move::normal(from, to));
                        }
                    }
                }
                Kind::Bishop => self.slider_moves(
                    from,
                    color,
                    &[(1, 1), (1, -1), (-1, 1), (-1, -1)],
                    &mut moves,
                ),
                Kind::Rook => {
                    self.slider_moves(from, color, &[(1, 0), (-1, 0), (0, 1), (0, -1)], &mut moves)
                }
                Kind::Queen => self.slider_moves(
                    from,
                    color,
                    &[
                        (1, 1),
                        (1, -1),
                        (-1, 1),
                        (-1, -1),
                        (1, 0),
                        (-1, 0),
                        (0, 1),
                        (0, -1),
                    ],
                    &mut moves,
                ),
                Kind::King => {
                    for df in -1i8..=1 {
                        for dr in -1i8..=1 {
                            if df == 0 && dr == 0 {
                                continue;
                            }
                            if let Some(to) = from.offset(df, dr)
                                && self.piece_at(to).is_none_or(|other| other.color != color)
                            {
                                moves.push(Move::normal(from, to));
                            }
                        }
                    }
                    self.castling_moves(from, color, &mut moves);
                }
            }
        }
        moves
    }

    fn slider_moves(
        &self,
        from: Square,
        color: Color,
        directions: &[(i8, i8)],
        moves: &mut Vec<Move>,
    ) {
        for &(df, dr) in directions {
            let mut current = from;
            while let Some(to) = current.offset(df, dr) {
                match self.piece_at(to) {
                    Some(piece) if piece.color == color => break,
                    Some(_) => {
                        moves.push(Move::normal(from, to));
                        break;
                    }
                    None => moves.push(Move::normal(from, to)),
                }
                current = to;
            }
        }
    }

    fn pawn_moves(&self, from: Square, piece: Piece, moves: &mut Vec<Move>) {
        let color = piece.color;
        let forward = color.forward();
        let start_rank = if color == Color::White { 1 } else { 6 };
        let promotion_rank = if color == Color::White { 7 } else { 0 };

        if let Some(one) = from.offset(0, forward)
            && self.piece_at(one).is_none()
        {
            self.push_pawn_move(from, one, color, promotion_rank, moves);
            if from.rank() == start_rank
                && let Some(two) = from.offset(0, forward * 2)
                && self.piece_at(two).is_none()
            {
                let mut mv = Move::normal(from, two);
                mv.double_push = true;
                moves.push(mv);
            }
        }
        for df in [-1i8, 1] {
            if let Some(to) = from.offset(df, forward) {
                let capture = self.piece_at(to).is_some_and(|other| other.color != color);
                let ep_capture = self.en_passant == Some(to);
                if capture {
                    self.push_pawn_move(from, to, color, promotion_rank, moves);
                } else if ep_capture {
                    let mut mv = Move::normal(from, to);
                    mv.en_passant = true;
                    moves.push(mv);
                }
            }
        }
    }

    fn push_pawn_move(
        &self,
        from: Square,
        to: Square,
        _color: Color,
        promotion_rank: u8,
        moves: &mut Vec<Move>,
    ) {
        if to.rank() == promotion_rank {
            for kind in [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight] {
                let mut mv = Move::normal(from, to);
                mv.promotion = Some(kind);
                moves.push(mv);
            }
        } else {
            moves.push(Move::normal(from, to));
        }
    }

    fn castling_moves(&self, from: Square, color: Color, moves: &mut Vec<Move>) {
        let (king_home, king_side, queen_side, king_flag, queen_flag) = match color {
            Color::White => (E1, H1, A1, CASTLE_WHITE_KING, CASTLE_WHITE_QUEEN),
            Color::Black => (E8, H8, A8, CASTLE_BLACK_KING, CASTLE_BLACK_QUEEN),
        };
        let Some(king) = self.king_square(color) else {
            return;
        };
        if from != king_home || king != king_home || self.is_in_check(color) {
            return;
        }
        let enemy = color.opposite();

        if self.castling & king_flag != 0 {
            let f1 = Square::new(5, king_home.rank());
            let g1 = Square::new(6, king_home.rank());
            let rook = self.piece_at(king_side);
            if rook == Some(Piece::new(color, Kind::Rook))
                && self.piece_at(f1).is_none()
                && self.piece_at(g1).is_none()
                && !self.is_attacked(f1, enemy)
                && !self.is_attacked(g1, enemy)
            {
                let mut mv = Move::normal(from, g1);
                mv.castle = true;
                moves.push(mv);
            }
        }
        if self.castling & queen_flag != 0 {
            let d1 = Square::new(3, king_home.rank());
            let c1 = Square::new(2, king_home.rank());
            let b1 = Square::new(1, king_home.rank());
            let rook = self.piece_at(queen_side);
            if rook == Some(Piece::new(color, Kind::Rook))
                && self.piece_at(d1).is_none()
                && self.piece_at(c1).is_none()
                && self.piece_at(b1).is_none()
                && !self.is_attacked(d1, enemy)
                && !self.is_attacked(c1, enemy)
            {
                let mut mv = Move::normal(from, c1);
                mv.castle = true;
                moves.push(mv);
            }
        }
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        let mover = self.turn;
        self.pseudo_moves(mover)
            .into_iter()
            .filter(|mv| {
                let after = self.apply_unchecked(*mv);
                !after.is_in_check(mover)
            })
            .collect()
    }

    pub fn legal_moves_from(&self, from: Square) -> Vec<Move> {
        self.legal_moves()
            .into_iter()
            .filter(|mv| mv.from == from)
            .collect()
    }

    pub fn apply(&self, mv: Move) -> Option<Position> {
        if !self.legal_moves().contains(&mv) {
            return None;
        }
        Some(self.apply_unchecked(mv))
    }

    pub fn apply_unchecked(&self, mv: Move) -> Position {
        debug_assert!(self.piece_at(mv.from).is_some(), "move from empty square");
        let mut next = self.clone();
        let mover = self.turn;
        let piece = self.piece_at(mv.from).unwrap();

        next.set_piece(mv.from, None);
        if mv.en_passant {
            let captured_square = Square::new(mv.to.file(), mv.from.rank());
            next.set_piece(captured_square, None);
        }
        next.set_piece(
            mv.to,
            Some(Piece {
                kind: mv.promotion.unwrap_or(piece.kind),
                color: mover,
            }),
        );

        if mv.castle {
            let (rook_from, rook_to) = match mv.to.file() {
                6 => (
                    Square::new(7, mv.from.rank()),
                    Square::new(5, mv.from.rank()),
                ),
                _ => (
                    Square::new(0, mv.from.rank()),
                    Square::new(3, mv.from.rank()),
                ),
            };
            let rook = next.piece_at(rook_from);
            next.set_piece(rook_from, None);
            next.set_piece(rook_to, rook);
        }

        // Castling rights are lost when the king or a rook moves, or a home rook
        // square is captured.
        if piece.kind == Kind::King {
            next.castling &= match mover {
                Color::White => !(CASTLE_WHITE_KING | CASTLE_WHITE_QUEEN),
                Color::Black => !(CASTLE_BLACK_KING | CASTLE_BLACK_QUEEN),
            };
        }
        if piece.kind == Kind::Rook {
            match mv.from {
                H1 => next.castling &= !CASTLE_WHITE_KING,
                A1 => next.castling &= !CASTLE_WHITE_QUEEN,
                H8 => next.castling &= !CASTLE_BLACK_KING,
                A8 => next.castling &= !CASTLE_BLACK_QUEEN,
                _ => {}
            }
        }
        match mv.to {
            H1 => next.castling &= !CASTLE_WHITE_KING,
            A1 => next.castling &= !CASTLE_WHITE_QUEEN,
            H8 => next.castling &= !CASTLE_BLACK_KING,
            A8 => next.castling &= !CASTLE_BLACK_QUEEN,
            _ => {}
        }

        next.en_passant = if mv.double_push {
            Some(Square::new(
                mv.from.file(),
                (mv.from.rank() as i16 + mover.forward() as i16) as u8,
            ))
        } else {
            None
        };
        if piece.kind == Kind::Pawn || mv.is_capture(self) {
            next.halfmove_clock = 0;
        } else {
            next.halfmove_clock += 1;
        }
        if mover == Color::Black {
            next.fullmove_number += 1;
        }
        next.turn = mover.opposite();
        next
    }

    pub fn status(&self) -> GameStatus {
        let moves = self.legal_moves();
        let checked = self.is_in_check(self.turn);
        if moves.is_empty() {
            if checked {
                return GameStatus::Checkmate {
                    winner: self.turn.opposite(),
                };
            }
            return GameStatus::Draw(DrawReason::Stalemate);
        }
        if self.halfmove_clock >= 100 {
            return GameStatus::Draw(DrawReason::FiftyMoves);
        }
        if self.insufficient_material() {
            return GameStatus::Draw(DrawReason::InsufficientMaterial);
        }
        if checked {
            GameStatus::Check
        } else {
            GameStatus::Active
        }
    }

    pub fn insufficient_material(&self) -> bool {
        let mut minors = Vec::new();
        for square in (0u8..64).map(Square) {
            if let Some(piece) = self.piece_at(square) {
                match piece.kind {
                    Kind::King => {}
                    Kind::Bishop | Kind::Knight => minors.push((piece, square)),
                    _ => return false,
                }
            }
        }
        match minors.len() {
            0 | 1 => true,
            2 => {
                // Only one bishop per side on the same colour complex is dead.
                minors.iter().all(|(p, _)| p.kind == Kind::Bishop)
                    && minors[0].1.is_light() == minors[1].1.is_light()
            }
            _ => false,
        }
    }

    /// Standard Algebraic Notation for a legal move in this position.
    pub fn san(&self, mv: Move) -> String {
        if mv.castle {
            let mut notation = if mv.to.file() == 6 { "O-O" } else { "O-O-O" }.to_string();
            notation.push_str(self.suffix_for(mv));
            return notation;
        }
        let piece = self.piece_at(mv.from).expect("legal move has a piece");
        let mut notation = String::new();
        if piece.kind != Kind::Pawn {
            notation.push_str(piece.kind.letter());
            let mut rivals: Vec<Move> = self
                .legal_moves()
                .into_iter()
                .filter(|candidate| {
                    candidate.from != mv.from
                        && candidate.to == mv.to
                        && self
                            .piece_at(candidate.from)
                            .is_some_and(|other| other.kind == piece.kind)
                })
                .collect();
            rivals.sort_by_key(|candidate| (candidate.from.file(), candidate.from.rank()));
            if !rivals.is_empty() {
                let same_file = rivals.iter().any(|r| r.from.file() == mv.from.file());
                let same_rank = rivals.iter().any(|r| r.from.rank() == mv.from.rank());
                if !same_file {
                    notation.push((b'a' + mv.from.file()) as char);
                } else if !same_rank {
                    notation.push((b'1' + mv.from.rank()) as char);
                } else {
                    notation.push((b'a' + mv.from.file()) as char);
                    notation.push((b'1' + mv.from.rank()) as char);
                }
            }
        } else if mv.is_capture(self) {
            notation.push((b'a' + mv.from.file()) as char);
        }
        if mv.is_capture(self) {
            notation.push('x');
        }
        notation.push_str(&mv.to.name());
        if let Some(promotion) = mv.promotion {
            notation.push('=');
            notation.push_str(match promotion {
                Kind::Queen => "Q",
                Kind::Rook => "R",
                Kind::Bishop => "B",
                _ => "N",
            });
        }
        notation.push_str(self.suffix_for(mv));
        notation
    }

    fn suffix_for(&self, mv: Move) -> &'static str {
        let after = self.apply_unchecked(mv);
        if after.is_in_check(after.turn) {
            if after.legal_moves().is_empty() {
                "#"
            } else {
                "+"
            }
        } else {
            ""
        }
    }

    #[allow(dead_code)]
    pub fn perft(&self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let moves = self.legal_moves();
        if depth == 1 {
            return moves.len() as u64;
        }
        moves
            .into_iter()
            .map(|mv| self.apply_unchecked(mv).perft(depth - 1))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_perft() {
        let position = Position::initial();
        assert_eq!(position.perft(1), 20);
        assert_eq!(position.perft(2), 400);
        assert_eq!(position.perft(3), 8_902);
    }

    #[test]
    fn kiwipete_perft() {
        let position = Position::from_fen(
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        )
        .unwrap();
        assert_eq!(position.perft(1), 48);
        assert_eq!(position.perft(2), 2_039);
        assert_eq!(position.perft(3), 97_862);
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
            let position = Position::from_fen(fen).unwrap();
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
    fn fen_roundtrip() {
        let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let position = Position::from_fen(fen).unwrap();
        assert_eq!(position.to_fen(), fen);
    }

    #[test]
    fn en_passant_is_legal_and_removes_pawn() {
        let position = Position::from_fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
        let mv = position
            .legal_moves()
            .into_iter()
            .find(|mv| mv.en_passant)
            .expect("en passant available");
        assert_eq!(mv.to, Square::new(3, 5));
        let after = position.apply(mv).unwrap();
        assert!(after.piece_at(Square::new(3, 4)).is_none());
        assert!(after.piece_at(Square::new(3, 5)).is_some());
    }

    #[test]
    fn castling_moves_both_pieces() {
        let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let short = position
            .legal_moves()
            .into_iter()
            .find(|mv| mv.castle && mv.to.file() == 6)
            .unwrap();
        let after = position.apply(short).unwrap();
        assert_eq!(after.piece_at(Square::new(6, 0)).unwrap().kind, Kind::King);
        assert_eq!(after.piece_at(Square::new(5, 0)).unwrap().kind, Kind::Rook);
    }

    #[test]
    fn castling_through_check_is_illegal() {
        let position = Position::from_fen("4kr2/8/8/8/8/8/8/4K2R w K - 0 1").unwrap();
        assert!(
            !position
                .legal_moves()
                .iter()
                .any(|mv| mv.castle && mv.to.file() == 6)
        );
    }

    #[test]
    fn promotion_offers_four_choices() {
        let position = Position::from_fen("8/4P3/8/8/8/8/8/4K2k w - - 0 1").unwrap();
        let promotions: Vec<_> = position
            .legal_moves()
            .into_iter()
            .filter(|mv| mv.promotion.is_some())
            .collect();
        assert_eq!(promotions.len(), 4);
        let knight_promotion = promotions
            .into_iter()
            .find(|mv| mv.promotion == Some(Kind::Knight))
            .unwrap();
        let after = position.apply(knight_promotion).unwrap();
        assert_eq!(
            after.piece_at(Square::new(4, 7)).unwrap().kind,
            Kind::Knight
        );
    }

    #[test]
    fn back_rank_mate_and_stalemate() {
        let mate = Position::from_fen("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1").unwrap();
        let mv = mate
            .legal_moves()
            .into_iter()
            .find(|mv| mv.from == Square::new(0, 0) && mv.to == Square::new(0, 7))
            .unwrap();
        let after = mate.apply(mv).unwrap();
        assert_eq!(
            after.status(),
            GameStatus::Checkmate {
                winner: Color::White
            }
        );

        let stalemate = Position::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
        assert_eq!(stalemate.status(), GameStatus::Draw(DrawReason::Stalemate));
    }

    #[test]
    fn san_disambiguates_and_marks_checks() {
        let position = Position::from_fen(
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        )
        .unwrap();
        let mv = position
            .legal_moves()
            .into_iter()
            .find(|mv| mv.uci() == "e1g1")
            .unwrap();
        assert_eq!(position.san(mv), "O-O");

        let back_rank = Position::from_fen("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1").unwrap();
        let mate = back_rank
            .legal_moves()
            .into_iter()
            .find(|mv| mv.to == Square::new(0, 7))
            .unwrap();
        assert_eq!(back_rank.san(mate), "Ra8#");
    }

    #[test]
    fn insufficient_material_is_precise() {
        let bare_kings = Position::from_fen("7k/8/8/8/8/8/8/K7 w - - 0 1").unwrap();
        assert!(bare_kings.insufficient_material());

        let same_colour_bishops = Position::from_fen("2b4k/8/8/8/8/8/8/KB6 b - - 0 1").unwrap();
        assert!(same_colour_bishops.insufficient_material());

        let opposite_bishops = Position::from_fen("5bk1/8/8/8/8/8/8/KB6 w - - 0 1").unwrap();
        assert!(!opposite_bishops.insufficient_material());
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

    #[test]
    fn fifty_move_rule() {
        let position = Position::from_fen("7k/8/8/8/8/8/8/K5R1 w - - 100 80").unwrap();
        assert_eq!(position.status(), GameStatus::Draw(DrawReason::FiftyMoves));
    }
}
