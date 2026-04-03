use crate::decompile::FormulaError;

#[derive(Debug, Default)]
pub struct DecompileStack {
    values: Vec<String>,
}

impl DecompileStack {
    pub fn push<S: Into<String>>(&mut self, value: S) {
        self.values.push(value.into());
    }

    pub fn pop(&mut self) -> Result<String, FormulaError> {
        self.values.pop().ok_or(FormulaError::StackUnderflow {
            needed: 1,
            available: 0,
        })
    }

    pub fn pop2(&mut self) -> Result<(String, String), FormulaError> {
        let available = self.values.len();
        if available < 2 {
            return Err(FormulaError::StackUnderflow {
                needed: 2,
                available,
            });
        }

        let right = self.values.pop().ok_or(FormulaError::StackUnderflow {
            needed: 2,
            available,
        })?;
        let left = self.values.pop().ok_or(FormulaError::StackUnderflow {
            needed: 2,
            available,
        })?;
        Ok((left, right))
    }

    pub fn pop_n(&mut self, n: usize) -> Result<Vec<String>, FormulaError> {
        let available = self.values.len();
        if available < n {
            return Err(FormulaError::StackUnderflow {
                needed: n,
                available,
            });
        }

        let start = available - n;
        Ok(self.values.split_off(start))
    }

    pub fn apply_unary_prefix(&mut self, prefix: &str) -> Result<(), FormulaError> {
        let value = self.pop()?;
        self.push(format!("{prefix}{value}"));
        Ok(())
    }

    pub fn apply_unary_suffix(&mut self, suffix: &str) -> Result<(), FormulaError> {
        let value = self.pop()?;
        self.push(format!("{value}{suffix}"));
        Ok(())
    }

    pub fn wrap_top(&mut self, left: &str, right: &str) -> Result<(), FormulaError> {
        let value = self.pop()?;
        self.push(format!("{left}{value}{right}"));
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn finish(mut self) -> Result<String, FormulaError> {
        if self.values.len() != 1 {
            return Err(FormulaError::InvalidFinalStack {
                len: self.values.len(),
            });
        }

        self.values.pop().ok_or(FormulaError::InvalidFinalStack { len: 0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pop_n_returns_arguments_in_formula_order() {
        let mut stack = DecompileStack::default();
        stack.push("A1");
        stack.push("A2");
        stack.push("A3");

        let args = stack.pop_n(2).expect("stack should contain 2 args");
        assert_eq!(args, vec!["A2".to_string(), "A3".to_string()]);
        assert_eq!(stack.len(), 1);
    }
}
