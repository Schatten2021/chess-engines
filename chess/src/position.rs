use std::fmt::Formatter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    row: u8,
    col: u8,
}
impl Position {
    pub const fn new(row: u8, col: u8) -> Result<Self, InvalidPositionError> {
        if row < 8 && col < 8 {
            Ok(Self { row, col })
        } else {
            Err(InvalidPositionError {
                row_out_of_bounds: row >= 8,
                col_out_of_bounds: col >= 8,
            })
        }
    }
    pub const fn row(&self) -> u8 { self.row }
    pub const fn col(&self) -> u8 { self.col }
    pub const fn row_idx(&self) -> usize { self.row() as usize }
    pub const fn col_idx(&self) -> usize { self.col() as usize }
    pub const fn abs_dst_x(&self, other: Self) -> u8 {
        if self.col > other.col {
            self.col - other.col
        } else {
            other.col - self.col
        }
    }
    pub const fn abs_dst_y(&self, other: Self) -> u8 {
        if self.row > other.row {
            self.row - other.row
        } else {
            other.row - self.row
        }
    }
    pub const fn dst_x(&self, other: Self) -> i8 {
        other.col as i8 - self.col as i8
    }
    pub const fn dst_y(&self, other: Self) -> i8 {
        other.row as i8 - self.row as i8
    }
    pub const fn step_towards(&mut self, other: Self) -> Result<(), InvalidPositionError> {
        if let Err(e) = other.validate() { return Err(e) }
        if self.row > other.row {
            self.row -= 1;
        } else if self.row < other.row {
            self.row += 1;
        }
        if self.col > other.col {
            self.col -= 1;
        } else if self.col < other.col {
            self.col += 1;
        }
        Ok(())
    }
    pub const fn is_valid(&self) -> bool {
        self.row < 8 && self.col < 8
    }
    pub const fn validate(&self) -> Result<(), InvalidPositionError> {
        if self.is_valid() { return Ok(()) }
        Err(InvalidPositionError {
            row_out_of_bounds: self.row >= 8,
            col_out_of_bounds: self.col >= 8,
        })
    }
    pub const unsafe fn new_unchecked(row: u8, col: u8) -> Self { Self { row, col } }
    pub const fn const_eq(&self, other: Self) -> bool {
        self.row == other.row && self.col == other.col
    }
}


#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub struct InvalidPositionError {
    pub row_out_of_bounds: bool,
    pub col_out_of_bounds: bool,
}
impl core::fmt::Display for InvalidPositionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Error initializing position: {} index out of bounds", match (self.row_out_of_bounds, self.col_out_of_bounds) {
            (true, true) => "row and column",
            (true, false) => "row",
            (false, true) => "column",
            (false, false) => "no(?)"
        })
    }
}
