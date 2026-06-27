use std::ops::{Index, IndexMut};
use num_traits::{One, Zero};

pub struct Matrix<T> {
    data: Vec<T>,
    pub rows: usize,
    pub columns: usize,
}

impl <T> Matrix<T> {
    pub fn from_fn<F>(rows: usize, columns: usize, f: F) -> Self 
        where F: Fn(usize, usize) -> T
    {
        let mut data = Vec::with_capacity(rows * columns);
        for i in 0..rows {
            for j in 0..columns {
                data.push(f(i, j));
            }
        }
        Self { rows, columns, data }
    }

    pub fn line(&self, i: usize) -> &'_ [T] {
        &self.data[i * self.columns..(i+1) * self.columns]
    }
}

impl<T: Copy> Matrix<T> {
    pub fn transpose(&self) -> Self {
        Self::from_fn(self.columns, self.rows, |r, c| self[(c, r)])
    }

    pub fn swap_lines(&mut self, i: usize, j: usize) {
        for k in 0..self.columns {
            self.data.swap(i * self.columns + k, j * self.columns + k);
        }
    }
}

impl<T: Clone+Zero+One> Matrix<T> {
    pub fn identity(n: usize) -> Self {
        let mut data = vec![T::zero(); n*n];
        for i in 0..n {
            data[i*(n+1)] = T::one();
        }
      
        Matrix { data, rows: n, columns: n }
    }
}


impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;

    #[inline]
    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        &self.data[row * self.columns + col]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    #[inline]
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        &mut self.data[row * self.columns + col]
    }
}