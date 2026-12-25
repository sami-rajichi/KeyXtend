//! What was measured, over all the times a page was opened, as a small table.

use super::Told;

/// Each thing measured: its room, its name, the most it may be, if anything, and every value.
#[derive(Debug, Default)]
pub(super) struct Table {
    rows: Vec<Row>,
}

type Row = (String, String, Option<f64>, Vec<f64>);

impl Table {
    /// Adds what `told` measured in `room`, if it did.
    pub(super) fn add(&mut self, room: &str, told: &Told) {
        let Some(value) = told.value else {
            return;
        };
        let same = |(r, n, ..): &&mut Row| r == room && *n == told.name;
        match self.rows.iter_mut().find(same) {
            Some((.., values)) => values.push(value),
            None => self
                .rows
                .push((room.to_owned(), told.name.clone(), told.most, vec![value])),
        }
    }

    /// Adds the rows of `other`, which was filled in other rooms.
    pub(super) fn join(&mut self, other: Self) {
        self.rows.extend(other.rows);
    }

    /// Prints each row's median and worst value, and says how many medians are over their most.
    pub(super) fn print(&self) -> usize {
        let mut over = 0;
        for (room, name, most, values) in &self.rows {
            let (median, worst) = sum(values);
            let late = most.is_some_and(|most| median > most);
            over += usize::from(late);
            let limit = most.map_or(String::new(), |most| format!(", most {most:.0}"));
            let mark = if late { " over" } else { "" };
            let n = values.len();
            println!("{room:<6} {name:<62} {median:>7.1}, worst {worst:>7.1} of {n}{limit}{mark}");
        }
        over
    }
}

/// The median and the largest of `values`.
fn sum(values: &[f64]) -> (f64, f64) {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    let median = match sorted.len() % 2 {
        1 => sorted[middle],
        _ if sorted.is_empty() => 0.0,
        _ => f64::midpoint(sorted[middle - 1], sorted[middle]),
    };
    (median, sorted.last().copied().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(value: f64) -> Told {
        Told {
            name: "opens".into(),
            fault: None,
            value: Some(value),
            most: Some(10.0),
            shot: None,
        }
    }

    #[test]
    fn a_row_counts_as_over_by_its_median_and_not_by_one_slow_time() {
        let mut table = Table::default();
        for value in [9.0, 8.0, 99.0] {
            table.add("wide", &told(value));
        }
        assert_eq!(table.print(), 0);
        for value in [11.0, 12.0] {
            table.add("low", &told(value));
        }
        assert_eq!(table.print(), 1);
        assert_eq!(table.rows.len(), 2);
    }

    #[test]
    fn a_row_without_a_most_is_told_and_never_over() {
        let mut table = Table::default();
        let most = None;
        table.add(
            "wide",
            &Told {
                most,
                ..told(900.0)
            },
        );
        assert_eq!((table.print(), table.rows.len()), (0, 1));
    }

    #[test]
    fn the_median_is_the_middle_or_the_mean_of_the_two_there() {
        assert_eq!(sum(&[3.0, 1.0, 2.0]), (2.0, 3.0));
        assert_eq!(sum(&[4.0, 1.0, 2.0, 3.0]), (2.5, 4.0));
        assert_eq!(sum(&[]), (0.0, 0.0));
    }
}
