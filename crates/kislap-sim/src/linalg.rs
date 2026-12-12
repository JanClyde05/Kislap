//! LU factorisation for the matrix of a circuit, which is mostly nothing.
//!
//! A node is joined to three or four others, not to all thirty, and so a row of the matrix
//! holds three or four entries and nothing else. Worked through as a full matrix, most of
//! the sums are with nothing. This solver is told once which entries can be something (the
//! shape of the matrix, which is the wiring of the circuit and does not change while it
//! runs). The first time it is given numbers it looks for an order of the pivots that
//! keeps the nothing where it is: of the entries that are large enough for their column, the
//! one with the fewest others in its row and its column, as in Markowitz's rule that every
//! circuit simulator since SPICE has used. It then keeps that order, and the list of the
//! entries each pivot touches, and for every later matrix does only those sums.
//!
//! The order is right for the numbers it was found with. When they change so much that a
//! pivot is no longer large enough for its column (a diode that conducted lets go, and the
//! node behind it hangs on a hundred picofarads), the order is looked for again.

/// What counts as nothing for a pivot.
const NOTHING: f64 = 1e-22;
/// The share of the largest entry of its column that a pivot must have to be chosen, when
/// an order is looked for.
const CHOSEN: f64 = 0.1;
/// And the share it must still have for the order to be used again. It is well below the
/// first, so that an order is not looked for again at every small change.
const KEPT: f64 = 1e-3;

#[derive(Clone, Debug)]
pub struct LuSolver {
    n: usize,
    /// Which entries of the matrix can be something, row after row.
    shape: Vec<bool>,
    /// Whether an order of the pivots has been found.
    ordered: bool,
    /// The row and the column of each pivot, in the order they are taken.
    rows: Vec<usize>,
    cols: Vec<usize>,
    /// The matrix with its rows and columns in the order of the pivots, factored where it
    /// stands: below the diagonal what each row was taken from the others by, on it and to
    /// its right what is left.
    lu: Vec<f64>,
    /// For each pivot, the rows below it that have something in its column, and the columns
    /// to its right that have something in its row: `below[below_at[k]..below_at[k + 1]]`.
    below_at: Vec<usize>,
    below: Vec<usize>,
    right_at: Vec<usize>,
    right: Vec<usize>,
    /// Where each entry that can be something is in the matrix as it is given, and where
    /// it goes in `lu`.
    from: Vec<(usize, usize)>,
    /// The entries of `lu` that are nothing in the matrix and become something as it is
    /// factored.
    filled: Vec<usize>,
    /// The unknowns in the order of the pivots, while they are solved for.
    y: Vec<f64>,
    /// How often an order has been looked for.
    orders: u64,
    /// Whether every matrix is looked through for an entry outside the shape.
    checked: bool,
}

impl LuSolver {
    /// A solver for matrices in which any entry can be something.
    pub fn new(n: usize) -> Self {
        Self::with_shape(n, vec![true; n * n])
    }

    /// A solver for matrices that have something only where `shape` says so, row after
    /// row. The diagonal belongs to the shape whether it is named or not.
    pub fn with_shape(n: usize, mut shape: Vec<bool>) -> Self {
        assert_eq!(shape.len(), n * n, "the shape is not that of the matrix");
        for index in 0..n {
            shape[index * n + index] = true;
        }
        Self {
            n,
            shape,
            ordered: false,
            rows: (0..n).collect(),
            cols: (0..n).collect(),
            lu: vec![0.0; n * n],
            below_at: vec![0; n + 1],
            below: Vec::new(),
            right_at: vec![0; n + 1],
            right: Vec::new(),
            from: Vec::new(),
            filled: Vec::new(),
            y: vec![0.0; n],
            orders: 0,
            checked: false,
        }
    }

    pub fn size(&self) -> usize {
        self.n
    }

    /// How often an order of the pivots has been looked for.
    pub fn orders(&self) -> u64 {
        self.orders
    }

    /// Has every matrix looked through before it is factored: an entry that is something
    /// outside the shape stops the program and says where it is. It costs as much as the
    /// factoring itself, and is for tests.
    pub fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }

    /// The first entry of a matrix that is something where the shape has nothing: its
    /// row, its column and what it is. Such an entry would be left out of every sum.
    pub fn outside(&self, matrix: &[f64]) -> Option<(usize, usize, f64)> {
        let n = self.n;
        matrix
            .iter()
            .zip(&self.shape)
            .position(|(&value, &shaped)| !shaped && value != 0.0)
            .map(|index| (index / n, index % n, matrix[index]))
    }

    /// Factors the row-major `n * n` matrix. Returns `false` when it is singular.
    pub fn factor(&mut self, matrix: &[f64]) -> bool {
        let n = self.n;
        debug_assert_eq!(matrix.len(), n * n);
        if self.checked {
            if let Some((row, column, value)) = self.outside(matrix) {
                panic!("row {row} of the matrix has {value:e} in column {column}, where its shape has nothing");
            }
        }
        if self.ordered && self.again(matrix) {
            return true;
        }
        self.ordered = self.order(matrix);
        self.ordered && self.again(matrix)
    }

    /// Factors with the order that was found before. Returns `false` when a pivot is no
    /// longer large enough for it.
    fn again(&mut self, matrix: &[f64]) -> bool {
        let n = self.n;
        for &(from, to) in &self.from {
            self.lu[to] = matrix[from];
        }
        for &at in &self.filled {
            self.lu[at] = 0.0;
        }
        for k in 0..n {
            let below = &self.below[self.below_at[k]..self.below_at[k + 1]];
            let pivot = self.lu[k * n + k];
            let mut largest = 0.0f64;
            for &row in below {
                largest = largest.max(self.lu[row * n + k].abs());
            }
            let size = pivot.abs();
            if !(size > NOTHING) || size < KEPT * largest {
                return false;
            }
            if below.is_empty() {
                continue;
            }
            let right = &self.right[self.right_at[k]..self.right_at[k + 1]];
            let (upper, lower) = self.lu.split_at_mut((k + 1) * n);
            let pivot_row = &upper[k * n..];
            for &row in below {
                let line = &mut lower[(row - k - 1) * n..(row - k) * n];
                let factor = line[k] / pivot;
                line[k] = factor;
                if factor != 0.0 {
                    for &column in right {
                        line[column] -= factor * pivot_row[column];
                    }
                }
            }
        }
        true
    }

    /// Looks for an order of the pivots with the numbers of this matrix, and writes down
    /// what each pivot touches. Returns `false` when the matrix is singular.
    fn order(&mut self, matrix: &[f64]) -> bool {
        let n = self.n;
        self.orders += 1;
        let mut work = matrix.to_vec();
        let mut shape = self.shape.clone();
        // What each row and each column has, by the place of the other.
        let mut in_row: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut in_column: Vec<Vec<usize>> = vec![Vec::new(); n];
        for row in 0..n {
            for column in 0..n {
                if shape[row * n + column] {
                    in_row[row].push(column);
                    in_column[column].push(row);
                }
            }
        }
        let mut row_left = vec![true; n];
        let mut column_left = vec![true; n];
        let mut row_count: Vec<usize> = in_row.iter().map(Vec::len).collect();
        let mut column_count: Vec<usize> = in_column.iter().map(Vec::len).collect();
        let mut largest = vec![0.0f64; n];
        let (mut pivot_columns, mut pivot_rows) = (Vec::new(), Vec::new());

        for k in 0..n {
            // The largest entry of every column that is left, among the rows that are left.
            for column in 0..n {
                if !column_left[column] {
                    continue;
                }
                let mut most = 0.0f64;
                for &row in &in_column[column] {
                    if row_left[row] {
                        most = most.max(work[row * n + column].abs());
                    }
                }
                largest[column] = most;
            }
            // Of the entries large enough for their column, the one that has the fewest
            // others in its row and its column: taking it makes the fewest entries that
            // were nothing into something. Between two alike, the larger for its column.
            let mut best: Option<(usize, f64, usize, usize)> = None;
            for row in 0..n {
                if !row_left[row] {
                    continue;
                }
                for &column in &in_row[row] {
                    if !column_left[column] {
                        continue;
                    }
                    let size = work[row * n + column].abs();
                    if !(size > NOTHING) || size < CHOSEN * largest[column] {
                        continue;
                    }
                    let cost = (row_count[row] - 1) * (column_count[column] - 1);
                    let share = size / largest[column];
                    let better = match best {
                        None => true,
                        Some((least, most, ..)) => cost < least || (cost == least && share > most),
                    };
                    if better {
                        best = Some((cost, share, row, column));
                    }
                }
            }
            let Some((_, _, row, column)) = best else {
                return false;
            };
            self.rows[k] = row;
            self.cols[k] = column;
            row_left[row] = false;
            column_left[column] = false;

            pivot_columns.clear();
            pivot_columns.extend(in_row[row].iter().copied().filter(|&other| column_left[other]));
            pivot_rows.clear();
            pivot_rows.extend(in_column[column].iter().copied().filter(|&other| row_left[other]));
            for &other in &pivot_columns {
                column_count[other] -= 1;
            }
            for &other in &pivot_rows {
                row_count[other] -= 1;
            }
            let pivot = work[row * n + column];
            for &lower in &pivot_rows {
                let factor = work[lower * n + column] / pivot;
                for &other in &pivot_columns {
                    work[lower * n + other] -= factor * work[row * n + other];
                    if !shape[lower * n + other] {
                        shape[lower * n + other] = true;
                        in_row[lower].push(other);
                        in_column[other].push(lower);
                        row_count[lower] += 1;
                        column_count[other] += 1;
                    }
                }
            }
        }

        // Where each row and each column of the matrix stands in the order of the pivots.
        let mut row_at = vec![0usize; n];
        let mut column_at = vec![0usize; n];
        for k in 0..n {
            row_at[self.rows[k]] = k;
            column_at[self.cols[k]] = k;
        }
        self.below.clear();
        self.right.clear();
        for k in 0..n {
            self.below_at[k] = self.below.len();
            let first = self.below.len();
            self.below.extend(in_column[self.cols[k]].iter().map(|&row| row_at[row]).filter(|&at| at > k));
            self.below[first..].sort_unstable();
            self.right_at[k] = self.right.len();
            let first = self.right.len();
            self.right.extend(in_row[self.rows[k]].iter().map(|&column| column_at[column]).filter(|&at| at > k));
            self.right[first..].sort_unstable();
        }
        self.below_at[n] = self.below.len();
        self.right_at[n] = self.right.len();
        self.from.clear();
        self.filled.clear();
        for row in 0..n {
            for column in 0..n {
                let to = row_at[row] * n + column_at[column];
                if self.shape[row * n + column] {
                    self.from.push((row * n + column, to));
                } else if shape[row * n + column] {
                    self.filled.push(to);
                }
            }
        }
        self.from.sort_unstable_by_key(|&(_, to)| to);
        self.filled.sort_unstable();
        self.lu.fill(0.0);
        true
    }

    /// Solves `A x = b` with the stored factorisation.
    pub fn solve(&mut self, b: &[f64], x: &mut [f64]) {
        let n = self.n;
        for (slot, &row) in self.y.iter_mut().zip(&self.rows) {
            *slot = b[row];
        }
        for k in 0..n {
            let value = self.y[k];
            if value != 0.0 {
                for &row in &self.below[self.below_at[k]..self.below_at[k + 1]] {
                    self.y[row] -= self.lu[row * n + k] * value;
                }
            }
        }
        for k in (0..n).rev() {
            let mut sum = self.y[k];
            for &column in &self.right[self.right_at[k]..self.right_at[k + 1]] {
                sum -= self.lu[k * n + column] * self.y[column];
            }
            self.y[k] = sum / self.lu[k * n + k];
        }
        for (&value, &column) in self.y.iter().zip(&self.cols) {
            x[column] = value;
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
        // And one with a row of nothing, whatever its shape says.
        let matrix = [1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 1.0];
        let mut solver = LuSolver::new(3);
        assert!(!solver.factor(&matrix));
        // It is not kept against the solver: the next matrix is taken as it is.
        let matrix = [1.0, 2.0, 0.0, 0.0, 1.0, 0.0, 3.0, 0.0, 1.0];
        assert!(solver.factor(&matrix));
    }

    /// Numbers that come out the same every time: a test that draws lots must not fail
    /// on one day and pass on the next.
    struct Lots(u64);

    impl Lots {
        fn next(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }

        fn below(&mut self, count: usize) -> usize {
            ((self.next() * count as f64) as usize).min(count - 1)
        }
    }

    /// A matrix as a circuit makes it, with its shape: nodes joined two by two through
    /// conductances from a picosiemens to a kilosiemens, and sources, each with a row and a
    /// column of its own that hold a one and a minus one and nothing on the diagonal.
    fn circuit(lots: &mut Lots, nodes: usize, sources: usize, joins: usize) -> (usize, Vec<f64>, Vec<bool>) {
        let n = nodes + sources;
        let mut matrix = vec![0.0; n * n];
        let mut shape = vec![false; n * n];
        let mut put = |row: usize, column: usize, value: f64| {
            matrix[row * n + column] += value;
            shape[row * n + column] = true;
        };
        for node in 0..nodes {
            // Every node has a little to ground, as in the simulator.
            put(node, node, 1e-12);
        }
        for join in 0..joins {
            // A chain first, so that nothing hangs loose, then joins drawn by lot.
            let (a, b) = if join + 1 < nodes { (join, join + 1) } else { (lots.below(nodes), lots.below(nodes)) };
            if a == b {
                continue;
            }
            let siemens = 10f64.powf(lots.next() * 15.0 - 12.0);
            put(a, a, siemens);
            put(b, b, siemens);
            put(a, b, -siemens);
            put(b, a, -siemens);
        }
        // One node is ground: something large holds it.
        put(0, 0, 1.0);
        for source in 0..sources {
            let branch = nodes + source;
            // A source stands between a node of its own and one below it, so that no two
            // of them say what the same pair of nodes is to be.
            let plus = 1 + source % (nodes - 1);
            let minus = lots.below(plus);
            put(plus, branch, 1.0);
            put(minus, branch, -1.0);
            put(branch, plus, 1.0);
            put(branch, minus, -1.0);
        }
        (n, matrix, shape)
    }

    /// How far `A x` is from `b`, against the size of what it is the difference of.
    fn amiss(n: usize, matrix: &[f64], x: &[f64], b: &[f64]) -> f64 {
        let mut worst = 0.0f64;
        for row in 0..n {
            let mut sum = 0.0;
            let mut scale = b[row].abs();
            for column in 0..n {
                let term = matrix[row * n + column] * x[column];
                sum += term;
                scale = scale.max(term.abs());
            }
            if scale > 0.0 {
                worst = worst.max((sum - b[row]).abs() / scale);
            }
        }
        worst
    }

    #[test]
    fn a_matrix_as_a_circuit_makes_it_is_solved_whatever_its_size() {
        let mut lots = Lots(0x2545_F491_4F6C_DD1D);
        let mut touched = 0usize;
        let mut whole = 0usize;
        for round in 0..400 {
            let nodes = 2 + lots.below(60);
            let sources = lots.below(nodes.min(12));
            let joins = nodes + lots.below(2 * nodes);
            let (n, matrix, shape) = circuit(&mut lots, nodes, sources, joins);
            let b: Vec<f64> = (0..n).map(|_| lots.next() - 0.5).collect();
            let mut solver = LuSolver::with_shape(n, shape);
            solver.set_checked(true);
            assert!(solver.factor(&matrix), "round {round}: a circuit of {nodes} nodes and {sources} sources has no answer");
            let mut x = vec![0.0; n];
            solver.solve(&b, &mut x);
            let off = amiss(n, &matrix, &x, &b);
            assert!(off < 1e-9, "round {round}: {n} unknowns, and the answer is {off:e} amiss");
            touched += solver.below.len() + solver.right.len();
            whole += n * (n - 1);
        }
        // And it is the nothing that makes it quick: of the entries beside the diagonal, the
        // pivots touch a small part.
        assert!(touched * 4 < whole, "{touched} of {whole} entries are worked with");
    }

    #[test]
    fn an_order_is_kept_while_the_numbers_allow_it_and_found_again_when_they_do_not() {
        let mut lots = Lots(0x9E37_79B9_7F4A_7C15);
        let (n, matrix, shape) = circuit(&mut lots, 24, 5, 50);
        let b: Vec<f64> = (0..n).map(|_| lots.next() - 0.5).collect();
        let mut solver = LuSolver::with_shape(n, shape.clone());
        let mut x = vec![0.0; n];
        assert!(solver.factor(&matrix));
        assert_eq!(solver.orders(), 1);

        // The numbers move as they do from one guess of Newton's method to the next: by
        // a few parts in a hundred. The order holds, and the answer is as good.
        let mut moved = matrix.clone();
        for round in 0..50 {
            for value in &mut moved {
                *value *= 1.0 + 0.04 * (lots.next() - 0.5);
            }
            assert!(solver.factor(&moved), "round {round}");
            solver.solve(&b, &mut x);
            let off = amiss(n, &moved, &x, &b);
            assert!(off < 1e-9, "round {round}: {off:e} amiss");
        }
        assert_eq!(solver.orders(), 1, "numbers that moved a little had the order looked for again");

        // Now a diode lets go: what joined two nodes with a siemens joins them with a
        // picosiemens. Whatever pivot stood on that is nothing for its column now. The
        // order is found again, and the answer is as good as before.
        let mut found_again = 0;
        for node in 1..23 {
            let mut let_go = matrix.clone();
            for (row, column) in [(node, node), (node, node + 1), (node + 1, node), (node + 1, node + 1)] {
                let_go[row * n + column] *= 1e-12;
            }
            let before = solver.orders();
            assert!(solver.factor(&let_go), "node {node}");
            solver.solve(&b, &mut x);
            let off = amiss(n, &let_go, &x, &b);
            assert!(off < 1e-9, "node {node}: {off:e} amiss");
            found_again += solver.orders() - before;
        }
        assert!(found_again >= 1, "no change of a million million had the order looked for again");
        assert!(found_again <= 22, "{found_again} orders for 22 matrices");
    }

    #[test]
    fn an_order_does_not_depend_on_the_matrix_being_given_with_its_nothing() {
        // The same numbers, once with the shape they have and once with every entry
        // allowed: the answers are the same to within what the last figures carry.
        let mut lots = Lots(0xD1B5_4A32_D192_ED03);
        for round in 0..60 {
            let (nodes, sources) = (5 + lots.below(30), lots.below(4));
            let (n, matrix, shape) = circuit(&mut lots, nodes, sources, 40);
            let b: Vec<f64> = (0..n).map(|_| lots.next() - 0.5).collect();
            let mut shaped = LuSolver::with_shape(n, shape);
            let mut full = LuSolver::new(n);
            assert!(shaped.factor(&matrix) && full.factor(&matrix), "round {round}");
            let (mut x, mut y) = (vec![0.0; n], vec![0.0; n]);
            shaped.solve(&b, &mut x);
            full.solve(&b, &mut y);
            assert!(amiss(n, &matrix, &x, &b) < 1e-9 && amiss(n, &matrix, &y, &b) < 1e-9, "round {round}");
        }
    }

    #[test]
    fn something_outside_the_shape_is_found_where_it_is_looked_for() {
        // Two unknowns that have nothing to do with each other, by their shape.
        let solver = LuSolver::with_shape(2, vec![true, false, false, true]);
        assert_eq!(solver.outside(&[1.0, 0.0, 0.0, 1.0]), None);
        assert_eq!(solver.outside(&[1.0, 0.5, 0.0, 1.0]), Some((0, 1, 0.5)));
        assert_eq!(solver.outside(&[1.0, 0.0, -2.0, 1.0]), Some((1, 0, -2.0)));
        // The diagonal belongs to every shape.
        let solver = LuSolver::with_shape(2, vec![false; 4]);
        assert_eq!(solver.outside(&[3.0, 0.0, 0.0, 4.0]), None);
    }

    #[test]
    #[should_panic(expected = "where its shape has nothing")]
    fn a_solver_that_checks_stops_at_what_is_outside_its_shape() {
        // Two unknowns that do not touch, by their shape, and a matrix in which they do.
        let mut solver = LuSolver::with_shape(2, vec![true, false, false, true]);
        solver.set_checked(true);
        solver.factor(&[1.0, 0.5, 0.0, 1.0]);
    }

    #[test]
    fn a_solver_that_does_not_check_goes_on() {
        let mut solver = LuSolver::with_shape(2, vec![true, false, false, true]);
        assert!(solver.factor(&[1.0, 0.5, 0.0, 1.0]), "it does not look, and factors");
        // Told to check and then not to, it does not look either.
        solver.set_checked(true);
        solver.set_checked(false);
        assert!(solver.factor(&[2.0, 0.5, 0.0, 1.0]));
    }
}
