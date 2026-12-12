#[derive(Debug)]
pub enum Bound {
    Gt(i64),
    Lt(i64),
}

#[derive(Debug)]
pub enum Operation {
    Add(i64),
    SubFrom(i64),
}

impl Operation {
    pub fn evaluate(&self, val: i64) -> i64 {
        match self {
            Operation::Add(to_add) => val + *to_add,
            Operation::SubFrom(sub_from) => *sub_from - val,
        }
    }
}

#[derive(Debug)]
pub struct OpLine {
    op: Operation,
    bound: Option<Bound>,
}

impl OpLine {
    pub fn from_line(line: &str) -> Self {
        let desc: Vec<&str> = line.split_whitespace().skip(2).collect();

        let bound = if line.contains("if") {
            let bound_value: i64 = desc.last().unwrap().parse().unwrap();
            Some(match desc[5] {
                ">" => Bound::Gt(bound_value),
                _ => Bound::Lt(bound_value),
            })
        } else {
            None
        };

        let op = if desc[0] == "acc" {
            Operation::Add(desc[2].parse().unwrap())
        } else {
            Operation::SubFrom(desc[0].parse().unwrap())
        };

        Self { op, bound }
    }

    pub fn evaluate(&self, val: i64) -> i64 {
        if let Some(b) = &self.bound {
            let valid = self.check_bounds(val, b);
            if !valid {
                return val;
            }
        }

        self.op.evaluate(val)
    }

    fn check_bounds(&self, start: i64, bound: &Bound) -> bool {
        match bound {
            Bound::Gt(min_value) => start > *min_value,
            Bound::Lt(max_value) => start < *max_value,
        }
    }
}