use std::hash::Hash;
use std::ops::Sub;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pos2<T> {
    pub x: T,
    pub y: T,
}

impl<T> Pos2<T> {
    pub fn new(x: T, y: T) -> Pos2<T> {
        Pos2 { x, y }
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
