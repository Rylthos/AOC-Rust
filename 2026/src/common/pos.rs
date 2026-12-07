use std::hash::Hash;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pos2<T> {
    pub x: T,
    pub y: T,
}

pub type Pos2_usize = Pos2<usize>;
pub type Pos2_isize = Pos2<isize>;

impl<T> Pos2<T> {
    pub fn new(x: T, y: T) -> Pos2<T> {
        Pos2 { x, y }
    }
}

impl<T> Add for Pos2<T>
where
    T: Add<Output = T>,
{
    type Output = Pos2<T>;

    fn add(self, rhs: Pos2<T>) -> Self::Output {
        Pos2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T> Pos2<T>
where
    T: Add<Output = T>,
    T: Div<isize, Output = T>,
{
    pub fn between(self, rhs: Pos2<T>) -> Pos2<T> {
        Pos2 {
            x: (self.x + rhs.x) / 2,
            y: (self.y + rhs.y) / 2,
        }
    }
}

impl<T> Sub for Pos2<T>
where
    T: Sub<Output = T>,
{
    type Output = Pos2<T>;

    fn sub(self, rhs: Pos2<T>) -> Self::Output {
        Pos2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T> Pos2<T> {}
