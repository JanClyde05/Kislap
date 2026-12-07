//! Dense LU factorisation with partial pivoting.
//!
//! Student circuits have tens of unknowns, where a dense solve costs microseconds and beats a
//! sparse solver's bookkeeping. The factorisation is kept so that a linear circuit is factored
//! once per step size and then only back-substituted.

#[derive(Clone, Debug)]
pub struct LuSolver {
    n: usize,
    lu: Vec<f64>,
    perm: Vec<usize>,
}

impl LuSolver {
    pub fn new(n: usize) -> Self {
        Self {
            n,
            lu: vec![0.0; n * n],
            perm: (0..n).collect(),
        }
    }

    pub fn size(&self) -> usize {
        self.n
    }

    /// Factors the row-major `n * n` matrix. Returns `false` when it is singular.
    pub fn factor(&mut self, matrix: &[f64]) -> bool {
        let n = self.n;
        debug_assert_eq!(matrix.len(), n * n);
        self.lu.copy_from_slice(matrix);
        for (index, slot) in self.perm.iter_mut().enumerate() {
            *slot = index;
        }

        for k in 0..n {
            // Partial pivoting: the largest entry of the column goes on the diagonal.
            let mut pivot_row = k;
            let mut pivot_size = self.lu[k * n + k].abs();
            for row in (k + 1)..n {
                let size = self.lu[row * n + k].abs();
                if size > pivot_size {
                    pivot_size = size;
                    pivot_row = row;
                }
            }
            if !(pivot_size > 1e-22) {
                return false;
            }
            if pivot_row != k {
                for column in 0..n {
                    self.lu.swap(k * n + column, pivot_row * n + column);
                }
                self.perm.swap(k, pivot_row);
            }

            let pivot = self.lu[k * n + k];
            let (upper, lower) = self.lu.split_at_mut((k + 1) * n);
            let pivot_tail = &upper[k * n + k + 1..k * n + n];
            for row in lower.chunks_exact_mut(n) {
                let factor = row[k] / pivot;
                row[k] = factor;
                if factor != 0.0 {
                    for (target, source) in row[k + 1..].iter_mut().zip(pivot_tail) {
                        *target -= factor * source;
                    }
                }
            }
        }
        true
    }

    /// Solves `A x = b` with the stored factorisation.
    pub fn solve(&self, b: &[f64], x: &mut [f64]) {
        let n = self.n;
        for row in 0..n {
            let mut sum = b[self.perm[row]];
            let line = &self.lu[row * n..row * n + row];
            for (coefficient, value) in line.iter().zip(x.iter()) {
                sum -= coefficient * value;
            }
            x[row] = sum;
        }
        for row in (0..n).rev() {
            let mut sum = x[row];
            let line = &self.lu[row * n + row + 1..row * n + n];
            for (coefficient, value) in line.iter().zip(x[row + 1..].iter()) {
                sum -= coefficient * value;
            }
            x[row] = sum / self.lu[row * n + row];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_a_system_that_needs_pivoting() {
        // The first pivot is zero, so rows must be exchanged.
        let matrix = [0.0, 2.0, 1.0, 1.0, 1.0, 0.0, 2.0, 0.0, 3.0];
        let expected = [1.0, -2.0, 3.0];
        let mut b = [0.0; 3];
        for row in 0..3 {
            for column in 0..3 {
                b[row] += matrix[row * 3 + column] * expected[column];
            }
        }
        let mut solver = LuSolver::new(3);
        assert!(solver.factor(&matrix));
        let mut x = [0.0; 3];
        solver.solve(&b, &mut x);
        for (value, wanted) in x.iter().zip(expected) {
            assert!((value - wanted).abs() < 1e-12);
        }
    }

    #[test]
    fn reports_a_singular_matrix() {
        let matrix = [1.0, 2.0, 2.0, 4.0];
        let mut solver = LuSolver::new(2);
        assert!(!solver.factor(&matrix));
    }
}
